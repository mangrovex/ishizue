use arum_persistence::{PgStore, LabActor, Scope, Error};
use std::sync::atomic::{AtomicI64,Ordering};
static SEQ:AtomicI64=AtomicI64::new(0);
fn id()->i64 {
    i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros()).unwrap()*100 + SEQ.fetch_add(1,Ordering::Relaxed)%100
}
fn url()->String { std::env::var("ARUM_APP_URL").expect("lab URL") }
const A:Scope=Scope{tenant:1,company:1};
const C:Scope=Scope{tenant:2,company:1};

#[tokio::test]
#[ignore = "requires isolated PostgreSQL lab and seeded fixtures"]
async fn bounded_quotation_page_role_and_scope(){
    let s=PgStore::connect(&url(),2).await.unwrap();
    let n=id();let n2=n+1;
    s.create(LabActor::Seller,A,n,1,111).await.unwrap();
    s.create(LabActor::Seller,A,n2,1,222).await.unwrap();
    s.create(LabActor::OtherSeller,C,n,1,999).await.unwrap();
    let (rows,next,role)=s.list_quotations(LabActor::Viewer,A,n-1,1).await.unwrap();
    assert_eq!(role,"viewer");assert_eq!(rows.len(),1);assert_eq!(rows[0].id,n);
    assert_eq!(rows[0].total_minor,111);assert_eq!(next,Some(n));
    let (rows,_,_)=s.list_quotations(LabActor::Seller,A,n,1).await.unwrap();
    assert_eq!(rows[0].id,n2);
    let (rows,_,role)=s.list_quotations(LabActor::OtherTenant,C,n-1,1).await.unwrap();
    assert_eq!(role,"supervisor");assert_eq!(rows[0].total_minor,999);
    assert_eq!(s.list_quotations(LabActor::Seller,C,0,25).await,Err(Error::Denied));
    assert_eq!(s.list_quotations(LabActor::Seller,A,0,101).await,Err(Error::InvalidInput));
}
