#![forbid(unsafe_code)]
mod store;
mod webhook;
use store::{Store,Queue,Outcome,Result};
use webhook::Webhook;
use lapin::{Connection,ConnectionProperties,Channel,ExchangeKind,BasicProperties,options::*,types::{FieldTable,AMQPValue},Confirmation};
use futures_util::StreamExt;
use std::time::{Duration,Instant};
use arum_ops::{Observation,Operation,Outcome as TelemetryOutcome};
const EVENTS:&str="arum.events.v1";
const DEAD:&str="arum.dead.v1";
fn args(quorum:bool)->FieldTable {
 let mut a=FieldTable::default();if quorum{a.insert("x-queue-type".into(),AMQPValue::LongString("quorum".into()));}a
}
async fn topology(c:&Channel,route:&str,inbox:&str,dead:&str)->Result<()> {
 for e in [EVENTS,DEAD] {c.exchange_declare(e.into(),ExchangeKind::Direct,ExchangeDeclareOptions{durable:true,..Default::default()},FieldTable::default()).await?;}
 let q=QueueDeclareOptions{durable:true,..Default::default()};
 c.queue_declare(dead.into(),q,args(true)).await?;
 c.queue_bind(dead.into(),DEAD.into(),route.into(),QueueBindOptions::default(),FieldTable::default()).await?;
 let mut a=args(true);
 a.insert("x-dead-letter-exchange".into(),AMQPValue::LongString(DEAD.into()));
 a.insert("x-dead-letter-routing-key".into(),AMQPValue::LongString(route.into()));
 a.insert("x-delivery-limit".into(),AMQPValue::LongInt(5));
 c.queue_declare(inbox.into(),q,a).await?;
 c.queue_bind(inbox.into(),EVENTS.into(),route.into(),QueueBindOptions::default(),FieldTable::default()).await?;
 Ok(())
}
async fn work(store:&Store,pubch:&Channel,route:&str,hook:Option<&Webhook>)->Result<()> {
 let mut last_sample:Option<Instant>=None;
 loop {
  let cycle=tokio::time::timeout(Duration::from_secs(45),async{
  let obs=Observation::start(Operation::Escalation);
  let mut busy=store.escalate().await?;obs.finish(TelemetryOutcome::Ok);
  if let Some(j)=store.claim(Queue::Outbox).await?{
   busy=true;
   let obs=Observation::start(Operation::Publish);
   let body=serde_json::to_vec(&j.body.0)?;
   let confirmed=tokio::time::timeout(Duration::from_secs(10),async{
    pubch.basic_publish(EVENTS.into(),route.into(),BasicPublishOptions{mandatory:true,..Default::default()},&body,BasicProperties::default().with_delivery_mode(2).with_message_id(j.event_id.clone().into()).with_content_type("application/json".into())).await?.await
   }).await??;
   let outcome=if matches!(confirmed,Confirmation::Ack(None)){Outcome::Sent}else{Outcome::Retry("broker_rejected")};
   let metric=if matches!(&outcome,Outcome::Sent){TelemetryOutcome::Ok}else{TelemetryOutcome::Retry};
   store.finish(Queue::Outbox,&j,outcome).await?;obs.finish(metric);
  }
  if let Some(h)=hook{if let Some(j)=store.claim(Queue::Webhook).await?{busy=true;let obs=Observation::start(Operation::Webhook);let outcome=h.send(&j).await?;
   let metric=match &outcome{Outcome::Sent=>TelemetryOutcome::Ok,Outcome::Retry(_)=>TelemetryOutcome::Retry,Outcome::Dead(_)=>TelemetryOutcome::Rejected};store.finish(Queue::Webhook,&j,outcome).await?;obs.finish(metric);}}
  Ok::<bool,Box<dyn std::error::Error+Send+Sync>>(busy)
  }).await??;
  arum_ops::heartbeat(true);
  if last_sample.is_none_or(|t|t.elapsed()>=Duration::from_secs(15)){
    if let Ok(Ok((backlog,dead)))=tokio::time::timeout(Duration::from_secs(2),sqlx::query_as::<_,(i64,i64)>("SELECT count(*) FILTER (WHERE status IN ('pending','leased')),count(*) FILTER (WHERE status='dead') FROM arum.integration_outbox WHERE tenant_id=$1 AND company_id=$2").bind(store.scope.tenant).bind(store.scope.company).fetch_one(&store.db)).await{arum_ops::queue_depth(backlog as u64,dead as u64);}
    last_sample=Some(Instant::now());
  }
  if !cycle{tokio::time::sleep(Duration::from_secs(1)).await;}
 }
}
async fn consume(store:&Store,c:&Channel,inbox:&str,enabled:bool)->Result<()> {
 tokio::time::timeout(Duration::from_secs(10),c.basic_qos(1,BasicQosOptions::default())).await??;
 let mut stream=tokio::time::timeout(Duration::from_secs(10),c.basic_consume(inbox.into(),"arum-integration".into(),BasicConsumeOptions::default(),FieldTable::default())).await??;
 while let Some(d)=stream.next().await{
  let d=d?;
  let obs=Observation::start(Operation::Inbox);
  let outcome = match tokio::time::timeout(Duration::from_secs(15),store.receive(&d.data,d.properties.message_id().as_ref().map(|v|v.as_str()),enabled)).await? {
   Ok(true) => {
    if !tokio::time::timeout(Duration::from_secs(10), d.ack(BasicAckOptions::default())).await?? {
     return Err("delivery acknowledgement was not sent".into());
    }
    TelemetryOutcome::Ok
   }
   Ok(false) => {
    if !tokio::time::timeout(Duration::from_secs(10), d.reject(BasicRejectOptions { requeue: false })).await?? {
     return Err("delivery rejection was not sent".into());
    }
    TelemetryOutcome::Rejected
   }
   Err(_) => {
    tokio::time::timeout(Duration::from_secs(10), d.nack(BasicNackOptions { requeue: true, ..Default::default() })).await??;
    return Err("inbox unavailable".into());
   }
  };
  obs.finish(outcome);
 }
 Err("consumer ended".into())
}
async fn run()->Result<()> {
 let store=Store::open(&arum_security::secrets::read("ARUM_WORKER_URL")?).await?;
 let hook=Webhook::configured()?;
 let route=format!("t{}.c{}",store.scope.tenant,store.scope.company);
 let inbox=format!("arum.{route}.inbox.v1");let dead=format!("arum.{route}.dead.v1");
 let url=arum_security::secrets::read("ARUM_AMQP_URL")?;
 let connection=tokio::time::timeout(Duration::from_secs(10),Connection::connect(&url,ConnectionProperties::default())).await??;
 let (p,c)=tokio::time::timeout(Duration::from_secs(15),async{let p=connection.create_channel().await?;let c=connection.create_channel().await?;topology(&p,&route,&inbox,&dead).await?;p.confirm_select(ConfirmSelectOptions::default()).await?;Ok::<_,Box<dyn std::error::Error+Send+Sync>>((p,c))}).await??;
 println!("Integration worker active; HTTPS delivery enabled: {}",hook.is_some());
 tokio::select!{r=work(&store,&p,&route,hook.as_ref())=>r,r=consume(&store,&c,&inbox,hook.is_some())=>r,r=tokio::signal::ctrl_c()=>{r?;Ok(())}}
}
#[tokio::main]
async fn main(){
 let telemetry=match tokio::task::spawn_blocking(||arum_ops::Providers::initialize(arum_ops::Component::Integration)).await{Ok(Ok(p))=>p,_=>{eprintln!("Telemetry initialization failed; continuing without exporter");None}};
 let result=run().await;arum_ops::heartbeat(false);
 if let Some(p)=telemetry{let _=tokio::task::spawn_blocking(move||p.shutdown()).await;}
 if result.is_err(){eprintln!("Integration worker stopped: configuration, connection or processing error. Restart with backoff.");std::process::exit(1)}
}

#[cfg(test)]
mod lab {
 use super::*;
 use arum_persistence::{PgStore,Principal,LabActor,Scope};
 use serde_json::json;
 #[tokio::test]
 #[ignore="requires initialized disposable Phase 1H database; no running worker"]
 async fn transaction_scope_escalation_and_inbox(){
  let app_url=std::env::var("ARUM_APP_URL").unwrap();
  let p=PgStore::connect(&app_url,2).await.unwrap();
  let s=Scope{tenant:1,company:1};let model="operations.request";
  let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
  let seller=||Principal::Lab(LabActor::Seller);let reviewer=||Principal::Lab(LabActor::Supervisor);
  p.dynamic_create(seller(),s,model,id,serde_json::from_value(json!({"title":"Integration lab","units":1,"cost_minor":100})).unwrap()).await.unwrap();
  p.workflow_start(seller(),s,model,id,0).await.unwrap();
  p.workflow_step(reviewer(),s,model,id,0,"review_ok").await.unwrap();
  let st=Store::open(&std::env::var("ARUM_WORKER_URL").unwrap()).await.unwrap();
  let app=sqlx::PgPool::connect(&app_url).await.unwrap();let mut tx=app.begin().await.unwrap();
  sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','2',true)").execute(&mut *tx).await.unwrap();
  sqlx::query("UPDATE arum.workflow_instance SET due_epoch=1 WHERE tenant_id=1 AND company_id=1 AND model_id=$1 AND id=$2").bind(model).bind(id).execute(&mut *tx).await.unwrap();tx.commit().await.unwrap();
  assert!(st.escalate().await.unwrap());
  let v=p.workflow_read(reviewer(),s,model,id).await.unwrap();
  assert_eq!(v["state"],"escalated");assert_eq!(v["revision"],2);assert_eq!(v["record_revision"],2);
  let eid=format!("workflow:1:1:{model}:{id}:2");
  let body:sqlx::types::Json<serde_json::Value>=sqlx::query_scalar("SELECT body FROM arum.integration_outbox WHERE event_id=$1").bind(&eid).fetch_one(&st.db).await.unwrap();
  assert_eq!(body.0["kind"],"workflow.escalated.v1");
  let bytes=serde_json::to_vec(&body.0).unwrap();
  assert!(st.receive(&bytes,Some(&eid),true).await.unwrap());assert!(st.receive(&bytes,Some(&eid),true).await.unwrap());
  let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.webhook_delivery WHERE event_id=$1").bind(&eid).fetch_one(&st.db).await.unwrap();assert_eq!(n,1);
  let mut foreign=body.0.clone();foreign["company_id"]=json!(2);
  assert!(!st.receive(&serde_json::to_vec(&foreign).unwrap(),Some(&eid),true).await.unwrap());
  let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.integration_outbox WHERE tenant_id<>1 OR company_id<>1").fetch_one(&st.db).await.unwrap();assert_eq!(n,0);
  assert!(p.workflow_step(reviewer(),s,model,id,2,"approve_escalated").await.is_err());
  let approver=Principal::Lab(LabActor::WorkflowSupervisor);
  assert!(p.workflow_step(approver,s,model,id,2,"approve_escalated").await.is_ok());
 }
}
