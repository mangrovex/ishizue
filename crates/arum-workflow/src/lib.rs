#![forbid(unsafe_code)]
use arum_declarative::{Catalog,Data,Model};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};
#[derive(Debug,PartialEq,Eq)] pub enum Error{Invalid,Denied,Conflict}
type Result<T>=std::result::Result<T,Error>;
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State{pub label:String,pub task_role:Option<String>,pub sla_seconds:Option<i64>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition{pub label:String,pub from:String,pub to:String,pub role:String,#[serde(default)]pub different_from:Vec<String>,
 #[serde(default)]pub overdue_only:bool,#[serde(default)]pub automatic:bool,#[serde(default)]pub application_action:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition{pub version:u32,pub model:String,pub label:String,pub initial:String,pub start_role:String,pub start_when:Data,
 pub states:BTreeMap<String,State>,pub transitions:BTreeMap<String,Transition>}
fn id(v:&str)->bool{!v.is_empty()&&v.len()<=64&&!matches!(v,"constructor"|"prototype"|"__proto__")&&v.split('.').all(|p|!p.is_empty()&&p.as_bytes()[0].is_ascii_lowercase()&&p.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'_'))}
fn label(v:&str)->bool{!v.trim().is_empty()&&v.len()<=120&&!v.chars().any(char::is_control)}
fn role(v:&str)->bool{matches!(v,"seller"|"supervisor")}
fn has(v:&[String],r:&str)->bool{v.iter().any(|x|x==r)}
impl Definition {
 pub fn parse(v:Value,c:&Catalog)->Result<Self>{let d:Self=serde_json::from_value(v).map_err(|_|Error::Invalid)?;d.validate(c)?;Ok(d)}
 pub fn validate(&self,c:&Catalog)->Result<()>{
  if self.version!=1||!id(&self.model)||!label(&self.label)||!role(&self.start_role)||self.states.is_empty()||self.states.len()>24||self.transitions.is_empty()||self.transitions.len()>48||self.start_when.len()>8{return Err(Error::Invalid)}
  let m=c.model(&self.model,&self.start_role).map_err(|_|Error::Invalid)?;
  if !has(&m.create,&self.start_role)||self.states.get(&self.initial).and_then(|s|s.task_role.as_ref()).is_none(){return Err(Error::Invalid)}
  for (k,v) in &self.start_when {
   let f=m.fields.get(k).ok_or(Error::Invalid)?;
   if !has(&f.read,&self.start_role)||!f.write.is_empty()||f.default.as_ref()!=Some(v){return Err(Error::Invalid)}
  }
  for (k,s) in &self.states{
   if !id(k)||!label(&s.label)||!(match (&s.task_role,s.sla_seconds){(None,None)=>true,(Some(r),Some(t))=>role(r)&&(1..=604800).contains(&t),_=>false}){return Err(Error::Invalid)}
   let outgoing=self.transitions.values().filter(|t|&t.from==k).count();
   if (s.task_role.is_some())!=(outgoing>0){return Err(Error::Invalid)}
  }
  for (k,t) in &self.transitions{
   if !id(k)||k=="start"||!label(&t.label)||!role(&t.role)||!self.states.contains_key(&t.to)||
     self.states.get(&t.from).and_then(|s|s.task_role.as_deref())!=Some(t.role.as_str())||t.different_from.len()>4||t.different_from.iter().collect::<BTreeSet<_>>().len()!=t.different_from.len()||
     t.different_from.iter().any(|x|x==k||(x!="start"&&!self.transitions.contains_key(x))){return Err(Error::Invalid)}
   if t.automatic && (!t.overdue_only || t.application_action.is_some() || !t.different_from.is_empty() || self.transitions.values().filter(|x|x.automatic && x.from==t.from).count()!=1){return Err(Error::Invalid)}
   if c.model(&self.model,&t.role).is_err(){return Err(Error::Invalid)}
   if let Some(a)=&t.application_action{
    let a=m.actions.get(a).ok_or(Error::Invalid)?;
    if !has(&a.roles,&t.role)||self.states[&t.to].task_role.is_some(){return Err(Error::Invalid)}
   }
  }
  // Reject cycles and unreachable nodes. Bounded DFS; no user code.
  fn visit(d:&Definition,s:&str,stack:&mut BTreeSet<String>,done:&mut BTreeSet<String>)->Result<()>{
   if done.contains(s){return Ok(())}
   if !stack.insert(s.to_owned()){return Err(Error::Invalid)}
   for t in d.transitions.values().filter(|t|t.from==s){visit(d,&t.to,stack,done)?;}
   stack.remove(s);done.insert(s.to_owned());Ok(())
  }
  let mut done=BTreeSet::new();visit(self,&self.initial,&mut BTreeSet::new(),&mut done)?;
  if done.len()!=self.states.len(){return Err(Error::Invalid)}
  // Every separation-of-duty predecessor must appear on every path to transition source.
  for (key,t) in &self.transitions {
   for prior in &t.different_from{
    if prior=="start"{continue}
    if self.transitions[prior].automatic{return Err(Error::Invalid)}
    let mut reachable=BTreeSet::new();let mut todo=vec![self.initial.clone()];
    while let Some(s)=todo.pop(){if !reachable.insert(s.clone()){continue}
     for (k,e) in &self.transitions{if k!=prior&&e.from==s{todo.push(e.to.clone());}}
    }
    if reachable.contains(&t.from)||key==prior{return Err(Error::Invalid)}
   }
  }
  Ok(())
 }
 pub fn can_start(&self,role:&str,data:&Data)->bool{role==self.start_role&&self.start_when.iter().all(|(k,v)|data.get(k)==Some(v))}
 pub fn allowed(&self,key:&str,state:&str,role:&str,actor:i64,history:&BTreeMap<String,i64>,overdue:bool)->Result<&Transition>{
  let t=self.transitions.get(key).ok_or(Error::Denied)?;
  if t.role!=role||t.different_from.iter().any(|k|history.get(k).is_none_or(|a|*a==actor)){return Err(Error::Denied)}
  if t.from!=state||(t.overdue_only&&!overdue){return Err(Error::Conflict)}
  Ok(t)
 }
 pub fn options(&self,state:&str,role:&str,actor:i64,history:&BTreeMap<String,i64>,overdue:bool)->Value{
  let a:Vec<_>=self.transitions.iter().filter(|(k,_)|self.allowed(k,state,role,actor,history,overdue).is_ok()).map(|(k,t)|json!({"id":k,"label":t.label})).collect();json!(a)
 }
 pub fn effect(&self,t:&Transition,m:&Model,role:&str,data:Data)->Result<Data>{
  match &t.application_action{Some(a)=>m.act(role,data,a).map_err(|e|match e{arum_declarative::Error::Denied=>Error::Denied,arum_declarative::Error::Conflict=>Error::Conflict,_=>Error::Invalid}),None=>Ok(data)}
 }
}
