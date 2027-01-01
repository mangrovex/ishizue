use crate::store::{Job,Outcome,Result};
use hmac::{Hmac,Mac};
use sha2::Sha256;
use std::{net::{Ipv4Addr,SocketAddr},time::{Duration,SystemTime,UNIX_EPOCH}};
pub struct Webhook { client:reqwest::Client, url:reqwest::Url, secret:Vec<u8> }
fn public_ip(ip:Ipv4Addr)->bool {
 let [a,b,c,_]=ip.octets();
 !(a==0||a==10||a==127||a>=224||(a==100&&(64..=127).contains(&b))||(a==169&&b==254)||(a==172&&(16..=31).contains(&b))||(a==192&&(b==168||b==0||(b==88&&c==99)))||(a==198&&(b==18||b==19||(b==51&&c==100)))||(a==203&&b==0&&c==113))
}
fn sign(secret:&[u8],ts:&str,id:&str,body:&[u8])->String {
 let mut mac=Hmac::<Sha256>::new_from_slice(secret).expect("HMAC accepts variable length keys");
 mac.update(ts.as_bytes());mac.update(b".");mac.update(id.as_bytes());mac.update(b".");mac.update(body);hex::encode(mac.finalize().into_bytes())
}
impl Webhook {
 pub fn configured()->Result<Option<Self>> {
  let url=match std::env::var("ARUM_WEBHOOK_URL"){Ok(s) if !s.is_empty()=>reqwest::Url::parse(&s)?,_=>return Ok(None)};
  let host=url.host_str().ok_or("host required")?;
  if url.scheme()!="https" || url.port_or_known_default()!=Some(443) || !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some() || host.parse::<std::net::IpAddr>().is_ok() || !host.contains('.') {return Err("webhook endpoint not permitted".into())}
  let ip:Ipv4Addr=std::env::var("ARUM_WEBHOOK_IP")?.parse()?;
  if !public_ip(ip){return Err("webhook IP not public".into())}
  let secret=hex::decode(arum_security::secrets::read("ARUM_WEBHOOK_SECRET_HEX")?)?;
  if secret.len()<32||secret.len()>128{return Err("webhook secret must be 32-128 bytes".into())}
  let client=reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).resolve(host,SocketAddr::from((ip,443))).timeout(Duration::from_secs(10)).build()?;
  Ok(Some(Self{client,url,secret}))
 }
 pub async fn send(&self,j:&Job)->Result<Outcome>{
  let body=serde_json::to_vec(&j.body.0)?;
  let ts=SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs().to_string();
  let signature=sign(&self.secret,&ts,&j.event_id,&body);
  let result=self.client.post(self.url.clone()).header("Content-Type","application/json").header("X-Arumbral-Event-Id",j.event_id.as_str()).header("X-Arumbral-Timestamp",ts).header("X-Arumbral-Signature",format!("v1={signature}")).body(body).send().await;
  Ok(match result {Ok(r) if r.status().is_success()=>Outcome::Sent,Ok(r) if r.status().is_server_error()||matches!(r.status().as_u16(),408|429)=>Outcome::Retry("http_retry"),Ok(_)=>Outcome::Dead("http_permanent"),Err(_)=>Outcome::Retry("http_retry")})
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn rejects_private_and_reserved(){for ip in ["127.0.0.1","10.0.0.1","169.254.169.254","100.64.0.1","192.0.2.1","198.51.100.10","203.0.113.1","224.0.0.1"]{assert!(!public_ip(ip.parse().unwrap()))}assert!(public_ip("8.8.8.8".parse().unwrap()));}
 #[test]fn signature_binds_all_parts(){let k=[17;32];let a=sign(&k,"123","id",b"{}");assert_eq!(a.len(),64);assert_ne!(a,sign(&k,"124","id",b"{}"));assert_ne!(a,sign(&k,"123","id2",b"{}"));assert_ne!(a,sign(&k,"123","id",b"[]"));}
}
