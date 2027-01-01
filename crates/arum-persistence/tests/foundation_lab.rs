use arum_persistence::{Error,LabActor,PgStore,Scope,foundation::{Create,Edit,Fields,Kind}};
use sqlx::postgres::PgPoolOptions;
const A:Scope=Scope{tenant:1,company:1};
const B:Scope=Scope{tenant:1,company:2};
const C:Scope=Scope{tenant:2,company:1};
fn fields(id:i64)->Fields{Fields{code:format!("F-{id}"),name:"Synthetic Foundation".into(),active:true,country:None,customer:false,supplier:false,category_id:None,unit_id:None}}
fn create(id:i64,f:Fields)->Create{Create{id,fields:f}}
#[tokio::test]
#[ignore="fresh disposable PostgreSQL lab; real roles and 0009 migration"]
async fn foundation_scope_roles_refs_revisions_and_audit(){
 let store=PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(),1).await.unwrap();
 let audit=PgPoolOptions::new().max_connections(1).connect(&std::env::var("ARUM_AUDITOR_URL").unwrap()).await.unwrap();
 let governor=PgPoolOptions::new().max_connections(1).connect(&std::env::var("ARUM_GOVERNOR_URL").unwrap()).await.unwrap();
 let app=PgPoolOptions::new().max_connections(1).connect(&std::env::var("ARUM_APP_URL").unwrap()).await.unwrap();
 let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
 let sup=LabActor::Supervisor;
 let countries=store.foundation_countries(LabActor::Viewer,A).await.unwrap();
 assert!(countries.iter().any(|p|p.country=="EC"&&p.currency=="USD"));
 assert_eq!(store.foundation_create(LabActor::Seller,A,Kind::Category,create(id,fields(id))).await,Err(Error::Denied));
 assert_eq!(store.foundation_create(LabActor::Viewer,A,Kind::Category,create(id,fields(id))).await,Err(Error::Denied));
 store.foundation_create(sup,A,Kind::Category,create(id,fields(id))).await.unwrap();
 assert_eq!(store.foundation_create(sup,A,Kind::Category,create(id,fields(id))).await,Err(Error::Conflict));
 store.foundation_create(LabActor::OtherTenant,C,Kind::Category,create(id,fields(id))).await.unwrap();
 store.foundation_create(LabActor::OtherCompany,B,Kind::Unit,create(id,fields(id))).await.unwrap();
 let mut f=fields(id);f.category_id=Some(id);f.unit_id=Some(id);
 assert_eq!(store.foundation_create(sup,A,Kind::Product,create(id,f.clone())).await,Err(Error::InvalidInput));
 store.foundation_create(sup,A,Kind::Unit,create(id,fields(id))).await.unwrap();
 store.foundation_create(sup,A,Kind::Product,create(id,f)).await.unwrap();
 let mut party=fields(id);party.country=Some("EC".into());party.customer=true;party.supplier=true;
 store.foundation_create(sup,A,Kind::Party,create(id,party.clone())).await.unwrap();
 assert_eq!(store.foundation_read(LabActor::OtherCompany,B,Kind::Party,id).await,Err(Error::NotFound));
 assert_eq!(store.foundation_read(sup,C,Kind::Party,id).await,Err(Error::Denied));
 assert_eq!(store.foundation_read(LabActor::Inactive,A,Kind::Party,id).await,Err(Error::Denied));
 party.active=false;
 let updated=store.foundation_edit(sup,A,Kind::Party,id,Edit{expected_revision:0,fields:party.clone()}).await.unwrap();
 assert_eq!(updated.revision,1);assert!(!updated.active);
 assert_eq!(store.foundation_edit(sup,A,Kind::Party,id,Edit{expected_revision:0,fields:party}).await,Err(Error::Conflict));
 let mut company=fields(id);company.country=Some("EC".into());
 assert_eq!(store.foundation_create(sup,A,Kind::Company,create(id,company.clone())).await,Err(Error::InvalidInput));
 let correct=store.foundation_create(sup,A,Kind::Company,create(1,company.clone())).await.unwrap();
 assert_eq!(correct.id,A.company);
 let mut branch=fields(id);branch.country=Some("EC".into());
 let created=store.foundation_create(sup,A,Kind::Branch,create(id,branch)).await.unwrap();
 assert_eq!(created.country.as_deref(),Some("EC"));
 assert_eq!(store.foundation_read(LabActor::Viewer,A,Kind::Branch,id).await.unwrap().id,id);
 let mut unsupported_country=fields(id+2);
 unsupported_country.country=Some("ZZ".into());
 assert_eq!(store.foundation_create(sup,A,Kind::Branch,create(id+2,unsupported_country)).await,Err(Error::InvalidInput));
 // Existing governance overlay must also stop new reads/writes; reset dedicated test principal afterwards.
 let set="INSERT INTO arum.security_restriction(tenant_id,company_id,actor_id,denied) VALUES(1,1,10,$1) ON CONFLICT(tenant_id,company_id,actor_id) DO UPDATE SET denied=EXCLUDED.denied";
 sqlx::query(set).bind(vec!["app.read".to_owned()]).execute(&governor).await.unwrap();
 assert_eq!(store.foundation_read(LabActor::GovernanceSupervisor,A,Kind::Party,id).await,Err(Error::Denied));
 assert_eq!(store.foundation_create(LabActor::GovernanceSupervisor,A,Kind::Branch,create(id,{let mut b=fields(id);b.country=Some("EC".into());b})).await,Err(Error::Denied));
 sqlx::query(set).bind(vec!["app.create".to_owned()]).execute(&governor).await.unwrap();
 assert_eq!(store.foundation_create(LabActor::GovernanceSupervisor,A,Kind::Category,create(id+3,fields(id+3))).await,Err(Error::Denied));
 sqlx::query(set).bind(vec!["app.edit".to_owned()]).execute(&governor).await.unwrap();
 assert_eq!(store.foundation_edit(LabActor::GovernanceSupervisor,A,Kind::Category,id,Edit{expected_revision:0,fields:fields(id)}).await,Err(Error::Denied));
 sqlx::query(set).bind(Vec::<String>::new()).execute(&governor).await.unwrap();
 // Cross-scope reads on raw app login fail closed without transaction-local scope.
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.business_master").fetch_one(&app).await.unwrap();assert_eq!(n,0);
 let mut tx=app.begin().await.unwrap();
 sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','2',true)").execute(&mut *tx).await.unwrap();
 sqlx::query("INSERT INTO arum.business_master(tenant_id,company_id,kind,id,code,name) VALUES(1,1,'category',$1,$2,'Rollback')").bind(id+1).bind(format!("RB-{id}")).execute(&mut *tx).await.unwrap();
 tx.rollback().await.unwrap();
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.governance_event WHERE event_kind='foundation.change' AND object_id=$1 AND model_id='party'").bind(id).fetch_one(&audit).await.unwrap();assert_eq!(n,2);
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.governance_event WHERE event_kind='foundation.change' AND object_id=$1").bind(id+1).fetch_one(&audit).await.unwrap();assert_eq!(n,0);
 assert!(sqlx::query("DELETE FROM arum.business_master").execute(&app).await.is_err());
 assert!(sqlx::query("SELECT id FROM arum.governance_event").fetch_optional(&app).await.is_err());
}
