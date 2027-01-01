//! Isolated operator CLI, not an HTTP endpoint. One immutable v1 catalog per tenant.
use arum_declarative::Catalog;
use sqlx::{postgres::PgPoolOptions,types::Json};
#[tokio::main]
async fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=std::env::args().collect();
 if args.len()!=4{return Err("Usage: install_application TENANT LAB_ADMIN FILE".into())}
 let tenant:i64=args[1].parse()?;let actor:i64=args[2].parse()?;
 if tenant<=0||actor<=0{return Err("Invalid tenant / admin".into())}
 let bytes=std::fs::read(&args[3])?;if bytes.len()>128*1024{return Err("Catalog too large".into())}
 let c=Catalog::parse(serde_json::from_slice(&bytes)?).map_err(|_|"Invalid declarative catalog")?;
 let pool=PgPoolOptions::new().max_connections(1).connect(&arum_security::secrets::read("ARUM_META_URL")?).await?;
 let safe:bool=sqlx::query_scalar("SELECT current_user='arum_meta' AND session_user='arum_meta' AND NOT rolsuper AND NOT rolbypassrls AND NOT rolcreaterole AND NOT rolcreatedb AND NOT rolreplication AND NOT pg_has_role(current_user,'arum_migrator','MEMBER') AND NOT EXISTS(SELECT 1 FROM pg_auth_members m WHERE m.member=(SELECT oid FROM pg_roles WHERE rolname=current_user)) FROM pg_roles WHERE rolname=current_user").fetch_one(&pool).await?;
 if !safe{return Err("Unsafe role".into())}
 let mut tx=pool.begin().await?;
 sqlx::query("SELECT set_config('arum.meta_tenant',$1,true),set_config('arum.meta_actor',$2,true)").bind(tenant.to_string()).bind(actor.to_string()).execute(&mut *tx).await?;
 let authorized:bool=sqlx::query_scalar("SELECT arum.meta_authorized($1)").bind(tenant).fetch_one(&mut *tx).await?;
 if !authorized{return Err("Metadata administrator denied".into())}
 sqlx::query("INSERT INTO arum.application_catalog(tenant_id,version,definition,created_by) VALUES($1,1,$2,$3)").bind(tenant).bind(Json(c)).bind(actor).execute(&mut *tx).await?;
 tx.commit().await?;println!("Catalog installed, immutable version 1");Ok(())
}
