use arum_declarative::Catalog;
use arum_workflow::Definition;
use sqlx::{postgres::PgPoolOptions,types::Json};
#[tokio::main]
async fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=std::env::args().collect();if a.len()!=4{return Err("Usage: install_workflow TENANT LAB_ADMIN FILE".into())}
 let tenant:i64=a[1].parse()?;let actor:i64=a[2].parse()?;if tenant<=0||actor<=0{return Err("Invalid scope".into())}
 let bytes=std::fs::read(&a[3])?;if bytes.len()>64*1024{return Err("Definition too large".into())}
 let pool=PgPoolOptions::new().max_connections(1).connect(&arum_security::secrets::read("ARUM_META_URL")?).await?;
 let safe:bool=sqlx::query_scalar("SELECT current_user='arum_meta' AND session_user='arum_meta' AND NOT rolsuper AND NOT rolbypassrls AND NOT rolcreaterole AND NOT rolcreatedb AND NOT rolreplication AND NOT pg_has_role(current_user,'arum_migrator','MEMBER') AND NOT EXISTS(SELECT 1 FROM pg_auth_members m WHERE m.member=(SELECT oid FROM pg_roles WHERE rolname=current_user)) FROM pg_roles WHERE rolname=current_user").fetch_one(&pool).await?;
 if !safe{return Err("Unsafe role".into())}
 let mut tx=pool.begin().await?;
 sqlx::query("SELECT set_config('arum.meta_tenant',$1,true),set_config('arum.meta_actor',$2,true)").bind(tenant.to_string()).bind(actor.to_string()).execute(&mut *tx).await?;
 let authorized:bool=sqlx::query_scalar("SELECT arum.meta_authorized($1)").bind(tenant).fetch_one(&mut *tx).await?;if !authorized{return Err("Administrator denied".into())}
 sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))").bind(format!("arum:workflow:{tenant}")).execute(&mut *tx).await?;
 let Json(v):Json<serde_json::Value>=sqlx::query_scalar("SELECT definition FROM arum.application_catalog WHERE tenant_id=$1 AND version=1").bind(tenant).fetch_one(&mut *tx).await?;
 let c=Catalog::parse(v).map_err(|_|"Invalid catalog")?;let d=Definition::parse(serde_json::from_slice(&bytes)?,&c).map_err(|_|"Invalid workflow")?;
 sqlx::query("INSERT INTO arum.workflow_definition(tenant_id,model_id,version,definition,created_by) VALUES($1,$2,1,$3,$4)").bind(tenant).bind(&d.model).bind(Json(&d)).bind(actor).execute(&mut *tx).await?;
 tx.commit().await?;println!("Workflow installed");Ok(())
}
