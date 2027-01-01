// Explicit local smoke: no domain data, requires collector on loopback.
fn main(){
 let p=arum_ops::Providers::initialize(arum_ops::Component::Api).expect("telemetry init").expect("set ARUM_TELEMETRY=1");
 for _ in 0..3 {let o=arum_ops::Observation::start(arum_ops::Operation::Http);o.finish(arum_ops::Outcome::Ok);arum_ops::heartbeat(true);std::thread::sleep(std::time::Duration::from_secs(1));}
 p.shutdown();
}
