use arum_persistence::{PgStore,LabActor,Scope,Error};
use sqlx::PgPool;
const S:Scope=Scope{tenant:1,company:1};
#[tokio::test]
#[ignore="requires disposable Phase 1J initialized DB; no running API or worker"]
async fn scoped_rbac_abac_and_audit(){
 let store=PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(),2).await.unwrap();
 let gov=PgPool::connect(&std::env::var("ARUM_GOVERNOR_URL").unwrap()).await.unwrap();
 let audit=PgPool::connect(&std::env::var("ARUM_AUDITOR_URL").unwrap()).await.unwrap();
 let app=PgPool::connect(&std::env::var("ARUM_APP_URL").unwrap()).await.unwrap();
 let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
 let seller=LabActor::GovernanceSeller;let sup=LabActor::GovernanceSupervisor;
 store.create(LabActor::Seller,S,id,1,100).await.unwrap();
 assert_eq!(store.submit(seller,S,id,0).await,Err(Error::Denied));
 // Raw app connection under scoped trusted transaction: restrictive RLS also stops wrong owner.
 let mut tx=app.begin().await.unwrap();
 sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','9',true)").execute(&mut *tx).await.unwrap();
 let n=sqlx::query("UPDATE arum.quotation SET status='pending',revision=1 WHERE id=$1").bind(id).execute(&mut *tx).await.unwrap().rows_affected();
 assert_eq!(n,0);tx.rollback().await.unwrap();
 store.submit(LabActor::Seller,S,id,0).await.unwrap();
 let set="INSERT INTO arum.security_restriction(tenant_id,company_id,actor_id,denied,approval_limit_minor) VALUES(1,1,10,$1,$2) ON CONFLICT(tenant_id,company_id,actor_id) DO UPDATE SET denied=EXCLUDED.denied,approval_limit_minor=EXCLUDED.approval_limit_minor";
 sqlx::query(set).bind(Vec::<String>::new()).bind(Some(99_i64)).execute(&gov).await.unwrap();
 assert_eq!(store.approve(sup,S,id,1,"governance-test").await,Err(Error::Denied));
 sqlx::query(set).bind(vec!["quote.approve".to_owned()]).bind(Some(100_i64)).execute(&gov).await.unwrap();
 assert_eq!(store.approve(sup,S,id,1,"governance-test").await,Err(Error::Denied));
 sqlx::query(set).bind(Vec::<String>::new()).bind(Some(100_i64)).execute(&gov).await.unwrap();
 let key=format!("gov-{id}");assert!(store.approve(sup,S,id,1,&key).await.is_ok());
 // Revoke before idempotent replay: no stale grant can authorize replay.
 sqlx::query(set).bind(vec!["quote.approve".to_owned()]).bind(None::<i64>).execute(&gov).await.unwrap();
 assert_eq!(store.approve(sup,S,id,1,&key).await,Err(Error::Denied));
 sqlx::query(set).bind(Vec::<String>::new()).bind(None::<i64>).execute(&gov).await.unwrap();
 // deny cross-company, wrong credential and audit mutations
 assert!(sqlx::query("INSERT INTO arum.security_restriction(tenant_id,company_id,actor_id) VALUES(1,2,3)").execute(&gov).await.is_err());
 assert!(sqlx::query("UPDATE arum.governance_event SET details='{}'::jsonb").execute(&audit).await.is_err());
 assert!(sqlx::query("SELECT count(*) FROM arum.governance_event").execute(&app).await.is_err());
 let foreign:i64=sqlx::query_scalar("SELECT count(*) FROM arum.governance_event WHERE tenant_id<>1 OR company_id<>1").fetch_one(&audit).await.unwrap();assert_eq!(foreign,0);
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.governance_event WHERE event_kind LIKE 'quotation.%' AND object_id=$1").bind(id).fetch_one(&audit).await.unwrap();assert_eq!(n,3);
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.governance_event WHERE event_kind='restriction.change' AND subject_id=10").fetch_one(&audit).await.unwrap();assert!(n>=5);
}
