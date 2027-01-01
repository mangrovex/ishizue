use arum_persistence::{PgStore,LabActor,Scope,Error};
use sqlx::postgres::PgPoolOptions;
const A:Scope=Scope{tenant:1,company:1};
const B:Scope=Scope{tenant:1,company:2};
const C:Scope=Scope{tenant:2,company:1};
#[tokio::test]
#[ignore="requires freshly initialized disposable Phase 1K DB and governance seed"]
async fn audit_rollback_pool_isolation_and_role_separation(){
 let app_url=std::env::var("ARUM_APP_URL").unwrap();
 let audit_url=std::env::var("ARUM_AUDITOR_URL").unwrap();
 let gov_url=std::env::var("ARUM_GOVERNOR_URL").unwrap();
 let worker_url=std::env::var("ARUM_WORKER_URL").unwrap();
 let store=PgStore::connect(&app_url,1).await.unwrap();
 for role in [&audit_url,&gov_url,&worker_url]{
  assert!(matches!(PgStore::connect(role,1).await,Err(Error::UnsafeRole)));
 }
 let app=PgPoolOptions::new().max_connections(1).connect(&app_url).await.unwrap();
 let audit=PgPoolOptions::new().max_connections(1).connect(&audit_url).await.unwrap();
 let governor=PgPoolOptions::new().max_connections(1).connect(&gov_url).await.unwrap();
 let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
 // Write and rollback a legitimate quotation via real app role; ledger must roll back too.
 let mut tx=app.begin().await.unwrap();
 sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','1',true)").execute(&mut *tx).await.unwrap();
 sqlx::query("INSERT INTO arum.quotation(tenant_id,company_id,id,total_minor,created_by) VALUES(1,1,$1,100,1)").bind(id).execute(&mut *tx).await.unwrap();
 tx.rollback().await.unwrap();
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.governance_event WHERE event_kind='quotation.create' AND object_id=$1").bind(id).fetch_one(&audit).await.unwrap();assert_eq!(n,0);
 assert_eq!(store.read(LabActor::Seller,A,id).await,Err(Error::NotFound));
 // Commit same numeric ID in two tenants; alternating calls reuse single pooled connection.
 store.create(LabActor::Seller,A,id,1,101).await.unwrap();
 store.create(LabActor::OtherSeller,C,id,1,202).await.unwrap();
 for _ in 0..4{
  assert_eq!(store.read(LabActor::Seller,A,id).await.unwrap().total_minor,101);
  assert_eq!(store.read(LabActor::OtherSeller,C,id).await.unwrap().total_minor,202);
  assert_eq!(store.read(LabActor::OtherCompany,B,id).await,Err(Error::NotFound));
  assert_eq!(store.read(LabActor::Seller,C,id).await,Err(Error::Denied));
 }
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.governance_event WHERE event_kind='quotation.create' AND object_id=$1").bind(id).fetch_one(&audit).await.unwrap();assert_eq!(n,1);
 assert!(sqlx::query("DELETE FROM arum.governance_event").execute(&audit).await.is_err());
 assert!(sqlx::query("SELECT id FROM arum.governance_event LIMIT 1").fetch_optional(&governor).await.is_err());
 assert!(sqlx::query("INSERT INTO arum.governance_event(tenant_id,company_id,db_login,event_kind,details) VALUES(1,1,current_user,'quotation.create','{}')").execute(&app).await.is_err());
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.quotation WHERE id=$1").bind(id).fetch_one(&app).await.unwrap();assert_eq!(n,0);
}
