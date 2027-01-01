#![forbid(unsafe_code)]
// Only finite, constant operation names and outcome classes. No dynamic attributes.
use opentelemetry::{global,KeyValue,metrics::{Counter,Gauge,Histogram},trace::{Span,Tracer}};
use opentelemetry_otlp::{WithExportConfig,WithHttpConfig,Protocol};
use opentelemetry_sdk::{Resource,trace::SdkTracerProvider,metrics::{SdkMeterProvider,PeriodicReader}};
use std::{sync::OnceLock,time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
#[derive(Clone,Copy)]
pub enum Component { Api, Integration }
impl Component { fn name(self)->&'static str{match self{Self::Api=>"arum-api",Self::Integration=>"arum-integration"}} }
pub struct Providers{ traces:SdkTracerProvider,metrics:SdkMeterProvider }
impl Providers {
 // Call on a blocking thread before serving; opt-in loopback only lab.
 pub fn initialize(component:Component)->Result<Option<Self>,Box<dyn std::error::Error+Send+Sync>>{
  if std::env::var("ARUM_TELEMETRY").as_deref()!=Ok("1"){return Ok(None)}
  let make_client=||reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(3)).build();
  let resource=Resource::builder_empty().with_attributes([KeyValue::new("service.name",component.name())]).build();
  let port = if std::env::var("ISHIZUE_RELEASE_LAB").as_deref() == Ok("1") { 24318 } else { 4318 };
  let traces=opentelemetry_otlp::SpanExporter::builder().with_http().with_protocol(Protocol::HttpBinary)
   .with_endpoint(format!("http://127.0.0.1:{port}/v1/traces")).with_timeout(Duration::from_secs(3)).with_http_client(make_client()?).build()?;
  let metrics=opentelemetry_otlp::MetricExporter::builder().with_http().with_protocol(Protocol::HttpBinary)
   .with_endpoint(format!("http://127.0.0.1:{port}/v1/metrics")).with_timeout(Duration::from_secs(3)).with_http_client(make_client()?).build()?;
  let traces=SdkTracerProvider::builder().with_resource(resource.clone()).with_batch_exporter(traces).build();
  let metrics=SdkMeterProvider::builder().with_resource(resource).with_reader(PeriodicReader::builder(metrics).with_interval(Duration::from_secs(15)).build()).build();
  global::set_tracer_provider(traces.clone());global::set_meter_provider(metrics.clone());
  Ok(Some(Self{traces,metrics}))
 }
 pub fn shutdown(self){if self.traces.shutdown().is_err(){eprintln!("Telemetry trace shutdown incomplete")}
  if self.metrics.shutdown().is_err(){eprintln!("Telemetry metric shutdown incomplete")}}
}
#[derive(Clone,Copy,Debug)]
pub enum Operation{Http,Escalation,Publish,Webhook,Inbox,OidcRefresh}
impl Operation {fn name(self)->&'static str{match self{Self::Http=>"http",Self::Escalation=>"escalation",Self::Publish=>"publish",Self::Webhook=>"webhook",Self::Inbox=>"inbox",Self::OidcRefresh=>"oidc_refresh"}}}
#[derive(Clone,Copy,Debug)]
pub enum Outcome{Ok,ClientError,Error,Retry,Rejected}
impl Outcome{fn name(self)->&'static str{match self{Self::Ok=>"ok",Self::ClientError=>"client_error",Self::Error=>"error",Self::Retry=>"retry",Self::Rejected=>"rejected"}}}
struct Instruments{count:Counter<u64>,duration:Histogram<f64>,ready:Gauge<u64>,progress:Gauge<u64>,dead:Gauge<u64>,backlog:Gauge<u64>}
fn instruments()->&'static Instruments{
 static M:OnceLock<Instruments>=OnceLock::new();
 M.get_or_init(||{let m=global::meter("arum-ops"); Instruments{
 count:m.u64_counter("arum_operations").build(),
 duration:m.f64_histogram("arum_operation_duration_seconds").with_boundaries(vec![0.005,0.01,0.025,0.05,0.1,0.25,0.5,1.,2.5,5.,10.,30.]).build(),
 ready:m.u64_gauge("arum_ready").build(),progress:m.u64_gauge("arum_progress_unixtime").build(),
 dead:m.u64_gauge("arum_outbox_dead").build(),backlog:m.u64_gauge("arum_outbox_backlog").build()}})
}
pub struct Observation{op:Operation,start:Instant,span:opentelemetry::global::BoxedSpan,done:bool}
impl Observation {
 pub fn start(op:Operation)->Self{Self{op,start:Instant::now(),span:global::tracer("arum-ops").start(op.name()),done:false}}
 pub fn finish(mut self,outcome:Outcome){self.record(outcome)}
 fn record(&mut self,outcome:Outcome){
  if self.done{return}
  self.done=true;
  let labels=[KeyValue::new("operation",self.op.name()),KeyValue::new("outcome",outcome.name())];
  instruments().count.add(1,&labels);instruments().duration.record(self.start.elapsed().as_secs_f64(),&labels);
  self.span.set_attribute(KeyValue::new("outcome",outcome.name()));
  if matches!(outcome,Outcome::Error){self.span.set_status(opentelemetry::trace::Status::error("operation failed"))}
  self.span.end()
 }
}
impl Drop for Observation{fn drop(&mut self){if !self.done{self.record(Outcome::Error)}}}
pub fn heartbeat(ready:bool){
 let m=instruments();m.ready.record(if ready {1} else {0},&[]);
 let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
 m.progress.record(now,&[]);
}
pub fn queue_depth(backlog:u64,dead:u64){let m=instruments();m.backlog.record(backlog,&[]);m.dead.record(dead,&[]);}
pub fn http_outcome(status:u16)->Outcome{match status{500..=599=>Outcome::Error,400..=499=>Outcome::ClientError,_=>Outcome::Ok}}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn http_classes(){assert!(matches!(http_outcome(503),Outcome::Error));assert!(matches!(http_outcome(403),Outcome::ClientError));assert!(matches!(http_outcome(200),Outcome::Ok));}
 #[test] fn disabled_observation(){Observation::start(Operation::Http).finish(Outcome::Ok);heartbeat(true);queue_depth(0,0);}
}
