//! Resource server: strict JWT access-token profile; no user-controlled discovery.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::{collections::HashMap, time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
use reqwest::{Client,Url};
const MAX_DOC:usize=256*1024;

#[derive(Clone)]
pub struct Config { pub issuer:String, pub audience:String }
#[derive(Deserialize)]
struct Discovery { issuer:String, jwks_uri:String }
#[derive(Deserialize)]
struct Jwks { keys:Vec<Jwk> }
#[derive(Deserialize)]
struct Jwk { kty:String, kid:Option<String>, alg:Option<String>, #[serde(rename="use")] usage:Option<String>,
    key_ops:Option<Vec<String>>, n:Option<String>, e:Option<String> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header { alg:String, typ:String, kid:String }
#[derive(Deserialize)]
struct Claims { iss:String, sub:String, exp:u64, iat:u64, client_id:String, jti:String }
#[derive(Clone)]
pub struct Identity { pub issuer:String, pub subject:String }
pub struct Verifier { config:Config, keys:HashMap<String,DecodingKey>, loaded:Instant }
#[derive(Debug)]
pub struct Invalid;

fn https(s:&str)->Result<Url,Invalid>{
    let u=Url::parse(s).map_err(|_|Invalid)?;
    if u.scheme()!="https" || u.host_str().is_none() || !u.username().is_empty()
        || u.password().is_some() || u.query().is_some() || u.fragment().is_some(){return Err(Invalid)}
    Ok(u)
}
async fn document<T:serde::de::DeserializeOwned>(client:&Client,url:Url)->Result<T,Invalid>{
    let mut r=client.get(url).send().await.map_err(|_|Invalid)?.error_for_status().map_err(|_|Invalid)?;
    let mut b=Vec::new();
    while let Some(chunk)=r.chunk().await.map_err(|_|Invalid)? {
        if b.len().saturating_add(chunk.len())>MAX_DOC{return Err(Invalid)}
        b.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&b).map_err(|_|Invalid)
}
impl Verifier {
    pub async fn load(config:Config)->Result<Self,Invalid>{
        let issuer=https(&config.issuer)?;
        if config.issuer.len()>512 || config.audience.is_empty() || config.audience.len()>512{return Err(Invalid)}
        let discovery=https(&format!("{}/.well-known/openid-configuration",config.issuer.trim_end_matches('/')))?;
        let client=Client::builder().timeout(Duration::from_secs(5)).connect_timeout(Duration::from_secs(3))
            .redirect(reqwest::redirect::Policy::none()).no_proxy().build().map_err(|_|Invalid)?;
        let meta:Discovery=document(&client,discovery).await?;
        if meta.issuer!=config.issuer{return Err(Invalid)}
        let jwks=https(&meta.jwks_uri)?;
        if issuer.origin()!=jwks.origin(){return Err(Invalid)}
        let doc:Jwks=document(&client,jwks).await?;
        Self::from_keys(config,doc)
    }
    fn from_keys(config:Config,doc:Jwks)->Result<Self,Invalid>{
        if doc.keys.len()>64{return Err(Invalid)}
        let mut keys=HashMap::new();
        for j in doc.keys {
            if j.kty!="RSA" || j.alg.as_deref().is_some_and(|v|v!="RS256") ||
                j.usage.as_deref().is_some_and(|v|v!="sig") ||
                j.key_ops.as_ref().is_some_and(|v| !v.iter().any(|op| op=="verify")) {continue}
            let (Some(kid),Some(n),Some(e))=(j.kid,j.n,j.e) else {continue};
            let modulus=URL_SAFE_NO_PAD.decode(&n).map_err(|_|Invalid)?;
            if kid.is_empty()||kid.len()>128|| !(256..=512).contains(&modulus.len()) ||
                modulus.first().is_none_or(|b| *b < 128) {return Err(Invalid)}
            let k=DecodingKey::from_rsa_components(&n,&e).map_err(|_|Invalid)?;
            if keys.insert(kid,k).is_some(){return Err(Invalid)}
        }
        if keys.is_empty(){return Err(Invalid)}
        Ok(Self{config,keys,loaded:Instant::now()})
    }
    pub fn fresh(&self)->bool {self.loaded.elapsed()<=Duration::from_secs(600)}
    pub fn verify(&self,token:&str)->Result<Identity,Invalid>{
        if token.len()>8192 || self.loaded.elapsed()>Duration::from_secs(600){return Err(Invalid)}
        let header=token.split('.').next().ok_or(Invalid)?;
        let h:Header=serde_json::from_slice(&URL_SAFE_NO_PAD.decode(header).map_err(|_|Invalid)?).map_err(|_|Invalid)?;
        if h.alg!="RS256" || !matches!(h.typ.as_str(),"at+jwt"|"application/at+jwt"){return Err(Invalid)}
        let key=self.keys.get(&h.kid).ok_or(Invalid)?;
        let mut v=Validation::new(Algorithm::RS256);
        v.set_issuer(&[&self.config.issuer]);v.set_audience(&[&self.config.audience]);
        v.set_required_spec_claims(&["exp","iss","aud","sub"]);
        v.validate_nbf=true;v.leeway=0;
        let c=decode::<Claims>(token,key,&v).map_err(|_|Invalid)?.claims;
        let now=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_|Invalid)?.as_secs();
        if c.iss!=self.config.issuer || c.sub.is_empty() || c.sub.len()>255 ||
            c.sub.contains('\0') || c.client_id.is_empty() || c.jti.is_empty() ||
            c.iat>now || c.exp<=now || c.exp<=c.iat || c.exp-c.iat>3600 {return Err(Invalid)}
        Ok(Identity{issuer:c.iss,subject:c.sub})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_boundaries(){
        for s in ["http://example.org","https://u@example.org","https://example.org/?a=b","https://example.org/#x"] {
            assert!(https(s).is_err());
        }
        assert!(https("https://id.example.org/realm").is_ok());
    }
    #[test]
    fn refuses_no_keys(){
        let c=Config{issuer:"https://id.example.org".into(),audience:"arum".into()};
        assert!(Verifier::from_keys(c,Jwks{keys:vec![]}).is_err());
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;
    use jsonwebtoken::{encode,EncodingKey,Header};
    use serde_json::{json,Value};
    pub fn verifier()->Verifier{
        Verifier::from_keys(Config{issuer:"https://issuer.invalid".into(),audience:"arum-api".into()},
            serde_json::from_str(include_str!("../tests/fixtures/jwks.json")).unwrap()).unwrap()
    }
    pub fn claims(sub:&str)->Value{
        let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        json!({"iss":"https://issuer.invalid","sub":sub,"aud":"arum-api","iat":now,"exp":now+300,
            "client_id":"fixture","jti":"fixture-1"})
    }
    pub fn token(c:Value,typ:&str,kid:&str)->String{
        let mut h=Header::new(Algorithm::RS256);
        h.typ=Some(typ.into());h.kid=Some(kid.into());
        encode(&h,&c,&EncodingKey::from_rsa_pem(include_bytes!("../tests/fixtures/TEST_ONLY_private.pem")).unwrap()).unwrap()
    }
    #[test]
    fn access_token_and_negative_cases(){
        let v=verifier();let c=claims("seller");
        let t=token(c.clone(),"at+jwt","test-only");
        assert_eq!(v.verify(&t).unwrap().subject,"seller");
        assert!(v.verify(&token(c.clone(),"JWT","test-only")).is_err());
        assert!(v.verify(&token(c.clone(),"at+jwt","unknown")).is_err());
        for (key,value) in [("iss",json!("https://other.invalid")),("aud",json!("other")),
            ("exp",json!(1)),("nbf",json!(9999999999u64)),("sub",json!(""))]{
            let mut bad=c.clone();bad[key]=value;
            assert!(v.verify(&token(bad,"at+jwt","test-only")).is_err());
        }
        let mut missing=c.clone();missing.as_object_mut().unwrap().remove("jti");
        assert!(v.verify(&token(missing,"at+jwt","test-only")).is_err());
        let mut bad=t.split('.').map(str::to_owned).collect::<Vec<_>>();
        let replacement=if &bad[2][..1]=="A"{"B"}else{"A"};
        bad[2].replace_range(..1,replacement);
        assert!(v.verify(&bad.join(".")).is_err());
    }
}
