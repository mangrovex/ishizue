use super::*;
use arum_declarative::{Catalog,Data,Error as DError,MAX_INT};
use serde_json::{Value,json};
use sqlx::types::Json;
pub(crate) fn de(e:DError)->Error{match e{DError::Invalid=>Error::InvalidInput,DError::Denied=>Error::Denied,DError::Conflict=>Error::Conflict,DError::Missing=>Error::NotFound}}
pub(crate) fn id_ok(id:i64)->Result<(),Error>{if !(1..=MAX_INT).contains(&id){Err(Error::InvalidInput)}else{Ok(())}}
impl UnitOfWork {
 pub(crate) fn role_name(&self)->&'static str{match self.role{Role::Seller=>"seller",Role::Supervisor=>"supervisor",Role::Viewer=>"viewer"}}
 pub(crate) async fn catalog(&mut self)->Result<Catalog,Error>{
  let Json(v):Json<Value>=sqlx::query_scalar("SELECT definition FROM arum.application_catalog WHERE tenant_id=$1 AND version=1")
   .bind(self.scope.tenant).fetch_optional(&mut *self.tx).await.map_err(db)?.ok_or(Error::NotFound)?;
  Catalog::parse(v).map_err(|_|Error::Database)
 }
 pub(crate) async fn dynamic_row(&mut self,model:&str,id:i64,lock:bool)->Result<(i64,Data),Error>{
  let query=if lock{"SELECT revision,data FROM arum.dynamic_record WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4 FOR UPDATE"}
    else{"SELECT revision,data FROM arum.dynamic_record WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4"};
  let (revision,Json(data)):(i64,Json<Data>)=sqlx::query_as(query).bind(self.scope.tenant).bind(self.scope.company).bind(model).bind(id)
   .fetch_optional(&mut *self.tx).await.map_err(db)?.ok_or(Error::NotFound)?;
  Ok((revision,data))
 }
 pub(crate) async fn dynamic_audit(&mut self,model:&str,id:i64,revision:i64,event:&str)->Result<(),Error>{
  sqlx::query("INSERT INTO arum.dynamic_audit(tenant_id,company_id,model_id,id,revision,actor_id,event) VALUES($1,$2,$3,$4,$5,$6,$7)")
   .bind(self.scope.tenant).bind(self.scope.company).bind(model).bind(id).bind(revision).bind(self.actor).bind(event).execute(&mut *self.tx).await.map_err(db)?;
  Ok(())
 }
}
enum DynamicChange<'a> {
 Edit(Data),
 Action(&'a str),
}

impl PgStore{
 pub async fn application_catalog(&self,p:Principal,s:Scope)->Result<Value,Error>{
  let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::AppRead).await?;let c=u.catalog().await?;let mut value=c.projection(u.role_name());
  let governed:Vec<String>=sqlx::query_scalar("SELECT model_id FROM arum.workflow_definition WHERE tenant_id=$1").bind(s.tenant).fetch_all(&mut *u.tx).await.map_err(db)?;
  for key in governed{if let Some(m)=value["models"].get_mut(&key){m["actions"]=json!({});}}
  u.commit().await?;Ok(value)
 }
 pub async fn dynamic_list(&self,p:Principal,s:Scope,model:&str,after:i64,limit:i64)->Result<Value,Error>{
  if !(0..=MAX_INT).contains(&after)||!(1..=100).contains(&limit){return Err(Error::InvalidInput)}
  let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::AppRead).await?;let c=u.catalog().await?;let role=u.role_name();let m=c.model(model,role).map_err(de)?;
  let mut rows:Vec<(i64,i64,Json<Data>)>=sqlx::query_as("SELECT id,revision,data FROM arum.dynamic_record WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id>$4 ORDER BY id LIMIT $5")
    .bind(s.tenant).bind(s.company).bind(model).bind(after).bind(limit+1).fetch_all(&mut *u.tx).await.map_err(db)?;
  let more=rows.len()>limit as usize;rows.truncate(limit as usize);let next=if more{rows.last().map(|r|r.0)}else{None};
  let items:Vec<_>=rows.iter().map(|(id,revision,Json(data))|json!({"id":id,"revision":revision,"data":m.project(role,data)})).collect();
  u.commit().await?;Ok(json!({"items":items,"next_after":next}))
 }
 pub async fn dynamic_read(&self,p:Principal,s:Scope,model:&str,id:i64)->Result<Value,Error>{
  id_ok(id)?;let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::AppRead).await?;let c=u.catalog().await?;let role=u.role_name();let m=c.model(model,role).map_err(de)?;
  let (revision,data)=u.dynamic_row(model,id,false).await?;let out=json!({"id":id,"revision":revision,"data":m.project(role,&data)});
  u.commit().await?;Ok(out)
 }
 pub async fn dynamic_create(&self,p:Principal,s:Scope,model:&str,id:i64,input:Data)->Result<Value,Error>{
  id_ok(id)?;let mut u=UnitOfWork::begin(&self.pool,p,s,Permission::AppCreate).await?;let c=u.catalog().await?;let role=u.role_name();let m=c.model(model,role).map_err(de)?;
  let d=m.create(role,input).map_err(de)?;
  sqlx::query("INSERT INTO arum.dynamic_record(tenant_id,company_id,model_id,id,revision,data) VALUES($1,$2,$3,$4,0,$5)")
   .bind(s.tenant).bind(s.company).bind(model).bind(id).bind(Json(&d)).execute(&mut *u.tx).await.map_err(db)?;
  u.dynamic_audit(model,id,0,"create").await?;let out=json!({"id":id,"revision":0,"data":m.project(role,&d)});u.commit().await?;Ok(out)
 }
 pub async fn dynamic_edit(&self,p:Principal,s:Scope,model:&str,id:i64,revision:i64,input:Data)->Result<Value,Error>{
  self.dynamic_change(p,s,model,id,revision,DynamicChange::Edit(input)).await
 }
 pub async fn dynamic_action(&self,p:Principal,s:Scope,model:&str,id:i64,revision:i64,action:&str)->Result<Value,Error>{
  self.dynamic_change(p,s,model,id,revision,DynamicChange::Action(action)).await
 }
 async fn dynamic_change(&self,p:Principal,s:Scope,model:&str,id:i64,revision:i64,change:DynamicChange<'_>)->Result<Value,Error>{
  id_ok(id)?;if !(0..MAX_INT).contains(&revision){return Err(Error::InvalidInput)}
  let mut u=UnitOfWork::begin(&self.pool,p,s,if matches!(change, DynamicChange::Action(_)){Permission::AppAction}else{Permission::AppEdit}).await?;let c=u.catalog().await?;let role=u.role_name();let m=c.model(model,role).map_err(de)?;
  u.workflow_install_lock().await?;
  let (current,old)=u.dynamic_row(model,id,true).await?;
  let governed:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM arum.workflow_definition WHERE tenant_id=$1 AND model_id=$2)").bind(s.tenant).bind(model).fetch_one(&mut *u.tx).await.map_err(db)?;
  if governed && matches!(change, DynamicChange::Action(_)){return Err(Error::Denied)}
  let started:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM arum.workflow_instance WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4)").bind(s.tenant).bind(s.company).bind(model).bind(id).fetch_one(&mut *u.tx).await.map_err(db)?;
  if started{return Err(Error::Denied)}
  // Authorization and validation precede revision conflict, with no raw record in errors.
  let (d,event)=match change {
   DynamicChange::Edit(input) => (m.edit(role,old,input).map_err(de)?, "edit".to_owned()),
   DynamicChange::Action(action) => (m.act(role,old,action).map_err(de)?, format!("action:{action}")),
  };
  if current!=revision{return Err(Error::Conflict)}let next=current+1;
  let n=sqlx::query("UPDATE arum.dynamic_record SET revision=$5,data=$6 WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4 AND revision=$7")
   .bind(s.tenant).bind(s.company).bind(model).bind(id).bind(next).bind(Json(&d)).bind(current).execute(&mut *u.tx).await.map_err(db)?.rows_affected();
  if n!=1{return Err(Error::Conflict)}u.dynamic_audit(model,id,next,&event).await?;
  let out=json!({"id":id,"revision":next,"data":m.project(role,&d)});u.commit().await?;Ok(out)
 }
}
