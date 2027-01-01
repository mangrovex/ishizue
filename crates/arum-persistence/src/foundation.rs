//! Foundation UoW: every data query uses the authenticated scope, never SQL from metadata.
use super::{db, Error, PgStore, Principal, Scope, UnitOfWork};
use arum_security::{allows, Permission, Role};
pub use arum_foundation::{Create, Edit, Fields, Kind, MAX_SAFE_ID, valid_id};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow, Serialize)]
pub struct Master {
    pub id:i64, pub kind:String, pub code:String, pub name:String, pub active:bool,
    pub country:Option<String>, pub customer:bool, pub supplier:bool,
    pub category_id:Option<i64>, pub unit_id:Option<i64>, pub revision:i64,
}
#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct CountryProfile { pub country:String,pub name:String,pub currency:String,pub locale:String,pub profile_version:i32 }
#[derive(Debug, Serialize)]
pub struct Page { pub items:Vec<Master>, pub next_after:Option<i64> }
const COLUMNS:&str="id,kind,code,name,active,country,customer,supplier,category_id,unit_id,revision";
fn map_master_error(e:sqlx::Error)->Error {
    if let sqlx::Error::Database(ref d)=e {
        match d.code().as_deref() {
            Some("23503")|Some("23514")|Some("22001")=>return Error::InvalidInput,
            _=>{}
        }
    }
    db(e)
}
fn valid(k:Kind,s:Scope,id:i64,f:&Fields)->bool {
    valid_id(id) && (k!=Kind::Company || id==s.company) && f.valid(k)
}
async fn one(u:&mut UnitOfWork,k:Kind,id:i64)->Result<Option<Master>,Error>{
    let sql=format!("SELECT {COLUMNS} FROM arum.business_master WHERE tenant_id=$1 AND company_id=$2 AND kind=$3 AND id=$4");
    sqlx::query_as(&sql).bind(u.scope.tenant).bind(u.scope.company).bind(k.key()).bind(id)
        .fetch_optional(&mut *u.tx).await.map_err(db)
}
impl PgStore {
    pub async fn foundation_countries(&self,p:impl Into<Principal>,s:Scope)->Result<Vec<CountryProfile>,Error>{
        let mut u=UnitOfWork::begin(&self.pool,p.into(),s,Permission::AppRead).await?;
        let rows=sqlx::query_as("SELECT country,name,currency,locale,profile_version FROM arum.country_profile ORDER BY country")
            .fetch_all(&mut *u.tx).await.map_err(db)?;
        u.commit().await?;Ok(rows)
    }
    pub async fn foundation_list(&self,p:impl Into<Principal>,s:Scope,k:Kind,after:i64,limit:i64)->Result<Page,Error>{
        if !(0..=MAX_SAFE_ID).contains(&after)||!(1..=100).contains(&limit){return Err(Error::InvalidInput)}
        let mut u=UnitOfWork::begin(&self.pool,p.into(),s,Permission::AppRead).await?;
        let sql=format!("SELECT {COLUMNS} FROM arum.business_master WHERE tenant_id=$1 AND company_id=$2 AND kind=$3 AND id>$4 ORDER BY id LIMIT $5");
        let mut items:Vec<Master>=sqlx::query_as(&sql).bind(s.tenant).bind(s.company).bind(k.key()).bind(after).bind(limit+1)
            .fetch_all(&mut *u.tx).await.map_err(db)?;
        let more=items.len()>limit as usize;items.truncate(limit as usize);
        let next_after=if more{items.last().map(|m|m.id)}else{None};
        u.commit().await?;Ok(Page{items,next_after})
    }
    pub async fn foundation_read(&self,p:impl Into<Principal>,s:Scope,k:Kind,id:i64)->Result<Master,Error>{
        if !valid_id(id){return Err(Error::InvalidInput)}
        let mut u=UnitOfWork::begin(&self.pool,p.into(),s,Permission::AppRead).await?;
        let row=one(&mut u,k,id).await?.ok_or(Error::NotFound)?;
        u.commit().await?;Ok(row)
    }
    pub async fn foundation_create(&self,p:impl Into<Principal>,s:Scope,k:Kind,b:Create)->Result<Master,Error>{
        if !valid(k,s,b.id,&b.fields){return Err(Error::InvalidInput)}
        let mut u=UnitOfWork::begin(&self.pool,p.into(),s,Permission::AppCreate).await?;
        if u.role!=Role::Supervisor || !allows(u.role,Permission::AppRead,&u.denied){return Err(Error::Denied)}
        let f=b.fields;
        let sql=format!("INSERT INTO arum.business_master(tenant_id,company_id,kind,id,code,name,active,country,customer,supplier,category_id,unit_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) RETURNING {COLUMNS}");
        let row=sqlx::query_as(&sql).bind(s.tenant).bind(s.company).bind(k.key()).bind(b.id)
            .bind(f.code).bind(f.name).bind(f.active).bind(f.country).bind(f.customer).bind(f.supplier).bind(f.category_id).bind(f.unit_id)
            .fetch_one(&mut *u.tx).await.map_err(map_master_error)?;
        u.commit().await?;Ok(row)
    }
    pub async fn foundation_edit(&self,p:impl Into<Principal>,s:Scope,k:Kind,id:i64,b:Edit)->Result<Master,Error>{
        if !valid(k,s,id,&b.fields)||!(0..MAX_SAFE_ID).contains(&b.expected_revision){return Err(Error::InvalidInput)}
        let mut u=UnitOfWork::begin(&self.pool,p.into(),s,Permission::AppEdit).await?;
        if u.role!=Role::Supervisor || !allows(u.role,Permission::AppRead,&u.denied){return Err(Error::Denied)}
        // Distinguish not found vs stale only after authenticated scope lookup.
        let prior=one(&mut u,k,id).await?.ok_or(Error::NotFound)?;
        if prior.revision!=b.expected_revision{return Err(Error::Conflict)}
        let f=b.fields;
        let sql=format!("UPDATE arum.business_master SET code=$6,name=$7,active=$8,country=$9,customer=$10,supplier=$11,category_id=$12,unit_id=$13,revision=revision+1 WHERE tenant_id=$1 AND company_id=$2 AND kind=$3 AND id=$4 AND revision=$5 RETURNING {COLUMNS}");
        let row=sqlx::query_as(&sql).bind(s.tenant).bind(s.company).bind(k.key()).bind(id).bind(b.expected_revision)
            .bind(f.code).bind(f.name).bind(f.active).bind(f.country).bind(f.customer).bind(f.supplier).bind(f.category_id).bind(f.unit_id)
            .fetch_optional(&mut *u.tx).await.map_err(map_master_error)?.ok_or(Error::Conflict)?;
        u.commit().await?;Ok(row)
    }
}
