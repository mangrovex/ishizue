use arum_workflow::{Definition,Error};
use arum_declarative::{Catalog,Data};
use serde_json::{Value,json};
use std::collections::BTreeMap;
fn raw()->Value{serde_json::from_str(include_str!("../../../workflows/operations-approval.json")).unwrap()}
fn cat()->Catalog{Catalog::parse(serde_json::from_str(include_str!("../../../applications/operations.json")).unwrap()).unwrap()}
#[test]fn two_person_approval_and_sla(){
 let c=cat();let d=Definition::parse(raw(),&c).unwrap();let m=&c.models["operations.request"];
 let data:Data=serde_json::from_value(json!({"title":"A","units":2,"cost_minor":100,"confirmed":false})).unwrap();
 assert!(d.can_start("seller",&data));assert!(!d.can_start("viewer",&data));
 let mut h=BTreeMap::from([("start".into(),1)]);
 assert!(d.allowed("review_ok","review","supervisor",2,&h,false).is_ok());
 assert_eq!(d.allowed("approve","review","supervisor",3,&h,false).unwrap_err(),Error::Denied);
 h.insert("review_ok".into(),2);
 assert_eq!(d.allowed("approve","approval","supervisor",2,&h,false).unwrap_err(),Error::Denied);
 assert_eq!(d.allowed("escalate","approval","supervisor",2,&h,false).unwrap_err(),Error::Conflict);
 assert!(d.allowed("escalate","approval","supervisor",2,&h,true).is_ok());
 assert_eq!(d.allowed("approve_escalated","escalated","supervisor",2,&h,true).unwrap_err(),Error::Denied);
 let t=d.allowed("approve","approval","supervisor",8,&h,false).unwrap();assert_eq!(d.effect(t,m,"supervisor",data).unwrap()["confirmed"],true);
}
#[test]fn rejects_cycle_unknown_action_and_bypass(){
 let c=cat();let mut d=raw();d["transitions"]["approve"]["to"]=json!("review");assert!(Definition::parse(d,&c).is_err());
 let mut d=raw();d["transitions"]["approve"]["application_action"]=json!("execute_sql");assert!(Definition::parse(d,&c).is_err());
 let mut d=raw();d["transitions"]["review_ok"]["from"]=json!("approval");assert!(Definition::parse(d,&c).is_err());
 let mut d=raw();d["transitions"]["review_ok"]["different_from"]=json!(["approve"]);assert!(Definition::parse(d,&c).is_err());
}
