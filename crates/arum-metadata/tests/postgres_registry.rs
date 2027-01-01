use arum_metadata::{registry::{self,Package},persistence::{RegistryStore,LabAdmin,Error}};
use std::path::Path;
use sqlx::postgres::PgPoolOptions;

fn load()->Vec<Package>{["sales.core","sales.review"].iter().map(|m| registry::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules").join(m)).unwrap()).collect()}
fn url()->String{std::env::var("ARUM_META_URL").expect("fresh lab URL")}
#[tokio::test]
#[ignore="requires freshly seeded Phase 1C lab; modifies ONLY synthetic registry"]
async fn durable_publish_upgrade_rollback_and_replay(){
    let p=load();let db=RegistryStore::connect(&url(),4).await.unwrap();
    // Requires a fresh tenant 1 registry. Fail rather than reset existing state.
    assert!(db.active(1,LabAdmin::TenantOne).await.unwrap().is_none());
    let a=db.publish(1,LabAdmin::TenantOne,0,&p[..1]).await.unwrap();
    let b=db.publish(1,LabAdmin::TenantOne,a.revision,&p).await.unwrap();
    assert_eq!(b.generation,2); assert!(b.snapshot.models["sales.quotation"].fields.contains_key("sales.review.note"));
    let replay=db.publish(1,LabAdmin::TenantOne,b.revision,&p).await.unwrap();assert_eq!(b,replay);
    assert_eq!(db.publish(1,LabAdmin::TenantOne,0,&p).await,Err(Error::Conflict));
    let fresh=RegistryStore::connect(&url(),1).await.unwrap();assert_eq!(fresh.active(1,LabAdmin::TenantOne).await.unwrap(),Some(b.clone()));
    assert_eq!(fresh.active(2,LabAdmin::TenantTwo).await.unwrap(),None);
    assert_eq!(fresh.active(1,LabAdmin::TenantTwo).await,Err(Error::Denied));
    assert_eq!(fresh.active(1,LabAdmin::Inactive).await,Err(Error::Denied));
    let old=db.rollback(1,LabAdmin::TenantOne,b.revision,a.generation).await.unwrap();
    assert_eq!(old.generation,a.generation);assert_eq!(old.revision,3);
    assert_eq!(old.snapshot,a.snapshot);
    let mut malicious=p.clone();malicious[1].definition.extensions[0].fields[0].kind=registry::Kind::Integer;
    // A new core artifact is inserted before version reuse is detected in sales.review.
    malicious[0].manifest.version=semver::Version::new(0,1,1);
    assert_eq!(db.publish(1,LabAdmin::TenantOne,old.revision,&malicious).await,Err(Error::VersionReuse));
    assert_eq!(db.active(1,LabAdmin::TenantOne).await.unwrap(),Some(old.clone()));
    let mut next=p.clone();
    next[0].manifest.version=semver::Version::new(0,1,1);
    next[0].definition.models[0].fields.push(registry::Field{id:"memo".into(),kind:registry::Kind::Text,required:false,target:None});
    // A different digest of the same new core version can succeed only if the failed Tx rolled back.
    let (x,y)=tokio::join!(db.publish(1,LabAdmin::TenantOne,old.revision,&next),db.publish(1,LabAdmin::TenantOne,old.revision,&next));
    assert!(matches!((&x,&y),(Ok(_),Err(Error::Conflict))|(Err(Error::Conflict),Ok(_))));
}
#[tokio::test]
#[ignore="requires isolated Phase 1C PostgreSQL lab"]
async fn raw_rls_and_role_separation(){
    let pool=PgPoolOptions::new().max_connections(1).connect(&url()).await.unwrap();
    let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.registry_generation").fetch_one(&pool).await.unwrap();assert_eq!(n,0);
    let mut tx=pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('arum.meta_tenant','2',true),set_config('arum.meta_actor','102',true)").execute(&mut *tx).await.unwrap();
    let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.registry_generation WHERE tenant_id=1").fetch_one(&mut *tx).await.unwrap();assert_eq!(n,0);
    let e=sqlx::query("INSERT INTO arum.module_artifact(tenant_id,module_id,version,digest) VALUES(1,'test.cross','1.0.0',repeat('0',64))").execute(&mut *tx).await.unwrap_err();
    assert_eq!(e.as_database_error().unwrap().code().as_deref(),Some("42501"));
    tx.rollback().await.unwrap();
    let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.registry_generation").fetch_one(&pool).await.unwrap();assert_eq!(n,0);
    assert!(sqlx::query("DELETE FROM arum.registry_generation").execute(&pool).await.is_err());
    assert!(sqlx::query("SELECT * FROM arum.quotation").execute(&pool).await.is_err());
    let app=std::env::var("ARUM_APP_URL").unwrap();
    assert!(matches!(RegistryStore::connect(&app,1).await,Err(Error::UnsafeRole)));
}
