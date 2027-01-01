#![forbid(unsafe_code)]
use arum_security::{Permission,secrets};
use sqlx::{PgPool,postgres::PgPoolOptions,types::Json};
use serde_json::Value;
type Result<T>=std::result::Result<T,Box<dyn std::error::Error+Send+Sync>>;
async fn connect(governor:bool)->Result<(PgPool,i64,i64)>{
 let role=if governor{"arum_governor"}else{"arum_auditor"};
 let url=secrets::read(if governor{"ARUM_GOVERNOR_URL"}else{"ARUM_AUDITOR_URL"})?;
 let pool=PgPoolOptions::new().max_connections(1).connect(&url).await?;
 let safe:bool=sqlx::query_scalar("SELECT current_user::text=$1 AND session_user::text=$1 AND NOT (rolsuper OR rolbypassrls OR rolcreaterole OR rolcreatedb OR rolreplication) AND NOT pg_has_role(current_user,'arum_migrator','MEMBER') AND NOT pg_has_role(current_user,'arum_app','MEMBER') AND NOT pg_has_role(current_user,'arum_meta','MEMBER') AND NOT pg_has_role(current_user,'arum_worker','MEMBER') AND NOT pg_has_role(current_user,$2::text::name,'MEMBER') AND NOT EXISTS(SELECT 1 FROM pg_auth_members m WHERE m.member=(SELECT oid FROM pg_roles WHERE rolname=current_user)) FROM pg_roles WHERE rolname=current_user").bind(role).bind(if governor{"arum_auditor"}else{"arum_governor"}).fetch_one(&pool).await?;
 if !safe{return Err("unsafe role".into())}
 let (t,c):(i64,i64)=sqlx::query_as("SELECT tenant_id,company_id FROM arum.governance_scope").fetch_one(&pool).await?;
 Ok((pool,t,c))
}
async fn run()->Result<()>{
 let a:Vec<String>=std::env::args().skip(1).collect();
 match a.as_slice(){
  [cmd,actor,deny,limit] if cmd=="set-restriction"=>{
   let actor:i64=actor.parse()?;if actor<=0{return Err("invalid actor".into())}
   let mut denied:Vec<String>=if deny=="-"{vec![]}else{deny.split(',').map(str::to_owned).collect()};
   if denied.len()>12||denied.iter().any(|p|Permission::parse(p).is_none()){return Err("unknown permission".into())}
   denied.sort();denied.dedup();
   let max:Option<i64>=if limit=="-"{None}else{let n:i64=limit.parse()?;if n<=0{return Err("invalid limit".into())}Some(n)};
   let (pool,t,c)=connect(true).await?;let mut tx=pool.begin().await?;
   sqlx::query("SET LOCAL lock_timeout='5s'").execute(&mut *tx).await?;
   sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))").bind(format!("arum:governance:{t}:{c}")).execute(&mut *tx).await?;
   sqlx::query("INSERT INTO arum.security_restriction(tenant_id,company_id,actor_id,denied,approval_limit_minor) VALUES($1,$2,$3,$4,$5) ON CONFLICT(tenant_id,company_id,actor_id) DO UPDATE SET denied=EXCLUDED.denied,approval_limit_minor=EXCLUDED.approval_limit_minor").bind(t).bind(c).bind(actor).bind(denied).bind(max).execute(&mut *tx).await?;
   tx.commit().await?;println!("Restriction recorded");
  }
  [cmd,after,limit] if cmd=="audit"=>{
   let after:i64=after.parse()?;let limit:i64=limit.parse()?;if after<0||!(1..=100).contains(&limit){return Err("invalid pagination".into())}
   let (pool,t,c)=connect(false).await?;
   let rows:Vec<Json<Value>>=sqlx::query_scalar("SELECT to_jsonb(e) FROM arum.governance_event e WHERE tenant_id=$1 AND company_id=$2 AND id>$3 ORDER BY id LIMIT $4").bind(t).bind(c).bind(after).bind(limit).fetch_all(&pool).await?;
   for Json(v) in rows{println!("{}",serde_json::to_string(&v)?);}
  }
  _=>return Err("invalid command".into())
 }
 Ok(())
}
#[tokio::main]
async fn main(){if run().await.is_err(){eprintln!("Governance operation denied or failed. Usage: set-restriction ACTOR DENIED_CSV_OR_- LIMIT_MINOR_OR_- | audit AFTER LIMIT");std::process::exit(1)}}
