#![forbid(unsafe_code)]
mod crm;
mod oidc;
use arum_persistence::{PgStore,Scope,Principal,Error};
use arum_metadata::registry::{Snapshot,digest,FORMAT};
use axum::{Router,Json,Extension,extract::{State,Path,Query,Request,DefaultBodyLimit},
    http::{StatusCode,HeaderMap,header}, middleware::{self,Next},response::{IntoResponse,Response},
    routing::{get,post}};
use serde::Deserialize;
use serde_json::{json,Value};
use std::{sync::Arc,time::Duration};
use tokio::sync::RwLock;

struct App { store:PgStore, verifier:RwLock<oidc::Verifier> }
type Shared=Arc<App>;
#[derive(Debug)]
struct ApiError(StatusCode,&'static str);
impl IntoResponse for ApiError{
    fn into_response(self)->Response{
        let mut r=(self.0,Json(json!({"type":"about:blank","title":self.1,"status":self.0.as_u16()}))).into_response();
        r.headers_mut().insert(header::CONTENT_TYPE,header::HeaderValue::from_static("application/problem+json"));
        if self.0==StatusCode::UNAUTHORIZED {r.headers_mut().insert(header::WWW_AUTHENTICATE,header::HeaderValue::from_static("Bearer"));}
        r
    }
}
impl From<Error> for ApiError {
    fn from(e:Error)->Self{match e {
        Error::Denied=>Self(StatusCode::FORBIDDEN,"Forbidden"),
        Error::NotFound=>Self(StatusCode::NOT_FOUND,"Not found"),
        Error::Conflict|Error::InvalidState=>Self(StatusCode::CONFLICT,"Conflict"),
        Error::InvalidInput|Error::Overflow=>Self(StatusCode::UNPROCESSABLE_ENTITY,"Invalid input"),
        _=>Self(StatusCode::SERVICE_UNAVAILABLE,"Service unavailable"),
    }}
}
type ResultJson=Result<Json<Value>,ApiError>;
fn scope(t:i64,c:i64)->Result<Scope,ApiError>{
    if t<=0||c<=0{return Err(Error::InvalidInput.into())} Ok(Scope{tenant:t,company:c})
}
async fn authenticate(State(a):State<Shared>,mut req:Request,next:Next)->Response{
    let unauthorized=||ApiError(StatusCode::UNAUTHORIZED,"Unauthorized").into_response();
    let identity={
        let mut headers=req.headers().get_all(header::AUTHORIZATION).iter();
        let Some(raw)=headers.next().and_then(|h|h.to_str().ok()) else{return unauthorized()};
        if headers.next().is_some(){return unauthorized()}
        let Some((scheme,token))=raw.split_once(' ') else{return unauthorized()};
        if !scheme.eq_ignore_ascii_case("Bearer") || token.is_empty() || token.bytes().any(|b|b.is_ascii_whitespace()){return unauthorized()}
        match a.verifier.read().await.verify(token){Ok(v)=>v,Err(_)=>return unauthorized()}
    };
    req.extensions_mut().insert(Principal::Oidc{issuer:identity.issuer,subject:identity.subject});
    next.run(req).await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Create { id:i64, qty:i64, price_minor:i64 }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Revision { expected_revision:i64 }
fn quote(q:arum_persistence::Quote)->Value {json!({"id":q.id,"total_minor":q.total_minor,"currency":"USD","revision":q.revision,"status":q.status})}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PageQuery { after:Option<i64>, limit:Option<i64> }
async fn list_quotations(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c)):Path<(i64,i64)>,Query(q):Query<PageQuery>)->ResultJson{
    let (rows,next,role)=a.store.list_quotations(p,scope(t,c)?,q.after.unwrap_or(0),q.limit.unwrap_or(25)).await?;
    Ok(Json(json!({"items":rows.into_iter().map(quote).collect::<Vec<_>>(),"next_after":next,"role":role})))
}
async fn create(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c)):Path<(i64,i64)>,Json(body):Json<Create>)->Result<(StatusCode,Json<Value>),ApiError>{
    let q=a.store.create(p,scope(t,c)?,body.id,body.qty,body.price_minor).await?;
    Ok((StatusCode::CREATED,Json(quote(q))))
}
async fn read(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,id)):Path<(i64,i64,i64)>)->ResultJson{
    if id<=0{return Err(Error::InvalidInput.into())}
    Ok(Json(quote(a.store.read(p,scope(t,c)?,id).await?)))
}
async fn submit(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,id)):Path<(i64,i64,i64)>,Json(b):Json<Revision>)->ResultJson{
    if id<=0||b.expected_revision<0{return Err(Error::InvalidInput.into())}
    Ok(Json(quote(a.store.submit(p,scope(t,c)?,id,b.expected_revision).await?)))
}
async fn approve(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,id)):Path<(i64,i64,i64)>,headers:HeaderMap,Json(b):Json<Revision>)->ResultJson{
    let mut all=headers.get_all("idempotency-key").iter();
    let key=all.next().and_then(|h|h.to_str().ok()).ok_or(Error::InvalidInput)?;
    if all.next().is_some() || key.is_empty() || key.len()>128 || !key.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.".contains(&b)){return Err(Error::InvalidInput.into())}
    let o=a.store.approve(p,scope(t,c)?,id,b.expected_revision,key).await?;
    Ok(Json(json!({"id":o.id,"quotation_id":o.quotation_id,"total_minor":o.total_minor,"currency":"USD"})))
}
const PUBLIC_MODELS:[&str;3]=["sales.quotation","sales.order","crm.opportunity"];
async fn snapshot(a:&App,p:Principal,s:Scope)->Result<(i64,i64,Snapshot),ApiError>{
    let (g,r,hash,value)=a.store.active_metadata(p,s).await?;
    let fail=||ApiError(StatusCode::SERVICE_UNAVAILABLE,"Registry unavailable");
    let snap:Snapshot=serde_json::from_value(value).map_err(|_|fail())?;
    if snap.schema_version!=FORMAT || digest(&snap).map_err(|_|fail())?!=hash{return Err(fail())}
    Ok((g,r,snap))
}
async fn models(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c)):Path<(i64,i64)>)->ResultJson{
    let (g,r,s)=snapshot(&a,p,scope(t,c)?).await?;
    let ids:Vec<&str>=PUBLIC_MODELS.into_iter().filter(|id|s.models.contains_key(*id)).collect();
    Ok(Json(json!({"generation":g,"revision":r,"models":ids})))
}
async fn model(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,id)):Path<(i64,i64,String)>)->ResultJson{
    let (g,r,s)=snapshot(&a,p,scope(t,c)?).await?;
    if !PUBLIC_MODELS.contains(&id.as_str()){return Err(Error::NotFound.into())}
    let m=s.models.get(&id).ok_or(Error::NotFound)?;
    let fields:Vec<_>=m.fields.values().map(|f|json!({"id":f.field.id,"kind":f.field.kind,
        "required":f.field.required,"target":f.field.target.as_ref().filter(|t|PUBLIC_MODELS.contains(&t.as_str())),
        "storage":"descriptor_only"})).collect();
    Ok(Json(json!({"generation":g,"revision":r,"id":id,"fields":fields})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DynamicCreate { id:i64, data:std::collections::BTreeMap<String,Value> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DynamicEdit { expected_revision:i64, data:std::collections::BTreeMap<String,Value> }
async fn app_catalog(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c)):Path<(i64,i64)>)->ResultJson{
    Ok(Json(a.store.application_catalog(p,scope(t,c)?).await?))
}
async fn app_list(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m)):Path<(i64,i64,String)>,Query(q):Query<PageQuery>)->ResultJson{
    Ok(Json(a.store.dynamic_list(p,scope(t,c)?,&m,q.after.unwrap_or(0),q.limit.unwrap_or(25)).await?))
}
async fn app_create(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m)):Path<(i64,i64,String)>,Json(b):Json<DynamicCreate>)->Result<(StatusCode,Json<Value>),ApiError>{
    Ok((StatusCode::CREATED,Json(a.store.dynamic_create(p,scope(t,c)?,&m,b.id,b.data).await?)))
}
async fn app_read(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m,id)):Path<(i64,i64,String,i64)>)->ResultJson{
    Ok(Json(a.store.dynamic_read(p,scope(t,c)?,&m,id).await?))
}
async fn app_edit(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m,id)):Path<(i64,i64,String,i64)>,Json(b):Json<DynamicEdit>)->ResultJson{
    Ok(Json(a.store.dynamic_edit(p,scope(t,c)?,&m,id,b.expected_revision,b.data).await?))
}
async fn app_action(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m,id,key)):Path<(i64,i64,String,i64,String)>,Json(b):Json<Revision>)->ResultJson{
    Ok(Json(a.store.dynamic_action(p,scope(t,c)?,&m,id,b.expected_revision,&key).await?))
}
async fn flow_catalog(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c)):Path<(i64,i64)>)->ResultJson{
    Ok(Json(a.store.workflow_catalog(p,scope(t,c)?).await?))
}
#[derive(Deserialize)]
struct InboxQuery {
    after: Option<i64>,
    limit: Option<i64>,
    overdue_only: Option<bool>,
}
async fn flow_inbox(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m)):Path<(i64,i64,String)>,Query(q):Query<InboxQuery>)->ResultJson{
    Ok(Json(a.store.workflow_inbox(p,scope(t,c)?,&m,q.after.unwrap_or(0),q.limit.unwrap_or(25),q.overdue_only.unwrap_or(false)).await?))
}
async fn flow_read(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m,id)):Path<(i64,i64,String,i64)>)->ResultJson{
    Ok(Json(a.store.workflow_read(p,scope(t,c)?,&m,id).await?))
}
async fn flow_start(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m,id)):Path<(i64,i64,String,i64)>,Json(b):Json<Revision>)->Result<(StatusCode,Json<Value>),ApiError>{
    Ok((StatusCode::CREATED,Json(a.store.workflow_start(p,scope(t,c)?,&m,id,b.expected_revision).await?)))
}
async fn flow_step(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,m,id,key)):Path<(i64,i64,String,i64,String)>,Json(b):Json<Revision>)->ResultJson{
    Ok(Json(a.store.workflow_step(p,scope(t,c)?,&m,id,b.expected_revision,&key).await?))
}
mod foundation;
async fn readiness(a:&App)->bool{
    matches!(tokio::time::timeout(Duration::from_secs(2),async{a.verifier.read().await.fresh() && a.store.ping().await}).await,Ok(true))
}
async fn ready(State(a):State<Shared>)->impl IntoResponse{
    let ok=readiness(&a).await;
    (if ok{StatusCode::OK}else{StatusCode::SERVICE_UNAVAILABLE},Json(json!({"status":if ok{"ready"}else{"unavailable"}})))
}
async fn observe(req:Request,next:Next)->Response{
    let obs=arum_ops::Observation::start(arum_ops::Operation::Http);
    let r=next.run(req).await;obs.finish(arum_ops::http_outcome(r.status().as_u16()));r
}
async fn live()->Json<Value>{Json(json!({"status":"alive"}))}
async fn openapi()->impl IntoResponse{([(header::CONTENT_TYPE,"application/yaml")],include_str!("../../../contracts/api/openapi.yaml"))}
async fn no_store(req:Request,next:Next)->Response{
    let mut r=next.run(req).await;
    r.headers_mut().insert(header::CACHE_CONTROL,header::HeaderValue::from_static("no-store"));
    r.headers_mut().insert(header::HeaderName::from_static("x-content-type-options"),header::HeaderValue::from_static("nosniff"));
    r.headers_mut().insert(header::HeaderName::from_static("x-frame-options"),header::HeaderValue::from_static("DENY"));
    r.headers_mut().insert(header::HeaderName::from_static("referrer-policy"),header::HeaderValue::from_static("no-referrer"));
    r
}
fn router(a:Shared)->Router{
    let prefix="/api/v1/tenants/{tenant_id}/companies/{company_id}";
    let protected=Router::new()
        .route(&format!("{prefix}/quotations"),get(list_quotations).post(create))
        .route(&format!("{prefix}/quotations/{{id}}"),get(read))
        .route(&format!("{prefix}/quotations/{{id}}/submit"),post(submit))
        .route(&format!("{prefix}/quotations/{{id}}/approve"),post(approve))
        .route(&format!("{prefix}/metadata/models"),get(models))
        .route(&format!("{prefix}/metadata/models/{{model_id}}"),get(model))
        .route(&format!("{prefix}/applications"),get(app_catalog))
        .route(&format!("{prefix}/applications/{{model_id}}/records"),get(app_list).post(app_create))
        .route(&format!("{prefix}/applications/{{model_id}}/records/{{id}}"),get(app_read).patch(app_edit))
        .route(&format!("{prefix}/applications/{{model_id}}/records/{{id}}/actions/{{action_id}}"),post(app_action))
        .route(&format!("{prefix}/workflows"),get(flow_catalog))
        .route(&format!("{prefix}/workflows/{{model_id}}/tasks"),get(flow_inbox))
        .route(&format!("{prefix}/workflows/{{model_id}}/instances/{{id}}"),get(flow_read).post(flow_start))
        .route(&format!("{prefix}/workflows/{{model_id}}/instances/{{id}}/transitions/{{transition_id}}"),post(flow_step))
        .route(&format!("{prefix}/foundation/countries"),get(foundation::countries))
        .route(&format!("{prefix}/foundation/masters/{{kind}}"),get(foundation::list).post(foundation::create))
        .route(&format!("{prefix}/foundation/masters/{{kind}}/{{id}}"),get(foundation::read).patch(foundation::edit))
        .route(&format!("{prefix}/crm/opportunities"),get(crm::list).post(crm::create))
        .route(&format!("{prefix}/crm/opportunities/{{id}}/quotation"),post(crm::convert))
        .route_layer(middleware::from_fn_with_state(a.clone(),authenticate));
    Router::new().merge(protected).route("/health/live",get(live)).route("/health/ready",get(ready)).route("/openapi.yaml",get(openapi))
        .layer(DefaultBodyLimit::max(16*1024)).layer(middleware::from_fn(no_store)).layer(middleware::from_fn(observe)).with_state(a)
}
#[tokio::main]
async fn main(){
    let telemetry=tokio::task::spawn_blocking(||arum_ops::Providers::initialize(arum_ops::Component::Api)).await;
    let telemetry=match telemetry{Ok(Ok(p))=>p,_=>{eprintln!("Telemetry initialization failed; continuing without exporter");None}};
    let env=|n:&str|std::env::var(n).unwrap_or_else(|_|panic!("Required variable: {n}"));
    let config=oidc::Config{issuer:env("ARUM_OIDC_ISSUER"),audience:env("ARUM_OIDC_AUDIENCE")};
    let verifier=oidc::Verifier::load(config.clone()).await.expect("OIDC startup validation failed");
    let store=PgStore::connect(&arum_security::secrets::read("ARUM_APP_URL").expect("DB secret configuration invalid"),8).await.expect("DB startup validation failed");
    let a=Arc::new(App{store,verifier:RwLock::new(verifier)});
    let progress=a.clone();
    tokio::spawn(async move{loop {arum_ops::heartbeat(readiness(&progress).await);tokio::time::sleep(Duration::from_secs(10)).await;}});
    let refresh=a.clone();
    tokio::spawn(async move{
        loop{
            tokio::time::sleep(Duration::from_secs(300)).await;
            let obs=arum_ops::Observation::start(arum_ops::Operation::OidcRefresh);
            if let Ok(v)=oidc::Verifier::load(config.clone()).await{*refresh.verifier.write().await=v;obs.finish(arum_ops::Outcome::Ok);}
            else{obs.finish(arum_ops::Outcome::Error);eprintln!("OIDC key refresh failed; cached keys expire");}
        }
    });
    let listener=tokio::net::TcpListener::bind("127.0.0.1:8080").await.expect("Loopback bind failed");
    axum::serve(listener,router(a)).with_graceful_shutdown(async{let _=tokio::signal::ctrl_c().await;}).await.expect("Server failed");
    if let Some(p)=telemetry{let _=tokio::task::spawn_blocking(move||p.shutdown()).await;}
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use tower::ServiceExt;
    async fn call(r:&Router,method:&str,path:&str,subject:Option<&str>,body:&str,key:Option<&str>)->StatusCode{
        let mut req=Request::builder().method(method).uri(path).header("content-type","application/json");
        if let Some(s)=subject{req=req.header("authorization",format!("Bearer {}",oidc::fixtures::token(oidc::fixtures::claims(s),"at+jwt","test-only")));}
        if let Some(k)=key{req=req.header("idempotency-key",k);}
        r.clone().oneshot(req.body(Body::from(body.to_owned())).unwrap()).await.unwrap().status()
    }
    #[tokio::test]
    #[ignore="requires fresh isolated PostgreSQL lab, seeded OIDC mappings and published metadata"]
    async fn gateway_identity_scope_commands_and_metadata(){
        let a=Arc::new(App{store:PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(),2).await.unwrap(),
            verifier:RwLock::new(oidc::fixtures::verifier())});
        let r=router(a);
        let base="/api/v1/tenants/1/companies/1";
        let path=format!("{base}/quotations");
        let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
        let b=format!(r#"{{"id":{id},"qty":2,"price_minor":150}}"#);
        let item=format!("{path}/{id}");
        assert_eq!(call(&r,"POST",&path,None,&b,None).await,StatusCode::UNAUTHORIZED);
        assert_eq!(call(&r,"POST",&path,Some("unknown"),&b,None).await,StatusCode::FORBIDDEN);
        assert_eq!(call(&r,"POST",&path,Some("viewer"),&b,None).await,StatusCode::FORBIDDEN);
        assert_eq!(call(&r,"POST",&path,Some("seller"),&b,None).await,StatusCode::CREATED);
        assert_eq!(call(&r,"GET",&item,Some("viewer"),"",None).await,StatusCode::OK);
        assert_eq!(call(&r,"GET",&format!("{path}?limit=1"),Some("viewer"),"",None).await,StatusCode::OK);
        assert_eq!(call(&r,"GET","/api/v1/tenants/2/companies/1/quotations",Some("seller"),"",None).await,StatusCode::FORBIDDEN);
        for p in [format!("/api/v1/tenants/1/companies/2/quotations/{id}"),format!("/api/v1/tenants/2/companies/1/quotations/{id}")] {
            assert_eq!(call(&r,"GET",&p,Some("seller"),"",None).await,StatusCode::FORBIDDEN);
        }
        assert_eq!(call(&r,"GET",&item,Some("inactive"),"",None).await,StatusCode::FORBIDDEN);
        assert_eq!(call(&r,"POST",&format!("{item}/submit"),Some("seller"),r#"{"expected_revision":0}"#,None).await,StatusCode::OK);
        let approve=format!("{item}/approve");
        assert_eq!(call(&r,"POST",&approve,Some("seller"),r#"{"expected_revision":1}"#,Some("key")).await,StatusCode::FORBIDDEN);
        let key=format!("gateway-{id}");
        for _ in 0..2 {assert_eq!(call(&r,"POST",&approve,Some("supervisor"),r#"{"expected_revision":1}"#,Some(&key)).await,StatusCode::OK);}
        assert_eq!(call(&r,"GET",&format!("{base}/metadata/models/sales.quotation"),Some("viewer"),"",None).await,StatusCode::OK);
        assert_eq!(call(&r,"GET","/api/v1/tenants/2/companies/1/metadata/models",Some("seller"),"",None).await,StatusCode::FORBIDDEN);
        assert_eq!(call(&r,"GET","/api/v1/tenants/2/companies/1/metadata/models",Some("other-tenant"),"",None).await,StatusCode::NOT_FOUND);
    }
    #[tokio::test]
    #[ignore="requires isolated PostgreSQL lab and synthetic OIDC mappings"]
    async fn foundation_gateway_authorization(){
        let a=Arc::new(App{store:PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(),1).await.unwrap(),
            verifier:RwLock::new(oidc::fixtures::verifier())});
        let r=router(a);
        let path="/api/v1/tenants/1/companies/1/foundation/masters/party";
        let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
        let fields=json!({"code":format!("HTTP-{id}"),"name":"Synthetic Party","active":true,"country":"EC","customer":true,"supplier":true});
        let b=json!({"id":id,"fields":fields.clone()}).to_string();
        let item=format!("{path}/{id}");
        assert_eq!(call(&r,"POST",path,None,&b,None).await,StatusCode::UNAUTHORIZED);
        assert_eq!(call(&r,"POST",path,Some("seller"),&b,None).await,StatusCode::FORBIDDEN);
        assert_eq!(call(&r,"POST",path,Some("supervisor"),&b,None).await,StatusCode::CREATED);
        assert_eq!(call(&r,"GET",&item,Some("viewer"),"",None).await,StatusCode::OK);
        let cross=format!("/api/v1/tenants/2/companies/1/foundation/masters/party/{id}");
        assert_eq!(call(&r,"GET",&cross,Some("supervisor"),"",None).await,StatusCode::FORBIDDEN);
        let edit=json!({"expected_revision":0,"fields":fields}).to_string();
        assert_eq!(call(&r,"PATCH",&item,Some("supervisor"),&edit,None).await,StatusCode::OK);
        assert_eq!(call(&r,"PATCH",&item,Some("supervisor"),&edit,None).await,StatusCode::CONFLICT);
        assert_eq!(call(&r,"GET","/api/v1/tenants/1/companies/1/foundation/countries",Some("viewer"),"",None).await,StatusCode::OK);
    }

    #[tokio::test]
    #[ignore = "requires a fresh CRM lab with the community metadata published for tenant 1"]
    async fn community_crm_metadata() {
        let app = Arc::new(App {
            store: PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(), 2).await.unwrap(),
            verifier: RwLock::new(oidc::fixtures::verifier()),
        });
        let router = router(app);
        let model = "/api/v1/tenants/1/companies/1/metadata/models/crm.opportunity";
        assert_eq!(
            call(&router, "GET", model, Some("seller"), "", None).await,
            StatusCode::OK
        );
        assert_eq!(
            call(&router, "GET", &model.replace("tenants/1", "tenants/2"), Some("seller"), "", None).await,
            StatusCode::FORBIDDEN
        );
    }

    #[tokio::test]
    #[ignore = "requires a fresh CRM PostgreSQL lab with synthetic OIDC mappings"]
    async fn crm_gateway() {
        let app = Arc::new(App {
            store: PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(), 2).await.unwrap(),
            verifier: RwLock::new(oidc::fixtures::verifier()),
        });
        let router = router(app);
        let path = "/api/v1/tenants/1/companies/1/crm/opportunities";
        let body = json!({"id":2,"title":"Synthetic HTTP opportunity","customer_id":11,"product_id":13,"quantity":1,"unit_price_minor":725}).to_string();
        assert_eq!(call(&router, "POST", path, None, &body, None).await, StatusCode::UNAUTHORIZED);
        assert_eq!(call(&router, "POST", path, Some("viewer"), &body, None).await, StatusCode::FORBIDDEN);
        let mut injected: Value = serde_json::from_str(&body).unwrap();
        injected["tenant_id"] = json!(2);
        assert_eq!(call(&router, "POST", path, Some("seller"), &injected.to_string(), None).await, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(call(&router, "POST", path, Some("seller"), &body, None).await, StatusCode::CREATED);
        let conversion = format!("{path}/2/quotation");
        let command = r#"{"quotation_id":202,"expected_revision":0}"#;
        assert_eq!(call(&router, "POST", &conversion.replace("companies/1", "companies/2"), Some("seller"), command, None).await, StatusCode::FORBIDDEN);
        assert_eq!(call(&router, "POST", &conversion.replace("tenants/1", "tenants/2"), Some("seller"), command, None).await, StatusCode::FORBIDDEN);
        assert_eq!(call(&router, "POST", &conversion, Some("supervisor"), command, None).await, StatusCode::FORBIDDEN);
        for _ in 0..2 {
            assert_eq!(call(&router, "POST", &conversion, Some("seller"), command, None).await, StatusCode::OK);
        }
        assert_eq!(call(&router, "GET", "/api/v1/tenants/1/companies/1/quotations/202", Some("viewer"), "", None).await, StatusCode::OK);
    }

}
