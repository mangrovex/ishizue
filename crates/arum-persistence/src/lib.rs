#![forbid(unsafe_code)]
//! Experimental PostgreSQL adapter. Lab identities are NOT authentication.
pub mod crm;
pub mod foundation;
use arum_security::{Role,Permission,allows,submit_owner,approve_attributes};
use sqlx::{postgres::PgPoolOptions, PgPool, Postgres, Transaction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope { pub tenant: i64, pub company: i64 }
#[derive(Debug, Clone, Copy)]
pub enum LabActor { Seller, Supervisor, OtherCompany, OtherTenant, Viewer, OtherSeller, Inactive, WorkflowSupervisor, GovernanceSeller, GovernanceSupervisor }
impl LabActor {
    fn id(self) -> i64 { match self { Self::Seller=>1,Self::Supervisor=>2,Self::OtherCompany=>3,
        Self::OtherTenant=>4,Self::Viewer=>5,Self::OtherSeller=>6,Self::Inactive=>7,Self::WorkflowSupervisor=>8,Self::GovernanceSeller=>9,Self::GovernanceSupervisor=>10 } }
}
/// Trusted in-process adapter boundary; never deserialize this type from HTTP.
#[derive(Clone)]
pub enum Principal { Lab(LabActor), Oidc { issuer: String, subject: String } }
impl From<LabActor> for Principal { fn from(a:LabActor)->Self { Self::Lab(a) } }
#[derive(Debug, PartialEq, Eq)]
pub enum Error { Denied, NotFound, InvalidInput, Overflow, Conflict, InvalidState, Database, UnsafeRole, InjectedFailure }
fn db(e: sqlx::Error) -> Error {
    if let sqlx::Error::Database(d) = &e {
        match d.code().as_deref() {
            Some("23505") => return Error::Conflict,
            Some("42501") => return Error::Denied,
            _ => {}
        }
    }
    Error::Database // intentionally omit DB detail from caller error
}
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct Quote { pub id: i64, pub total_minor: i64, pub revision: i64, pub status: String }
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct Order { pub id: i64, pub quotation_id: i64, pub total_minor: i64 }
#[derive(Debug, sqlx::FromRow)]
struct Replay { quotation_id: i64, expected_revision: i64, order_id: i64 }

#[derive(Clone)]
pub struct PgStore { pool: PgPool }
// Only the adapter owns the transaction. No arbitrary SQL access via the public API.
struct UnitOfWork { tx: Transaction<'static, Postgres>, scope: Scope, actor: i64, role: Role, approval_limit:Option<i64>, denied:Vec<String> }
impl UnitOfWork {
    async fn begin(pool: &PgPool, principal: Principal, scope: Scope,permission:Permission) -> Result<Self, Error> {
        if scope.tenant <= 0 || scope.company <= 0 { return Err(Error::InvalidInput); }
        let mut tx = pool.begin().await.map_err(db)?;
        sqlx::query("SET LOCAL lock_timeout='5s'").execute(&mut *tx).await.map_err(db)?;
        sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtextextended($1,0))").bind(format!("arum:governance:{}:{}",scope.tenant,scope.company)).execute(&mut *tx).await.map_err(db)?;
        sqlx::query("SELECT set_config('arum.tenant',$1,true),set_config('arum.company',$2,true),set_config('arum.actor','',true),set_config('arum.oidc_issuer','',true),set_config('arum.oidc_subject','',true)")
            .bind(scope.tenant.to_string()).bind(scope.company.to_string()).execute(&mut *tx).await.map_err(db)?;
        let actor = match principal {
            Principal::Lab(a)=>a.id(),
            Principal::Oidc{issuer,subject}=>{
                sqlx::query("SELECT set_config('arum.oidc_issuer',$1,true),set_config('arum.oidc_subject',$2,true)")
                    .bind(&issuer).bind(&subject).execute(&mut *tx).await.map_err(db)?;
                sqlx::query_scalar::<_,i64>("SELECT actor_id FROM arum.oidc_identity WHERE tenant_id=$1 AND issuer=$2 AND subject=$3 AND active")
                    .bind(scope.tenant).bind(issuer).bind(subject).fetch_optional(&mut *tx).await.map_err(db)?.ok_or(Error::Denied)?
            }
        };
        sqlx::query("SELECT set_config('arum.tenant',$1,true),set_config('arum.company',$2,true),set_config('arum.actor',$3,true)")
            .bind(scope.tenant.to_string()).bind(scope.company.to_string()).bind(actor.to_string())
            .execute(&mut *tx).await.map_err(db)?;
        let role: Option<String> = sqlx::query_scalar("SELECT role FROM arum.membership WHERE tenant_id=$1 AND company_id=$2 AND actor_id=$3 AND active")
            .bind(scope.tenant).bind(scope.company).bind(actor).fetch_optional(&mut *tx).await.map_err(db)?;
        let role = match role.as_deref() {
            Some("seller")=>Role::Seller, Some("supervisor")=>Role::Supervisor, Some("viewer")=>Role::Viewer,
            _=>return Err(Error::Denied),
        };
        let restriction:Option<(Vec<String>,Option<i64>)>=sqlx::query_as("SELECT denied,approval_limit_minor FROM arum.security_restriction WHERE tenant_id=$1 AND company_id=$2 AND actor_id=$3").bind(scope.tenant).bind(scope.company).bind(actor).fetch_optional(&mut *tx).await.map_err(db)?;
        let (denied,approval_limit)=restriction.unwrap_or_default();
        if !allows(role,permission,&denied){return Err(Error::Denied)}
        Ok(Self {tx,scope,actor,role,approval_limit,denied})
    }
    async fn commit(self) -> Result<(), Error> { self.tx.commit().await.map_err(db) }
    async fn insert_quotation(&mut self, id: i64, total: i64) -> Result<Quote, Error> {
        if self.role != Role::Seller {
            return Err(Error::Denied);
        }
        sqlx::query_as(
            "INSERT INTO arum.quotation (tenant_id,company_id,id,total_minor,created_by)
             VALUES ($1,$2,$3,$4,$5) RETURNING id,total_minor,revision,status",
        )
        .bind(self.scope.tenant)
        .bind(self.scope.company)
        .bind(id)
        .bind(total)
        .bind(self.actor)
        .fetch_one(&mut *self.tx)
        .await
        .map_err(db)
    }
    async fn quotation(&mut self, id:i64) -> Result<Quote,Error> {
        sqlx::query_as("SELECT id,total_minor,revision,status FROM arum.quotation WHERE tenant_id=$1 AND company_id=$2 AND id=$3")
            .bind(self.scope.tenant).bind(self.scope.company).bind(id).fetch_optional(&mut *self.tx).await.map_err(db)?.ok_or(Error::NotFound)
    }
    async fn quote_owner(&mut self,id:i64)->Result<i64,Error>{
        sqlx::query_scalar("SELECT created_by FROM arum.quotation WHERE tenant_id=$1 AND company_id=$2 AND id=$3").bind(self.scope.tenant).bind(self.scope.company).bind(id).fetch_optional(&mut *self.tx).await.map_err(db)?.ok_or(Error::NotFound)
    }
    async fn order(&mut self, id:i64) -> Result<Order,Error> {
        sqlx::query_as("SELECT id,quotation_id,total_minor FROM arum.sales_order WHERE tenant_id=$1 AND company_id=$2 AND id=$3")
            .bind(self.scope.tenant).bind(self.scope.company).bind(id).fetch_optional(&mut *self.tx).await.map_err(db)?.ok_or(Error::NotFound)
    }
    async fn serialize_quote(&mut self,id:i64) -> Result<(),Error> {
        // Scoped advisory lock for trusted command writers, released at transaction end.
        // Collisions can only reduce concurrency, not authorize a record.
        let key = format!("arum:quote:{}:{}:{}",self.scope.tenant,self.scope.company,id);
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))").bind(key)
            .execute(&mut *self.tx).await.map_err(db)?;
        Ok(())
    }
}
impl PgStore {
    pub async fn connect(url:&str,max_connections:u32) -> Result<Self,Error> {
        if max_connections == 0 { return Err(Error::InvalidInput); }
        let pool = PgPoolOptions::new().max_connections(max_connections).connect(url).await.map_err(db)?;
        let safe: bool=sqlx::query_scalar("SELECT current_user='arum_app' AND session_user='arum_app' AND NOT rolsuper AND NOT rolbypassrls AND NOT rolcreaterole AND NOT rolcreatedb AND NOT rolreplication AND NOT pg_has_role(current_user,'arum_migrator','MEMBER') AND NOT pg_has_role(current_user,'arum_governor','MEMBER') AND NOT pg_has_role(current_user,'arum_auditor','MEMBER') AND NOT EXISTS(SELECT 1 FROM pg_auth_members m WHERE m.member=(SELECT oid FROM pg_roles WHERE rolname=current_user)) FROM pg_roles WHERE rolname=current_user")
            .fetch_one(&pool).await.map_err(db)?;
        if !safe { pool.close().await; return Err(Error::UnsafeRole); }
        Ok(Self {pool})
    }
    /// Minimal readiness check; no data or privileged scope.
    pub async fn ping(&self) -> bool { matches!(sqlx::query_scalar::<_,i32>("SELECT 1").fetch_one(&self.pool).await,Ok(1)) }
    pub async fn read(&self,actor:impl Into<Principal>,scope:Scope,id:i64)->Result<Quote,Error> {
        let mut u=UnitOfWork::begin(&self.pool,actor.into(),scope,Permission::QuoteRead).await?;
        let q=u.quotation(id).await?; u.commit().await?; Ok(q)
    }
    /// Bounded keyset page, with capabilities derived from active membership, never JWT roles.
    pub async fn list_quotations(&self,actor:impl Into<Principal>,scope:Scope,after:i64,limit:i64)->Result<(Vec<Quote>,Option<i64>,&'static str),Error>{
        if after<0 || !(1..=100).contains(&limit){return Err(Error::InvalidInput);}
        let mut u=UnitOfWork::begin(&self.pool,actor.into(),scope,Permission::QuoteRead).await?;
        let mut rows:Vec<Quote>=sqlx::query_as("SELECT id,total_minor,revision,status FROM arum.quotation WHERE tenant_id=$1 AND company_id=$2 AND id>$3 ORDER BY id LIMIT $4")
            .bind(scope.tenant).bind(scope.company).bind(after).bind(limit+1)
            .fetch_all(&mut *u.tx).await.map_err(db)?;
        let more=rows.len()>limit as usize;
        rows.truncate(limit as usize);
        let next=if more {rows.last().map(|q|q.id)} else {None};
        let role=match u.role { Role::Seller=>"seller",Role::Supervisor=>"supervisor",Role::Viewer=>"viewer" };
        u.commit().await?;
        Ok((rows,next,role))
    }
    pub async fn create(&self,actor:impl Into<Principal>,scope:Scope,id:i64,qty:i64,price_minor:i64)->Result<Quote,Error> {
        if id<=0 || qty<=0 || price_minor<=0 { return Err(Error::InvalidInput); }
        let total=qty.checked_mul(price_minor).ok_or(Error::Overflow)?;
        let mut u=UnitOfWork::begin(&self.pool,actor.into(),scope,Permission::QuoteCreate).await?;
        let q = u.insert_quotation(id, total).await?;
        u.commit().await?; Ok(q)
    }
    pub async fn submit(&self,actor:impl Into<Principal>,scope:Scope,id:i64,revision:i64)->Result<Quote,Error> {
        let mut u=UnitOfWork::begin(&self.pool,actor.into(),scope,Permission::QuoteSubmit).await?;
        if u.role!=Role::Seller { return Err(Error::Denied); }
        u.serialize_quote(id).await?;
        let q=u.quotation(id).await?;
        let owner=u.quote_owner(id).await?;if !submit_owner(u.actor,owner){return Err(Error::Denied)}
        if q.revision!=revision { return Err(Error::Conflict); }
        if q.status!="draft" { return Err(Error::InvalidState); }
        let next=revision.checked_add(1).ok_or(Error::Overflow)?;
        let q=sqlx::query_as("UPDATE arum.quotation SET status='pending',revision=$5 WHERE tenant_id=$1 AND company_id=$2 AND id=$3 AND revision=$4 AND status='draft' RETURNING id,total_minor,revision,status")
            .bind(scope.tenant).bind(scope.company).bind(id).bind(revision).bind(next)
            .fetch_optional(&mut *u.tx).await.map_err(db)?.ok_or(Error::Conflict)?;
        u.commit().await?; Ok(q)
    }
    pub async fn approve(&self,actor:impl Into<Principal>,scope:Scope,id:i64,revision:i64,key:&str)->Result<Order,Error> {
        self.approve_inner(actor,scope,id,revision,key,false).await
    }
    async fn approve_inner(&self,actor:impl Into<Principal>,scope:Scope,id:i64,revision:i64,key:&str,fail:bool)->Result<Order,Error> {
        if id<=0 || revision<0 || key.is_empty() || key.len()>128 || key.contains('\0') { return Err(Error::InvalidInput); }
        let mut u=UnitOfWork::begin(&self.pool,actor.into(),scope,Permission::QuoteApprove).await?;
        if u.role!=Role::Supervisor { return Err(Error::Denied); }
        u.serialize_quote(id).await?;
        let q=u.quotation(id).await?;
        let owner=u.quote_owner(id).await?;if !approve_attributes(u.actor,owner,q.total_minor,u.approval_limit){return Err(Error::Denied)}
        // Reauthorization and object visibility precede replay.
        let prior: Option<Replay>=sqlx::query_as("SELECT quotation_id,expected_revision,order_id FROM arum.idempotency WHERE tenant_id=$1 AND company_id=$2 AND actor_id=$3 AND request_key=$4")
            .bind(scope.tenant).bind(scope.company).bind(u.actor).bind(key)
            .fetch_optional(&mut *u.tx).await.map_err(db)?;
        if let Some(p)=prior {
            if p.quotation_id!=id || p.expected_revision!=revision { return Err(Error::Conflict); }
            let o=u.order(p.order_id).await?; u.commit().await?; return Ok(o);
        }
        if q.revision!=revision { return Err(Error::Conflict); }
        if q.status!="pending" { return Err(Error::InvalidState); }
        let next=revision.checked_add(1).ok_or(Error::Overflow)?;
        let n=sqlx::query("UPDATE arum.quotation SET status='approved',revision=$5 WHERE tenant_id=$1 AND company_id=$2 AND id=$3 AND revision=$4 AND status='pending'")
            .bind(scope.tenant).bind(scope.company).bind(id).bind(revision).bind(next)
            .execute(&mut *u.tx).await.map_err(db)?.rows_affected();
        if n!=1 { return Err(Error::Conflict); }
        let o=sqlx::query_as("INSERT INTO arum.sales_order (tenant_id,company_id,id,quotation_id,total_minor) VALUES ($1,$2,$3,$3,$4) RETURNING id,quotation_id,total_minor")
            .bind(scope.tenant).bind(scope.company).bind(id).bind(q.total_minor).fetch_one(&mut *u.tx).await.map_err(db)?;
        if fail { u.tx.rollback().await.map_err(db)?; return Err(Error::InjectedFailure); }
        sqlx::query("INSERT INTO arum.audit_event (tenant_id,company_id,order_id,actor_id,action) VALUES ($1,$2,$3,$4,'quotation.approve')")
            .bind(scope.tenant).bind(scope.company).bind(id).bind(u.actor).execute(&mut *u.tx).await.map_err(db)?;
        sqlx::query("INSERT INTO arum.outbox_event (tenant_id,company_id,order_id,event_type) VALUES ($1,$2,$3,'sales.order.created.v1')")
            .bind(scope.tenant).bind(scope.company).bind(id).execute(&mut *u.tx).await.map_err(db)?;
        sqlx::query("INSERT INTO arum.idempotency (tenant_id,company_id,actor_id,request_key,quotation_id,expected_revision,order_id) VALUES ($1,$2,$3,$4,$5,$6,$5)")
            .bind(scope.tenant).bind(scope.company).bind(u.actor).bind(key).bind(id).bind(revision).execute(&mut *u.tx).await.map_err(db)?;
        u.commit().await?; Ok(o)
    }
    pub async fn counts(&self,actor:impl Into<Principal>,scope:Scope,id:i64)->Result<(i64,i64,i64),Error> {
        let mut u=UnitOfWork::begin(&self.pool,actor.into(),scope,Permission::QuoteApprove).await?;
        if u.role!=Role::Supervisor { return Err(Error::Denied); }
        let c=sqlx::query_as("SELECT (SELECT count(*) FROM arum.sales_order WHERE tenant_id=$1 AND company_id=$2 AND id=$3), (SELECT count(*) FROM arum.audit_event WHERE tenant_id=$1 AND company_id=$2 AND order_id=$3), (SELECT count(*) FROM arum.outbox_event WHERE tenant_id=$1 AND company_id=$2 AND order_id=$3)")
            .bind(scope.tenant).bind(scope.company).bind(id).fetch_one(&mut *u.tx).await.map_err(db)?;
        u.commit().await?; Ok(c)
    }
    /// One consistent snapshot of the active tenant registry, gated by company membership.
    pub async fn active_metadata(&self, actor:impl Into<Principal>,scope:Scope)->Result<(i64,i64,String,serde_json::Value),Error>{
        let mut u=UnitOfWork::begin(&self.pool,actor.into(),scope,Permission::MetadataRead).await?;
        let (generation,revision,digest,snapshot):(i64,i64,String,sqlx::types::Json<serde_json::Value>)=sqlx::query_as(
            "SELECT a.generation,a.revision,g.digest,g.snapshot FROM arum.registry_active a JOIN arum.registry_generation g ON g.tenant_id=a.tenant_id AND g.generation=a.generation WHERE a.tenant_id=$1")
            .bind(scope.tenant).fetch_optional(&mut *u.tx).await.map_err(db)?.ok_or(Error::NotFound)?;
        u.commit().await?; Ok((generation,revision,digest,snapshot.0))
    }
    pub async fn close(&self) { self.pool.close().await; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore = "requires isolated PostgreSQL lab and seeded fixtures"]
    async fn rollback_after_order_insert() {
        let url=std::env::var("ARUM_APP_URL").expect("lab URL");
        let s=PgStore::connect(&url,2).await.unwrap();
        let scope=Scope{tenant:1,company:1};
        let id=i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros()).unwrap();
        s.create(LabActor::Seller,scope,id,2,1025).await.unwrap();
        s.submit(LabActor::Seller,scope,id,0).await.unwrap();
        let key=format!("rollback-{id}");
        assert_eq!(s.approve_inner(LabActor::Supervisor,scope,id,1,&key,true).await,Err(Error::InjectedFailure));
        assert_eq!(s.counts(LabActor::Supervisor,scope,id).await.unwrap(),(0,0,0));
        assert_eq!(s.read(LabActor::Supervisor,scope,id).await.unwrap().status,"pending");
        assert!(s.approve(LabActor::Supervisor,scope,id,1,&key).await.is_ok());
    }
}
mod declarative;

mod workflow;
