use arum_declarative::{Catalog,Data,Error};
use serde_json::{json,Value};
fn raw()->Value{serde_json::from_str(include_str!("../../../applications/operations.json")).unwrap()}
fn data(v:Value)->Data{serde_json::from_value(v).unwrap()}
#[test] fn role_projection_and_write_validation(){
 let c=Catalog::parse(raw()).unwrap();let m=c.model("operations.request","seller").unwrap();
 let d=m.create("seller",data(json!({"title":"Transport","units":2,"cost_minor":1200}))).unwrap();
 assert_eq!(d["confirmed"],false);assert!(!m.project("seller",&d).contains_key("internal_note"));
 assert!(!m.project("viewer",&d).contains_key("cost_minor"));
 assert!(c.projection("viewer")["models"]["operations.request"]["fields"].get("cost_minor").is_none());
 assert_eq!(m.create("viewer",Data::new()),Err(Error::Denied));
 assert_eq!(m.edit("seller",d.clone(),data(json!({"confirmed":true}))),Err(Error::Denied));
 assert_eq!(m.edit("seller",d.clone(),data(json!({"internal_note":"x"}))),Err(Error::Denied));
 assert_eq!(m.edit("seller",d.clone(),data(json!({"units":0}))),Err(Error::Invalid));
 assert_eq!(m.edit("seller",d.clone(),data(json!({"cost_minor":1.5}))),Err(Error::Invalid));
 assert_eq!(m.act("seller",d.clone(),"confirm"),Err(Error::Denied));
 let next=m.act("supervisor",d,"confirm").unwrap();assert_eq!(next["confirmed"],true);
 assert_eq!(m.act("supervisor",next,"confirm"),Err(Error::Conflict));
}
#[test] fn rejects_unknown_keys_and_hidden_rule_operands(){
 let mut d=raw();d["models"]["operations.request"]["script"]=json!("eval");assert!(Catalog::parse(d).is_err());
 let mut d=raw();d["models"]["operations.request"]["actions"]["confirm"]["roles"]=json!(["seller"]);
 d["models"]["operations.request"]["actions"]["confirm"]["when"]=json!([{"op":"eq","field":"internal_note","value":"x"}]);
 assert!(Catalog::parse(d).is_err());
 let mut d=raw();d["models"]["operations.request"]["actions"]["confirm"]["set"]=json!({"units":7});assert!(Catalog::parse(d).is_err());
}
