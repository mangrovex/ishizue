use serde_json::Value;
use sqlx::{PgPool,types::Json};
use arum_workflow::Definition;
use arum_declarative::Catalog;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
#[derive(Clone, Copy, Debug)]
pub struct Scope { pub tenant:i64, pub company:i64 }
pub struct Store { pub db:PgPool, pub scope:Scope }
#[derive(Clone,Copy)]
pub enum Queue { Outbox, Webhook }
impl Queue {
 fn table(self)->&'static str { match self { Self::Outbox=>"arum.integration_outbox", Self::Webhook=>"arum.webhook_delivery" } }
}
#[derive(sqlx::FromRow)]
pub struct Job { pub event_id:String, pub lease_token:String, pub body:Json<Value> }
impl Store {
 pub async fn open(url:&str)->Result<Self> {
  let db=sqlx::postgres::PgPoolOptions::new().max_connections(4).connect(url).await?;
  let safe:bool=sqlx::query_scalar("SELECT current_user='arum_worker' AND session_user='arum_worker' AND NOT pg_has_role(current_user,'arum_migrator','MEMBER') AND NOT pg_has_role(current_user,'arum_governor','MEMBER') AND NOT pg_has_role(current_user,'arum_auditor','MEMBER') AND NOT (rolsuper OR rolbypassrls OR rolcreaterole OR rolcreatedb OR rolreplication) AND NOT EXISTS(SELECT 1 FROM pg_auth_members m WHERE m.member=(SELECT oid FROM pg_roles WHERE rolname=current_user)) FROM pg_roles WHERE rolname=current_user").fetch_one(&db).await?;
  if !safe {return Err("invalid worker role".into())}
  let rows:Vec<(i64,i64)>=sqlx::query_as("SELECT tenant_id,company_id FROM arum.integration_scope").fetch_all(&db).await?;
  if rows.len()!=1 {return Err("worker requires exactly one bound scope".into())}
  Ok(Self{db,scope:Scope{tenant:rows[0].0,company:rows[0].1}})
 }
 pub async fn claim(&self,q:Queue)->Result<Option<Job>> {
  let t=q.table();
  // Table identifiers are compile-time enum constants, never request inputs.
  let mut tx=self.db.begin().await?;
  sqlx::query(&format!("UPDATE {t} SET status='dead',lease_token=NULL,lease_until=NULL,last_error='lease_expired' WHERE tenant_id=$1 AND company_id=$2 AND status='leased' AND lease_until<=clock_timestamp() AND attempts>=5"))
    .bind(self.scope.tenant).bind(self.scope.company).execute(&mut *tx).await?;
  let sql=format!("WITH next AS (SELECT event_id FROM {t} WHERE tenant_id=$1 AND company_id=$2 AND attempts<5 AND ((status='pending' AND next_at<=clock_timestamp()) OR (status='leased' AND lease_until<=clock_timestamp())) ORDER BY next_at,event_id LIMIT 1 FOR UPDATE SKIP LOCKED), claimed AS (UPDATE {t} j SET status='leased',attempts=j.attempts+1,lease_token=gen_random_uuid()::text,lease_until=clock_timestamp()+interval '60 seconds' FROM next WHERE j.tenant_id=$1 AND j.company_id=$2 AND j.event_id=next.event_id RETURNING j.event_id,j.lease_token) SELECT c.event_id,c.lease_token,o.body FROM claimed c JOIN arum.integration_outbox o ON o.tenant_id=$1 AND o.company_id=$2 AND o.event_id=c.event_id");
  let job=sqlx::query_as(&sql).bind(self.scope.tenant).bind(self.scope.company).fetch_optional(&mut *tx).await?;
  tx.commit().await?; Ok(job)
 }
 pub async fn finish(&self,q:Queue,j:&Job,outcome:Outcome)->Result<()> {
  let (ok,permanent,code)=match outcome{Outcome::Sent=>(true,false,None),Outcome::Retry(c)=>(false,false,Some(c)),Outcome::Dead(c)=>(false,true,Some(c))};
  let sql=format!("UPDATE {} SET status=CASE WHEN $5 THEN 'sent' WHEN $6 OR attempts>=5 THEN 'dead' ELSE 'pending' END, next_at=clock_timestamp()+make_interval(secs=>LEAST(300,power(2,attempts)::int)),lease_token=NULL,lease_until=NULL,last_error=$7 WHERE tenant_id=$1 AND company_id=$2 AND event_id=$3 AND lease_token=$4 AND status='leased' AND lease_until>clock_timestamp()",q.table());
  let n=sqlx::query(&sql).bind(self.scope.tenant).bind(self.scope.company).bind(&j.event_id).bind(&j.lease_token).bind(ok).bind(permanent).bind(code).execute(&self.db).await?.rows_affected();
  if n!=1 {return Err("lost lease; outcome uncertain".into())} Ok(())
 }
 // Exact semantic JSON match to a locally committed event. Do not trust broker input.
 pub async fn receive(&self,body:&[u8],message_id:Option<&str>,webhooks:bool)->Result<bool> {
  if body.len()>16384 {return Ok(false)}
  let value:Value=match serde_json::from_slice(body){Ok(v)=>v,Err(_)=>return Ok(false)};
  let id=match value.get("id").and_then(Value::as_str){Some(i) if i.len()<=200 && message_id==Some(i)=>i,_=>return Ok(false)};
  if value.get("tenant_id").and_then(Value::as_i64)!=Some(self.scope.tenant) || value.get("company_id").and_then(Value::as_i64)!=Some(self.scope.company) {return Ok(false)}
  let mut tx=self.db.begin().await?;
  let known:Option<Json<Value>>=sqlx::query_scalar("SELECT body FROM arum.integration_outbox WHERE tenant_id=$1 AND company_id=$2 AND event_id=$3").bind(self.scope.tenant).bind(self.scope.company).bind(id).fetch_optional(&mut *tx).await?;
  if known.as_ref().map(|j|&j.0)!=Some(&value){tx.rollback().await?;return Ok(false)}
  let n=sqlx::query("INSERT INTO arum.integration_inbox(tenant_id,company_id,event_id) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(self.scope.tenant).bind(self.scope.company).bind(id).execute(&mut *tx).await?.rows_affected();
  if n==1 && webhooks {sqlx::query("INSERT INTO arum.webhook_delivery(tenant_id,company_id,event_id) VALUES($1,$2,$3)").bind(self.scope.tenant).bind(self.scope.company).bind(id).execute(&mut *tx).await?;}
  tx.commit().await?;Ok(true)
 }
 pub async fn escalate(&self)->Result<bool>{
  let mut tx=self.db.begin().await?;
  let now:i64=sqlx::query_scalar("SELECT floor(extract(epoch from clock_timestamp()))::bigint").fetch_one(&mut *tx).await?;
  // Definitions are immutable; only select instances whose current state has an opt-in transition.
  type DueWorkflowRow = (String, i64, String, i64, Json<Value>, Json<Value>);
  let row:Option<DueWorkflowRow>=sqlx::query_as("SELECT i.model_id,i.id,i.state,i.revision,d.definition,c.definition FROM arum.workflow_instance i JOIN arum.workflow_definition d ON d.tenant_id=i.tenant_id AND d.model_id=i.model_id JOIN arum.application_catalog c ON c.tenant_id=i.tenant_id WHERE i.tenant_id=$1 AND i.company_id=$2 AND i.due_epoch<=$3 AND i.revision<9007199254740991 AND EXISTS(SELECT 1 FROM jsonb_each(d.definition->'transitions') e WHERE e.value->>'from'=i.state AND e.value->'automatic'='true'::jsonb) ORDER BY i.due_epoch,i.id LIMIT 1 FOR UPDATE OF i SKIP LOCKED").bind(self.scope.tenant).bind(self.scope.company).bind(now).fetch_optional(&mut *tx).await?;
  let Some((model,id,state,rev,Json(def),Json(cat)))=row else {tx.commit().await?;return Ok(false)};
  let c=Catalog::parse(cat).map_err(|_|"invalid catalog")?;
  let d=Definition::parse(def,&c).map_err(|_|"invalid workflow")?;
  if d.model!=model {return Err("model mismatch".into())}
  let (key,t)=d.transitions.iter().find(|(_,t)|t.automatic&&t.from==state).ok_or("automatic transition missing")?;
  let target=&d.states[&t.to];let due=target.sla_seconds.map(|s|now+s);
  let n=sqlx::query("UPDATE arum.workflow_instance SET state=$5,revision=$6,task_role=$7,due_epoch=$8 WHERE tenant_id=$1 AND company_id=$2 AND model_id=$3 AND id=$4 AND revision=$9").bind(self.scope.tenant).bind(self.scope.company).bind(&model).bind(id).bind(&t.to).bind(rev+1).bind(&target.task_role).bind(due).bind(rev).execute(&mut *tx).await?.rows_affected();
  if n!=1{return Err("workflow conflict".into())}
  sqlx::query("INSERT INTO arum.workflow_event(tenant_id,company_id,model_id,id,revision,transition_id,actor_id,actor_kind,from_state,to_state) VALUES($1,$2,$3,$4,$5,$6,NULL,'system',$7,$8)").bind(self.scope.tenant).bind(self.scope.company).bind(model).bind(id).bind(rev+1).bind(key).bind(state).bind(&t.to).execute(&mut *tx).await?;
  tx.commit().await?;Ok(true)
 }
}
pub enum Outcome { Sent, Retry(&'static str), Dead(&'static str) }
