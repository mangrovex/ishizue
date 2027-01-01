use arum_persistence::{PgStore, LabActor, Scope, Error};
use sqlx::postgres::PgPoolOptions;
use std::sync::atomic::{AtomicI64,Ordering};
static SEQ:AtomicI64=AtomicI64::new(0);
fn id()->i64 {
    i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros()).unwrap()*100 + SEQ.fetch_add(1,Ordering::Relaxed)%100
}
fn url()->String { std::env::var("ARUM_APP_URL").expect("lab URL") }
const A:Scope=Scope{tenant:1,company:1};
const B:Scope=Scope{tenant:1,company:2};
const C:Scope=Scope{tenant:2,company:1};
#[tokio::test]
#[ignore = "requires isolated PostgreSQL lab and seeded fixtures"]
async fn scoped_membership_and_exact_money() {
    let s=PgStore::connect(&url(),1).await.unwrap(); let n=id();
    let q=s.create(LabActor::Seller,A,n,2,1025).await.unwrap(); assert_eq!(q.total_minor,2050);
    assert_eq!(s.read(LabActor::OtherCompany,B,n).await,Err(Error::NotFound));
    assert_eq!(s.read(LabActor::OtherTenant,C,n).await,Err(Error::NotFound));
    assert_eq!(s.read(LabActor::OtherCompany,A,n).await,Err(Error::Denied));
    assert_eq!(s.read(LabActor::Inactive,A,n).await,Err(Error::Denied));
    assert_eq!(s.create(LabActor::Viewer,A,id(),1,1).await,Err(Error::Denied));
    assert_eq!(s.create(LabActor::Seller,A,id(),i64::MAX,2).await,Err(Error::Overflow));
    // Same numeric ID in other tenant is legal: composite key.
    assert!(s.create(LabActor::OtherSeller,C,n,1,100).await.is_ok());
    assert_eq!(s.read(LabActor::Seller,A,n).await.unwrap().total_minor,2050);
    assert_eq!(s.read(LabActor::OtherTenant,C,n).await.unwrap().total_minor,100);
}
#[tokio::test]
#[ignore = "requires isolated PostgreSQL lab and seeded fixtures"]
async fn concurrent_replay_and_atomic_side_effects() {
    let s=PgStore::connect(&url(),4).await.unwrap(); let n=id();
    s.create(LabActor::Seller,A,n,2,1025).await.unwrap();
    s.submit(LabActor::Seller,A,n,0).await.unwrap();
    let key=format!("concurrent-{n}");
    assert_eq!(s.approve(LabActor::Seller,A,n,1,&key).await,Err(Error::Denied));
    let (x,y)=tokio::join!(s.approve(LabActor::Supervisor,A,n,1,&key),s.approve(LabActor::Supervisor,A,n,1,&key));
    let o=x.unwrap(); assert_eq!(y.unwrap(),o); assert_eq!(o.total_minor,2050);
    assert_eq!(s.approve(LabActor::Supervisor,A,n,0,&key).await,Err(Error::Conflict));
    assert_eq!(s.approve(LabActor::Supervisor,A,n,1,"different-key").await,Err(Error::Conflict));
    assert_eq!(s.counts(LabActor::Supervisor,A,n).await.unwrap(),(1,1,1));
}
#[tokio::test]
#[ignore = "requires isolated PostgreSQL lab and seeded fixtures"]
async fn raw_app_rls_and_pool_reset() {
    let s=PgStore::connect(&url(),1).await.unwrap(); let n=id();
    s.create(LabActor::Seller,A,n,1,100).await.unwrap();
    let pool=PgPoolOptions::new().max_connections(1).connect(&url()).await.unwrap();
    let count:i64=sqlx::query_scalar("SELECT count(*) FROM arum.quotation").fetch_one(&pool).await.unwrap(); assert_eq!(count,0);
    let rls:i64=sqlx::query_scalar("SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace WHERE n.nspname='arum' AND c.relname IN ('membership','quotation','sales_order','audit_event','outbox_event','idempotency') AND c.relkind='r' AND c.relrowsecurity AND c.relforcerowsecurity AND pg_get_userbyid(c.relowner) <> current_user").fetch_one(&pool).await.unwrap();
    assert_eq!(rls,6);
    let mut tx=pool.begin().await.unwrap();
    let pid:i32=sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&mut *tx).await.unwrap();
    sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','1',true)").execute(&mut *tx).await.unwrap();
    let c:i64=sqlx::query_scalar("SELECT count(*) FROM arum.quotation WHERE id=$1").bind(n).fetch_one(&mut *tx).await.unwrap(); assert_eq!(c,1);
    let changed=sqlx::query("UPDATE arum.quotation SET status='pending',revision=1 WHERE tenant_id=2 AND company_id=1 AND id=$1").bind(n).execute(&mut *tx).await.unwrap().rows_affected();
    assert_eq!(changed,0);
    let cross=sqlx::query("INSERT INTO arum.quotation(tenant_id,company_id,id,total_minor,created_by) VALUES(2,1,$1,100,6)").bind(n).execute(&mut *tx).await;
    assert_eq!(cross.unwrap_err().as_database_error().unwrap().code().as_deref(),Some("42501"));
    tx.rollback().await.unwrap();
    let next:i32=sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&pool).await.unwrap(); assert_eq!(pid,next);
    let count:i64=sqlx::query_scalar("SELECT count(*) FROM arum.quotation").fetch_one(&pool).await.unwrap(); assert_eq!(count,0);
    let mut tx=pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','1',true)").execute(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    let after_commit:i64=sqlx::query_scalar("SELECT count(*) FROM arum.quotation").fetch_one(&pool).await.unwrap();
    assert_eq!(after_commit,0);
    let denied=sqlx::query("DELETE FROM arum.audit_event").execute(&pool).await.unwrap_err();
    assert_eq!(denied.as_database_error().unwrap().code().as_deref(),Some("42501"));
}
#[tokio::test]
#[ignore = "requires isolated PostgreSQL lab and seeded fixtures"]
async fn app_rejects_migration_role() {
    let u=std::env::var("ARUM_MIGRATOR_URL").expect("lab migration URL");
    assert!(matches!(PgStore::connect(&u,1).await,Err(Error::UnsafeRole)));
}
