use crate::registry::{self,Package,Snapshot};
use semver::Version;
use sqlx::{postgres::PgPoolOptions,types::Json, PgPool,Postgres,Transaction};

#[derive(Debug,Clone,Copy)]
pub enum LabAdmin { TenantOne,TenantTwo,Inactive }
impl LabAdmin {fn id(self)->i64{match self{Self::TenantOne=>101,Self::TenantTwo=>102,Self::Inactive=>103}}}
#[derive(Debug,PartialEq,Eq)]
pub enum Error { Denied, UnsafeRole, InvalidInput, Conflict, Missing, Corrupt, Database, VersionReuse, Compile(registry::Error) }
impl From<registry::Error> for Error {fn from(e:registry::Error)->Self{Self::Compile(e)}}
fn db(e:sqlx::Error)->Error{
    if let sqlx::Error::Database(d)=&e{match d.code().as_deref(){Some("42501")=>return Error::Denied,Some("23505")=>return Error::Conflict,_=>{}}}
    Error::Database
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Active{pub revision:i64,pub generation:i64,pub digest:String,pub snapshot:Snapshot}
#[derive(Clone)]
pub struct RegistryStore{pool:PgPool}
struct Uow{tx:Transaction<'static,Postgres>,tenant:i64,actor:i64}
impl Uow{
    async fn begin(pool:&PgPool,tenant:i64,actor:LabAdmin)->Result<Self,Error>{
        if tenant<=0{return Err(Error::InvalidInput);}
        let mut tx=pool.begin().await.map_err(db)?;
        let a=actor.id();
        sqlx::query("SELECT set_config('arum.meta_tenant',$1,true),set_config('arum.meta_actor',$2,true)")
            .bind(tenant.to_string()).bind(a.to_string()).execute(&mut *tx).await.map_err(db)?;
        let allowed:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM arum.metadata_admin WHERE tenant_id=$1 AND actor_id=$2 AND active)")
            .bind(tenant).bind(a).fetch_one(&mut *tx).await.map_err(db)?;
        if !allowed{return Err(Error::Denied);}
        Ok(Self{tx,tenant,actor:a})
    }
    async fn lock(&mut self)->Result<(),Error>{
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))").bind(format!("arum:registry:{}",self.tenant))
            .execute(&mut *self.tx).await.map_err(db)?;
        Ok(())
    }
    async fn active(&mut self)->Result<Option<Active>,Error>{
        let r:Option<(i64,i64,String,Json<Snapshot>)>=sqlx::query_as("SELECT a.revision,a.generation,g.digest,g.snapshot FROM arum.registry_active a JOIN arum.registry_generation g ON g.tenant_id=a.tenant_id AND g.generation=a.generation WHERE a.tenant_id=$1")
            .bind(self.tenant).fetch_optional(&mut *self.tx).await.map_err(db)?;
        r.map(|(revision,generation,digest,Json(snapshot))| {
            if registry::digest(&snapshot)?!=digest{return Err(Error::Corrupt);}
            Ok(Active{revision,generation,digest,snapshot})
        }).transpose()
    }
    async fn historical(&mut self,generation:i64)->Result<(String,Snapshot),Error>{
        let (digest,Json(snapshot)):(String,Json<Snapshot>)=sqlx::query_as("SELECT digest,snapshot FROM arum.registry_generation WHERE tenant_id=$1 AND generation=$2")
            .bind(self.tenant).bind(generation).fetch_optional(&mut *self.tx).await.map_err(db)?.ok_or(Error::Missing)?;
        if registry::digest(&snapshot)?!=digest{return Err(Error::Corrupt);}
        Ok((digest,snapshot))
    }
    async fn point(&mut self,expected:i64,next:i64,generation:i64,action:&str)->Result<(),Error>{
        let n=if expected==0{
            sqlx::query("INSERT INTO arum.registry_active(tenant_id,generation,revision) VALUES($1,$2,$3)")
                .bind(self.tenant).bind(generation).bind(next).execute(&mut *self.tx).await.map_err(db)?.rows_affected()
        }else{
            sqlx::query("UPDATE arum.registry_active SET generation=$2,revision=$3 WHERE tenant_id=$1 AND revision=$4")
                .bind(self.tenant).bind(generation).bind(next).bind(expected).execute(&mut *self.tx).await.map_err(db)?.rows_affected()
        };
        if n!=1{return Err(Error::Conflict);}
        sqlx::query("INSERT INTO arum.registry_audit(tenant_id,revision,generation,actor_id,action) VALUES($1,$2,$3,$4,$5)")
            .bind(self.tenant).bind(next).bind(generation).bind(self.actor).bind(action).execute(&mut *self.tx).await.map_err(db)?;
        Ok(())
    }
    async fn commit(self)->Result<(),Error>{self.tx.commit().await.map_err(db)}
}
impl RegistryStore{
    pub async fn connect(url:&str,connections:u32)->Result<Self,Error>{
        if connections==0{return Err(Error::InvalidInput);}
        let pool=PgPoolOptions::new().max_connections(connections).connect(url).await.map_err(db)?;
        let ok:bool=sqlx::query_scalar("SELECT current_user='arum_meta' AND session_user='arum_meta' AND NOT rolsuper AND NOT rolbypassrls AND NOT rolcreaterole AND NOT rolcreatedb AND NOT rolreplication AND NOT pg_has_role(current_user,'arum_migrator','MEMBER') AND NOT pg_has_role(current_user,'arum_app','MEMBER') FROM pg_roles WHERE rolname=current_user").fetch_one(&pool).await.map_err(db)?;
        if !ok{pool.close().await;return Err(Error::UnsafeRole);}
        Ok(Self{pool})
    }
    pub async fn active(&self,tenant:i64,actor:LabAdmin)->Result<Option<Active>,Error>{
        let mut u=Uow::begin(&self.pool,tenant,actor).await?;
        let a=u.active().await?;u.commit().await?;Ok(a)
    }
    /// Candidate for entire tenant registry. No external file execution, DDL or automatic removal.
    pub async fn publish(&self,tenant:i64,actor:LabAdmin,expected:i64,packages:&[Package])->Result<Active,Error>{
        if expected<0{return Err(Error::InvalidInput);}
        let kernel=Version::parse(env!("CARGO_PKG_VERSION")).map_err(|_|Error::InvalidInput)?;
        let snapshot=registry::compile(packages,&kernel)?;
        let digest=registry::digest(&snapshot)?;
        let mut u=Uow::begin(&self.pool,tenant,actor).await?;
        u.lock().await?;
        let old=u.active().await?;
        if old.as_ref().map_or(0,|a|a.revision)!=expected{return Err(Error::Conflict);}
        if let Some(a)=old{
            if a.digest==digest{u.commit().await?;return Ok(a);}
            registry::compatible(&a.snapshot,&snapshot)?;
        }
        for (name,m) in &snapshot.modules{
            let version=m.version.to_string();
            let previous:Option<String>=sqlx::query_scalar("SELECT digest FROM arum.module_artifact WHERE tenant_id=$1 AND module_id=$2 AND version=$3")
                .bind(tenant).bind(name).bind(&version).fetch_optional(&mut *u.tx).await.map_err(db)?;
            match previous{
                Some(d) if d!=m.digest=>return Err(Error::VersionReuse),
                Some(_)=>{},
                None=>{sqlx::query("INSERT INTO arum.module_artifact(tenant_id,module_id,version,digest) VALUES($1,$2,$3,$4)")
                    .bind(tenant).bind(name).bind(&version).bind(&m.digest).execute(&mut *u.tx).await.map_err(db)?;},
            }
        }
        let next=expected.checked_add(1).ok_or(Error::InvalidInput)?;
        sqlx::query("INSERT INTO arum.registry_generation(tenant_id,generation,digest,snapshot,created_by) VALUES($1,$2,$3,$4,$5)")
            .bind(tenant).bind(next).bind(&digest).bind(Json(&snapshot)).bind(u.actor).execute(&mut *u.tx).await.map_err(db)?;
        u.point(expected,next,next,"publish").await?;
        u.commit().await?;Ok(Active{revision:next,generation:next,digest,snapshot})
    }
    /// Restore a previously committed metadata-only snapshot. Revision always increases.
    pub async fn rollback(&self,tenant:i64,actor:LabAdmin,expected:i64,generation:i64)->Result<Active,Error>{
        if expected<=0||generation<=0{return Err(Error::InvalidInput);}
        let mut u=Uow::begin(&self.pool,tenant,actor).await?;u.lock().await?;
        let old=u.active().await?.ok_or(Error::Missing)?;
        if old.revision!=expected{return Err(Error::Conflict);}
        if old.generation==generation{u.commit().await?;return Ok(old);}
        let (digest,snapshot)=u.historical(generation).await?;
        let next=expected.checked_add(1).ok_or(Error::InvalidInput)?;
        u.point(expected,next,generation,"rollback").await?;u.commit().await?;
        Ok(Active{revision:next,generation,digest,snapshot})
    }
}
