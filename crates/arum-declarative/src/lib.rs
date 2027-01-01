#![forbid(unsafe_code)]
use serde::{Deserialize,Serialize};
use serde_json::{Value,Map,json};
use std::collections::{BTreeMap,BTreeSet};
pub type Data=BTreeMap<String,Value>;
pub const MAX_INT:i64=9_007_199_254_740_991;
#[derive(Debug,PartialEq,Eq)] pub enum Error{Invalid,Denied,Conflict,Missing}
type Result<T>=std::result::Result<T,Error>;
#[derive(Debug,Clone,Copy,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")] pub enum Kind{Text,Integer,Boolean,MoneyMinor}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)] pub struct Field{
 pub label:String,pub kind:Kind,pub required:bool,pub read:Vec<String>,pub write:Vec<String>,
 #[serde(default)] pub default:Option<Value>,#[serde(default)] pub min:Option<i64>,#[serde(default)] pub max:Option<i64>
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)] pub struct View{pub form:Vec<String>,pub list:Vec<String>}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)] pub enum Condition{Eq{field:String,value:Value},Gte{field:String,value:i64}}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)] pub struct Action{pub label:String,pub roles:Vec<String>,pub when:Vec<Condition>,pub set:Data}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)] pub struct Model{
 pub label:String,pub create:Vec<String>,pub edit:Vec<String>,pub fields:BTreeMap<String,Field>,pub view:View,pub actions:BTreeMap<String,Action>
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)] pub struct Menu{pub label:String,pub model:String}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)] pub struct Catalog{pub version:u32,pub models:BTreeMap<String,Model>,pub menus:Vec<Menu>}
fn id(s:&str)->bool{!s.is_empty()&&s.len()<=64&&!matches!(s,"constructor"|"prototype"|"__proto__")&&s.split('.').all(|p|!p.is_empty()&&p.as_bytes()[0].is_ascii_lowercase()&&p.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'_'))}
fn label(s:&str)->bool{!s.trim().is_empty()&&s.len()<=120&&!s.chars().any(char::is_control)}
fn has(roles:&[String],role:&str)->bool{roles.iter().any(|r|r==role)}
fn roles(rs:&[String],write:bool)->bool{rs.iter().all(|r|matches!(r.as_str(),"seller"|"supervisor"|"viewer")&&(!write||r!="viewer"))&&rs.iter().collect::<BTreeSet<_>>().len()==rs.len()}
fn unique(xs:&[String])->bool{xs.iter().collect::<BTreeSet<_>>().len()==xs.len()}
impl Field{
 fn accepts(&self,v:&Value)->bool{
  match self.kind{
   Kind::Text=>v.as_str().is_some_and(|s|s.len()<=512&&!s.contains('\0')&&(!self.required||!s.trim().is_empty())),
   Kind::Boolean=>v.is_boolean(),
   Kind::Integer|Kind::MoneyMinor=>v.as_i64().is_some_and(|n|(-MAX_INT..=MAX_INT).contains(&n)&&
     (self.kind!=Kind::MoneyMinor||n>=0)&&self.min.is_none_or(|m|n>=m)&&self.max.is_none_or(|m|n<=m)),
  }
 }
 fn readable(&self,role:&str)->bool{has(&self.read,role)}
 fn writable(&self,role:&str)->bool{has(&self.write,role)&&self.readable(role)}
}
impl Catalog{
 pub fn parse(v:Value)->Result<Self>{let c:Self=serde_json::from_value(v).map_err(|_|Error::Invalid)?;c.validate()?;Ok(c)}
 pub fn validate(&self)->Result<()>{
  if self.version!=1||self.models.is_empty()||self.models.len()>16||self.menus.len()>32{return Err(Error::Invalid)}
  for (mid,m) in &self.models{
   if !id(mid)||!label(&m.label)||!roles(&m.create,true)||!roles(&m.edit,true)||m.fields.is_empty()||m.fields.len()>32||m.actions.len()>16{return Err(Error::Invalid)}
   for (k,f) in &m.fields{
    if !id(k)||!label(&f.label)||!roles(&f.read,false)||!roles(&f.write,true)||f.write.iter().any(|r|!has(&f.read,r))||
      f.default.as_ref().is_some_and(|v|!f.accepts(v))||f.min.zip(f.max).is_some_and(|(a,b)|a>b)||
      ((f.min.is_some()||f.max.is_some())&&!matches!(f.kind,Kind::Integer|Kind::MoneyMinor))||
      (f.required&&f.default.is_none()&&m.create.iter().any(|r|!f.writable(r)||!m.view.form.contains(k))){return Err(Error::Invalid)}
   }
   for xs in [&m.view.form,&m.view.list]{if !unique(xs)||xs.iter().any(|k|!m.fields.contains_key(k)){return Err(Error::Invalid)}}
   for (key,a) in &m.actions{
    if !id(key)||!label(&a.label)||!roles(&a.roles,true)||a.roles.is_empty()||a.when.is_empty()||a.when.len()>8||a.set.is_empty()||a.set.len()>8{return Err(Error::Invalid)}
    for c in &a.when{
     let (k,v,numeric)=match c{Condition::Eq{field,value}=>(field,value.clone(),false),Condition::Gte{field,value}=>(field,json!(value),true)};
     let f=m.fields.get(k).ok_or(Error::Invalid)?;
     if !f.accepts(&v)||(numeric&&!matches!(f.kind,Kind::Integer|Kind::MoneyMinor))||a.roles.iter().any(|r|!f.readable(r)){return Err(Error::Invalid)}
    }
    for (k,v) in &a.set{let f=m.fields.get(k).ok_or(Error::Invalid)?;
     // State transitions are server-managed; never set a directly writable field.
     if !f.write.is_empty()||!f.accepts(v)||a.roles.iter().any(|r|!f.readable(r)){return Err(Error::Invalid)}
    }
   }
  }
  let mut seen=BTreeSet::new();
  for menu in &self.menus{if !label(&menu.label)||!self.models.contains_key(&menu.model)||!seen.insert(&menu.model){return Err(Error::Invalid)}}
  Ok(())
 }
 pub fn model(&self,id:&str,role:&str)->Result<&Model>{let m=self.models.get(id).ok_or(Error::Missing)?;if !m.fields.values().any(|f|f.readable(role)){return Err(Error::Denied)}Ok(m)}
 pub fn projection(&self,role:&str)->Value{
  let models:Map<String,Value>=self.models.iter().filter_map(|(k,m)|self.model(k,role).ok().map(|_|(k.clone(),m.descriptor(role)))).collect();
  let menus:Vec<_>=self.menus.iter().filter(|m|models.contains_key(&m.model)).collect();
  json!({"version":self.version,"models":models,"menus":menus})
 }
}
impl Model{
 pub fn descriptor(&self,role:&str)->Value{
  let fields:Map<String,Value>=self.fields.iter().filter(|(_,f)|f.readable(role)).map(|(k,f)|(k.clone(),json!({"label":f.label,"kind":f.kind,"required":f.required,"writable":f.writable(role),"default":f.default,"min":f.min,"max":f.max}))).collect();
  let form:Vec<_>=self.view.form.iter().filter(|k|fields.contains_key(*k)).collect();
  let list:Vec<_>=self.view.list.iter().filter(|k|fields.contains_key(*k)).collect();
  let actions:Map<String,Value>=self.actions.iter().filter(|(_,a)|has(&a.roles,role)).map(|(k,a)|(k.clone(),json!({"label":a.label}))).collect();
  json!({"label":self.label,"create":has(&self.create,role),"edit":has(&self.edit,role),"fields":fields,"form":form,"list":list,"actions":actions})
 }
 pub fn project(&self,role:&str,d:&Data)->Data{d.iter().filter(|(k,_)|self.fields.get(*k).is_some_and(|f|f.readable(role))).map(|(k,v)|(k.clone(),v.clone())).collect()}
 fn check(&self,d:&Data)->Result<()>{
  for (k,v) in d{if !self.fields.get(k).is_some_and(|f|f.accepts(v)){return Err(Error::Invalid)}}
  if self.fields.iter().any(|(k,f)|f.required&&!d.contains_key(k)){return Err(Error::Invalid)}
  Ok(())
 }
 fn merge(&self,role:&str,d:&mut Data,input:Data)->Result<()>{
  for (k,v) in input{let f=self.fields.get(&k).ok_or(Error::Denied)?;if !f.writable(role){return Err(Error::Denied)}
   if !f.accepts(&v){return Err(Error::Invalid)}d.insert(k,v);}
  self.check(d)
 }
 pub fn create(&self,role:&str,input:Data)->Result<Data>{
  if !has(&self.create,role){return Err(Error::Denied)}
  let mut d:Data=self.fields.iter().filter_map(|(k,f)|f.default.clone().map(|v|(k.clone(),v))).collect();self.merge(role,&mut d,input)?;Ok(d)
 }
 pub fn edit(&self,role:&str,mut d:Data,input:Data)->Result<Data>{
  if !has(&self.edit,role){return Err(Error::Denied)}
  if input.is_empty(){return Err(Error::Invalid)}self.merge(role,&mut d,input)?;Ok(d)
 }
 pub fn act(&self,role:&str,mut d:Data,key:&str)->Result<Data>{
  let a=self.actions.get(key).ok_or(Error::Denied)?;if !has(&a.roles,role){return Err(Error::Denied)}
  if !a.when.iter().all(|c|match c{Condition::Eq{field,value}=>d.get(field)==Some(value),Condition::Gte{field,value}=>d.get(field).and_then(Value::as_i64).is_some_and(|n|n>=*value)}){return Err(Error::Conflict)}
  d.extend(a.set.clone());self.check(&d)?;Ok(d)
 }
}
