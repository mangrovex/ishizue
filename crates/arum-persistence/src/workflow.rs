use super::*;
use crate::declarative::{de,id_ok};
use arum_declarative::{Catalog,Data,MAX_INT};
use arum_workflow::{Definition,Error as WError};
use serde_json::{Value,json};
use sqlx::types::Json;
use std::collections::BTreeMap;
fn we(e:WError)->Error{match e{WError::Invalid=>Error::InvalidInput,WError::Denied=>Error::Denied,WError::Conflict=>Error::Conflict}}
#[derive(sqlx::FromRow)]
struct Instance{state:String,revision:i64,record_revision:i64,task_role:Option<String>,due_epoch:Option<i64>}
impl UnitOfWork{
 pub(crate) async fn workflow_install_lock(&mut self)->Result<(),Error>{
  // Shared runtime / exclusive installer, same lock ordering before record lock.
  sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtextextended($1,0))").bind(format!("arum:workflow:{}",self.scope.tenant)).execute(&mut *self.tx).await.map_err(db)?;Ok(())
 }
 async fn flow_definition(&mut self,c:&Catalog,model:&str)->Result<Definition,Error>{
  let Json(v):Json<Value>=sqlx::query_scalar("SELECT definition FROM arum.workflow_definition WHERE tenant_id=$1 AND model_id=$2 AND version=1")
   .bind(self.scope.tenant).bind(model).fetch_optional(&mut *self.tx).await.map_err(db)?.ok_or(Error::NotFound)?;
  let d=Definition::parse(v,c).map_err(|_|Error::Database)?;if d.model!=model{return Err(Error::Database)}Ok(d)
 }
 async fn flow_instance(&mut self,model:&str,id:i64)->Result<Option<Instance>,Error>{
  sqlx::query_as("SELECT state,revision,record_revision,task_role,due_epoch FROM arum.workflow_instance WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4")
   .bind(self.scope.tenant).bind(self.scope.company).bind(model).bind(id).fetch_optional(&mut *self.tx).await.map_err(db)
 }
 async fn flow_history(&mut self,model:&str,id:i64)->Result<BTreeMap<String,i64>,Error>{
  let rows:Vec<(String,i64)>=sqlx::query_as("SELECT transition_id,actor_id FROM arum.workflow_event WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4 AND actor_id IS NOT NULL ORDER BY revision")
   .bind(self.scope.tenant).bind(self.scope.company).bind(model).bind(id).fetch_all(&mut *self.tx).await.map_err(db)?;
  Ok(rows.into_iter().collect())
 }
 async fn flow_now(&mut self)->Result<i64,Error>{sqlx::query_scalar("SELECT floor(extract(epoch from clock_timestamp()))::bigint").fetch_one(&mut *self.tx).await.map_err(db)}
 async fn flow_event(&mut self,model:&str,id:i64,revision:i64,key:&str,from:Option<&str>,to:&str)->Result<(),Error>{
  sqlx::query("INSERT INTO arum.workflow_event(tenant_id,company_id,model_id,id,revision,transition_id,actor_id,from_state,to_state) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9)")
   .bind(self.scope.tenant).bind(self.scope.company).bind(model).bind(id).bind(revision).bind(key).bind(self.actor).bind(from).bind(to).execute(&mut *self.tx).await.map_err(db)?;Ok(())
 }
 async fn flow_record_update(&mut self,model:&str,id:i64,current:i64,data:&Data)->Result<i64,Error>{
  if !(0..MAX_INT).contains(&current){return Err(Error::Overflow)}
  let next=current+1;
  let n=sqlx::query("UPDATE arum.dynamic_record SET revision=$5,data=$6 WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4 AND revision=$7")
   .bind(self.scope.tenant).bind(self.scope.company).bind(model).bind(id).bind(next).bind(Json(data)).bind(current).execute(&mut *self.tx).await.map_err(db)?.rows_affected();
  if n!=1{return Err(Error::Conflict)}self.dynamic_audit(model,id,next,"action:workflow").await?;Ok(next)
 }
 async fn flow_view(&mut self,d:&Definition,id:i64,i:&Instance)->Result<Value,Error>{
  let history=self.flow_history(&d.model,id).await?;let now=self.flow_now().await?;
  let overdue=i.due_epoch.is_some_and(|x|now>=x);let state=d.states.get(&i.state).ok_or(Error::Database)?;
  Ok(json!({"model":d.model,"id":id,"state":i.state,"label":state.label,"revision":i.revision,"record_revision":i.record_revision,"task_role":i.task_role,"due_epoch":i.due_epoch,"overdue":overdue,"actions":d.options(&i.state,self.role_name(),self.actor,&history,overdue)}))
 }
}
impl PgStore{
 pub async fn workflow_catalog(&self,p:Principal,s:Scope)->Result<Value,Error>{
  let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::FlowRead).await?;let c=u.catalog().await?;
  let rows:Vec<(String,Json<Value>)>=sqlx::query_as("SELECT model_id,definition FROM arum.workflow_definition WHERE tenant_id=$1 ORDER BY model_id").bind(s.tenant).fetch_all(&mut *u.tx).await.map_err(db)?;
  let mut items=Vec::new();for (k,Json(v)) in rows {if c.model(&k,u.role_name()).is_ok(){let d=Definition::parse(v,&c).map_err(|_|Error::Database)?;if d.model!=k{return Err(Error::Database)}
   let states:Vec<_>=d.states.iter().map(|(k,s)|json!({"id":k,"label":s.label,"terminal":s.task_role.is_none()})).collect();
   let edges:Vec<_>=d.transitions.values().map(|t|json!({"from":t.from,"to":t.to,"label":t.label})).collect();
   items.push(json!({"model":k,"label":d.label,"can_start":d.start_role==u.role_name(),"states":states,"edges":edges}));}}
  u.commit().await?;Ok(json!({"items":items}))
 }
 pub async fn workflow_read(&self,p:Principal,s:Scope,model:&str,id:i64)->Result<Value,Error>{
  id_ok(id)?;let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::FlowRead).await?;let c=u.catalog().await?;c.model(model,u.role_name()).map_err(de)?;
  let d=u.flow_definition(&c,model).await?;let i=u.flow_instance(model,id).await?.ok_or(Error::NotFound)?;
  let v=u.flow_view(&d,id,&i).await?;u.commit().await?;Ok(v)
 }
 pub async fn workflow_start(&self,p:Principal,s:Scope,model:&str,id:i64,expected:i64)->Result<Value,Error>{
  id_ok(id)?;let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::FlowStart).await?;u.workflow_install_lock().await?;
  let c=u.catalog().await?;c.model(model,u.role_name()).map_err(de)?;let d=u.flow_definition(&c,model).await?;
  let (rev,data)=u.dynamic_row(model,id,true).await?;if !d.can_start(u.role_name(),&data){return Err(Error::Denied)}
  if expected!=rev||u.flow_instance(model,id).await?.is_some(){return Err(Error::Conflict)}
  let next=u.flow_record_update(model,id,rev,&data).await?;
  let st=&d.states[&d.initial];let now=u.flow_now().await?;let due=st.sla_seconds.map(|n|now+n);
  sqlx::query("INSERT INTO arum.workflow_instance(tenant_id,company_id,model_id,id,state,revision,record_revision,task_role,due_epoch) VALUES($1,$2,$3,$4,$5,0,$6,$7,$8)")
   .bind(s.tenant).bind(s.company).bind(model).bind(id).bind(&d.initial).bind(next).bind(&st.task_role).bind(due).execute(&mut *u.tx).await.map_err(db)?;
  u.flow_event(model,id,0,"start",None,&d.initial).await?;
  let i=Instance{state:d.initial.clone(),revision:0,record_revision:next,task_role:st.task_role.clone(),due_epoch:due};let v=u.flow_view(&d,id,&i).await?;u.commit().await?;Ok(v)
 }
 pub async fn workflow_step(&self,p:Principal,s:Scope,model:&str,id:i64,expected:i64,key:&str)->Result<Value,Error>{
  id_ok(id)?;if !(0..MAX_INT).contains(&expected){return Err(Error::InvalidInput)}
  let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::FlowStep).await?;u.workflow_install_lock().await?;
  let c=u.catalog().await?;let m=c.model(model,u.role_name()).map_err(de)?;let d=u.flow_definition(&c,model).await?;
  let (rev,data)=u.dynamic_row(model,id,true).await?;let i=u.flow_instance(model,id).await?.ok_or(Error::NotFound)?;
  let hist=u.flow_history(model,id).await?;let now=u.flow_now().await?;
  let t=d.allowed(key,&i.state,u.role_name(),u.actor,&hist,i.due_epoch.is_some_and(|x|now>=x)).map_err(we)?;
  if i.revision!=expected||i.record_revision!=rev{return Err(Error::Conflict)}
  let data=d.effect(t,m,u.role_name(),data).map_err(we)?;let next=u.flow_record_update(model,id,rev,&data).await?;
  let st=&d.states[&t.to];let due=st.sla_seconds.map(|n|now+n);
  let n=sqlx::query("UPDATE arum.workflow_instance SET state=$5,revision=$6,record_revision=$7,task_role=$8,due_epoch=$9 WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4 AND revision=$10")
   .bind(s.tenant).bind(s.company).bind(model).bind(id).bind(&t.to).bind(expected+1).bind(next).bind(&st.task_role).bind(due).bind(expected).execute(&mut *u.tx).await.map_err(db)?.rows_affected();
  if n!=1{return Err(Error::Conflict)}u.flow_event(model,id,expected+1,key,Some(&i.state),&t.to).await?;
  let ni=Instance{state:t.to.clone(),revision:expected+1,record_revision:next,task_role:st.task_role.clone(),due_epoch:due};
  let out=u.flow_view(&d,id,&ni).await?;u.commit().await?;Ok(out)
 }
 pub async fn workflow_inbox(
    &self,
    principal: Principal,
    scope: Scope,
    model: &str,
    after: i64,
    limit: i64,
    overdue_only: bool,
 ) -> Result<Value, Error> {
    if !(0..=MAX_INT).contains(&after) || !(1..=100).contains(&limit) {
        return Err(Error::InvalidInput);
    }
    let mut unit = UnitOfWork::begin(&self.pool, principal, scope, Permission::FlowRead).await?;
    let catalog = unit.catalog().await?;
    catalog.model(model, unit.role_name()).map_err(de)?;
    let definition = unit.flow_definition(&catalog, model).await?;
    let now = unit.flow_now().await?;
    let mut ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM arum.workflow_instance
         WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND task_role=$4 AND id>$5
         AND (NOT $7 OR due_epoch <= $8) ORDER BY id LIMIT $6",
    )
    .bind(scope.tenant)
    .bind(scope.company)
    .bind(model)
    .bind(unit.role_name())
    .bind(after)
    .bind(limit + 1)
    .bind(overdue_only)
    .bind(now)
    .fetch_all(&mut *unit.tx)
    .await
    .map_err(db)?;

    let more = ids.len() > limit as usize;
    ids.truncate(limit as usize);
    let next = if more { ids.last().copied() } else { None };
    let mut items = Vec::new();
    for id in ids {
        let Some(instance) = unit.flow_instance(model, id).await? else {
            continue;
        };
        // The task may have moved while loading its current state.
        let matches_role = instance.task_role.as_deref() == Some(unit.role_name());
        let matches_deadline = !overdue_only || instance.due_epoch.is_some_and(|due| due <= now);
        if matches_role && matches_deadline {
            items.push(unit.flow_view(&definition, id, &instance).await?);
        }
    }
    unit.commit().await?;
    Ok(json!({"items": items, "next_after": next}))
 }
}
