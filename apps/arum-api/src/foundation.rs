use super::{scope,ApiError,PageQuery,ResultJson,Shared};
use arum_persistence::{Error,Principal,foundation::{Create,Edit,Kind}};
use axum::{Extension,Json,extract::{Path,Query,State},http::StatusCode};
use serde_json::{json,Value};
fn kind(k:&str)->Result<Kind,ApiError>{Kind::parse(k).ok_or_else(||Error::NotFound.into())}
pub(super) async fn countries(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c)):Path<(i64,i64)>)->ResultJson{
    Ok(Json(json!({"items":a.store.foundation_countries(p,scope(t,c)?).await?})))
}
pub(super) async fn list(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,k)):Path<(i64,i64,String)>,Query(q):Query<PageQuery>)->ResultJson{
    Ok(Json(json!(a.store.foundation_list(p,scope(t,c)?,kind(&k)?,q.after.unwrap_or(0),q.limit.unwrap_or(25)).await?)))
}
pub(super) async fn read(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,k,id)):Path<(i64,i64,String,i64)>)->ResultJson{
    Ok(Json(json!(a.store.foundation_read(p,scope(t,c)?,kind(&k)?,id).await?)))
}
pub(super) async fn create(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,k)):Path<(i64,i64,String)>,Json(b):Json<Create>)->Result<(StatusCode,Json<Value>),ApiError>{
    Ok((StatusCode::CREATED,Json(json!(a.store.foundation_create(p,scope(t,c)?,kind(&k)?,b).await?))))
}
pub(super) async fn edit(State(a):State<Shared>,Extension(p):Extension<Principal>,Path((t,c,k,id)):Path<(i64,i64,String,i64)>,Json(b):Json<Edit>)->ResultJson{
    Ok(Json(json!(a.store.foundation_edit(p,scope(t,c)?,kind(&k)?,id,b).await?)))
}
