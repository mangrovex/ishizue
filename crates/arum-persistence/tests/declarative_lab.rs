use arum_persistence::{PgStore,Scope,Principal,LabActor,Error};
use serde_json::json;
#[tokio::test]
#[ignore="requires fresh 1F lab with application catalog installed for tenants 1 and 2"]
async fn scope_field_security_revision_and_actions(){
 let s=PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(),2).await.unwrap();
 let a=Scope{tenant:1,company:1};let b=Scope{tenant:2,company:1};
 let seller=||Principal::Lab(LabActor::Seller);let supervisor=||Principal::Lab(LabActor::Supervisor);let viewer=||Principal::Lab(LabActor::Viewer);
 let model="operations.request";let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
 let r=s.dynamic_create(seller(),a,model,id,serde_json::from_value(json!({"title":"A","units":2,"cost_minor":100})).unwrap()).await.unwrap();
 assert!(r["data"].get("internal_note").is_none());
 assert!(s.dynamic_read(viewer(),a,model,id).await.unwrap()["data"].get("cost_minor").is_none());
 assert_eq!(s.dynamic_read(seller(),b,model,id).await,Err(Error::Denied));
 assert_eq!(s.dynamic_read(Principal::Lab(LabActor::OtherTenant),b,model,id).await,Err(Error::NotFound));
 assert_eq!(s.dynamic_edit(seller(),a,model,id,0,serde_json::from_value(json!({"confirmed":true})).unwrap()).await,Err(Error::Denied));
 assert_eq!(s.dynamic_action(seller(),a,model,id,0,"confirm").await,Err(Error::Denied));
 let r=s.dynamic_action(supervisor(),a,model,id,0,"confirm").await.unwrap();assert_eq!(r["data"]["confirmed"],true);
 assert_eq!(s.dynamic_edit(seller(),a,model,id,0,serde_json::from_value(json!({"units":3})).unwrap()).await,Err(Error::Conflict));
 let p=s.dynamic_list(viewer(),a,model,id-1,1).await.unwrap();assert!(p["items"][0]["data"].get("cost_minor").is_none());
}
#[tokio::test]
#[ignore="requires isolated PostgreSQL lab"]
async fn dynamic_rls_without_context_and_role_separation(){
 let pool=sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&std::env::var("ARUM_APP_URL").unwrap()).await.unwrap();
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.dynamic_record").fetch_one(&pool).await.unwrap();assert_eq!(n,0);
 let n:i64=sqlx::query_scalar("SELECT count(tenant_id) FROM arum.application_catalog").fetch_one(&pool).await.unwrap();assert_eq!(n,0);
 assert!(sqlx::query("UPDATE arum.application_catalog SET definition='{}'::jsonb").execute(&pool).await.is_err());
 assert!(sqlx::query("SELECT * FROM arum.dynamic_audit").execute(&pool).await.is_err());
 let meta=sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&std::env::var("ARUM_META_URL").unwrap()).await.unwrap();
 assert!(sqlx::query("SELECT * FROM arum.dynamic_record").execute(&meta).await.is_err());
}
