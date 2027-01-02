use serde::{Deserialize, Serialize};
use semver::{Version, VersionReq};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path,io::Read};

pub const FORMAT: u32 = 1;
const MAX_BYTES:u64=256*1024;
const MAX_MODULES:usize=64;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Io, Size, Parse, InvalidId(String), UnsupportedFormat, IncompatibleKernel(String),
    DuplicateModule(String), MissingDependency(String), VersionMismatch(String), Cycle,
    DuplicateModel(String), DuplicateField(String), MissingModel(String), UndeclaredDependency(String),
    InvalidField(String), BreakingChange(String), Downgrade(String),
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String, pub version: Version, pub kernel: VersionReq,
    pub schema_version: u32,
    #[serde(default)] pub dependencies: BTreeMap<String,VersionReq>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all="snake_case")]
pub enum Kind { Text, Integer, Boolean, MoneyMinor, Relation }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub id:String, pub kind:Kind,
    #[serde(default)] pub required:bool,
    #[serde(default)] pub target:Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Model { pub id:String, pub fields:Vec<Field> }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Extension { pub model:String, pub fields:Vec<Field> }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub schema_version:u32,
    #[serde(default)] pub models:Vec<Model>,
    #[serde(default)] pub extensions:Vec<Extension>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Package { pub manifest:Manifest, pub definition:Definition }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModuleRecord { pub version:Version, pub digest:String }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectiveField { pub owner:String, pub field:Field }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectiveModel { pub owner:String, pub fields:BTreeMap<String,EffectiveField> }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snapshot {
    pub schema_version:u32, pub order:Vec<String>,
    pub modules:BTreeMap<String,ModuleRecord>, pub models:BTreeMap<String,EffectiveModel>,
}
fn id(s:&str)->Result<(),Error> {
    if s.len()>128 || !s.split('.').all(|p| !p.is_empty() && p.as_bytes()[0].is_ascii_lowercase()
        && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b==b'_')) {
        return Err(Error::InvalidId(s.into()));
    }
    Ok(())
}
pub fn digest<T:Serialize>(value:&T)->Result<String,Error> {
    let bytes=serde_json::to_vec(value).map_err(|_|Error::Parse)?;
    Ok(format!("{:x}",Sha256::digest(bytes)))
}
fn read_file(path:&Path)->Result<String,Error> {
    let meta=fs::symlink_metadata(path).map_err(|_|Error::Io)?;
    if !meta.is_file() || meta.file_type().is_symlink() {return Err(Error::Io);}
    if meta.len()>MAX_BYTES {return Err(Error::Size);}
    let f=fs::File::open(path).map_err(|_|Error::Io)?;
    let mut bytes=Vec::new();
    f.take(MAX_BYTES+1).read_to_end(&mut bytes).map_err(|_|Error::Io)?;
    if bytes.len() as u64>MAX_BYTES {return Err(Error::Size);}
    String::from_utf8(bytes).map_err(|_|Error::Parse)
}
pub fn load(dir:&Path)->Result<Package,Error> {
    let meta=fs::symlink_metadata(dir).map_err(|_|Error::Io)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {return Err(Error::Io);}
    parse(&read_file(&dir.join("module.toml"))?, &read_file(&dir.join("models.json"))?)
}
/// Parse the same descriptor bytes that a caller has read and inventoried.
pub fn parse(manifest: &str, definition: &str) -> Result<Package, Error> {
    let manifest = toml::from_str(manifest).map_err(|_| Error::Parse)?;
    let definition = serde_json::from_str(definition).map_err(|_| Error::Parse)?;
    Ok(Package{manifest,definition})
}
fn field_check(f:&Field)->Result<(),Error>{
    id(&f.id)?;
    match (&f.kind,&f.target) {
        (Kind::Relation,Some(t))=>id(t)?,
        (Kind::Relation,None)=>return Err(Error::InvalidField(f.id.clone())),
        (_,Some(_))=>return Err(Error::InvalidField(f.id.clone())),
        _=>{}
    }
    Ok(())
}
fn add_field(model:&mut EffectiveModel,owner:&str,f:&Field)->Result<(),Error>{
    field_check(f)?;
    if model.fields.len()>=512{return Err(Error::Size);}
    if model.fields.contains_key(&f.id){return Err(Error::DuplicateField(f.id.clone()));}
    model.fields.insert(f.id.clone(),EffectiveField{owner:owner.into(),field:f.clone()});
    Ok(())
}
/// Resolves explicitly supplied versions; never downloads or executes a package.
pub fn compile(packages:&[Package],kernel:&Version)->Result<Snapshot,Error>{
    if packages.is_empty() || packages.len()>MAX_MODULES{return Err(Error::Size);}
    let mut by=BTreeMap::new();
    for p in packages{
        let m=&p.manifest;
        id(&m.id)?;
        if m.schema_version!=FORMAT || p.definition.schema_version!=FORMAT{return Err(Error::UnsupportedFormat);}
        if !m.kernel.matches(kernel){return Err(Error::IncompatibleKernel(m.id.clone()));}
        if by.insert(m.id.clone(),p).is_some(){return Err(Error::DuplicateModule(m.id.clone()));}
        if p.definition.models.len()>128 || p.definition.extensions.len()>128{return Err(Error::Size);}
    }
    for (name,p) in &by {
        for (d,req) in &p.manifest.dependencies {
            id(d)?;
            let provider=by.get(d).ok_or_else(||Error::MissingDependency(d.clone()))?;
            if !req.matches(&provider.manifest.version){return Err(Error::VersionMismatch(format!("{name}:{d}")));}
        }
    }
    let mut out=Snapshot{schema_version:FORMAT,order:Vec::new(),modules:BTreeMap::new(),models:BTreeMap::new()};
    let mut done:BTreeSet<String>=BTreeSet::new();
    let mut ancestors:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();
    while done.len()<by.len(){
        let (name,p)=by.iter().find(|(n,p)|!done.contains(*n)&&p.manifest.dependencies.keys().all(|d|done.contains(d))).ok_or(Error::Cycle)?;
        let mut deps=BTreeSet::new();
        for d in p.manifest.dependencies.keys(){
            deps.insert(d.clone());if let Some(a)=ancestors.get(d){deps.extend(a.iter().cloned());}
        }
        for model in &p.definition.models{
            id(&model.id)?;
            if out.models.contains_key(&model.id){return Err(Error::DuplicateModel(model.id.clone()));}
            let mut effective=EffectiveModel{owner:name.clone(),fields:BTreeMap::new()};
            for f in &model.fields {add_field(&mut effective,name,f)?;}
            out.models.insert(model.id.clone(),effective);
        }
        for ext in &p.definition.extensions{
            let m=out.models.get_mut(&ext.model).ok_or_else(||Error::MissingModel(ext.model.clone()))?;
            if m.owner!=*name&&!deps.contains(&m.owner){return Err(Error::UndeclaredDependency(m.owner.clone()));}
            for f in &ext.fields {
                if f.required || !f.id.starts_with(&format!("{name}.")){return Err(Error::InvalidField(f.id.clone()));}
                add_field(m,name,f)?;
            }
        }
        out.modules.insert(name.clone(),ModuleRecord{version:p.manifest.version.clone(),digest:digest(*p)?});
        ancestors.insert(name.clone(),deps);
        done.insert(name.clone());out.order.push(name.clone());
    }
    for m in out.models.values(){
        for f in m.fields.values(){
            if let Some(t)= &f.field.target {
                let owner=&out.models.get(t).ok_or_else(||Error::MissingModel(t.clone()))?.owner;
                if owner!=&f.owner && !ancestors.get(&f.owner).is_some_and(|a|a.contains(owner)){
                    return Err(Error::UndeclaredDependency(owner.clone()));
                }
            }
        }
    }
    if serde_json::to_vec(&out).map_err(|_|Error::Parse)?.len()>4*1024*1024{return Err(Error::Size);}
    Ok(out)
}
/// First-release safety: no removal, field/type/owner change or required new field
/// on existing models, or downgrade on normal publish. Rollback is a separate operation.
pub fn compatible(old:&Snapshot,new:&Snapshot)->Result<(),Error>{
    for (name,v) in &old.modules{
        let n=new.modules.get(name).ok_or_else(||Error::BreakingChange(name.clone()))?;
        if n.version<v.version{return Err(Error::Downgrade(name.clone()));}
        if n.version==v.version&&n.digest!=v.digest{return Err(Error::BreakingChange(name.clone()));}
    }
    for (name,m) in &old.models{
        let n=new.models.get(name).ok_or_else(||Error::BreakingChange(name.clone()))?;
        if m.owner!=n.owner{return Err(Error::BreakingChange(name.clone()));}
        for (f,v) in &m.fields {
            if n.fields.get(f)!=Some(v){return Err(Error::BreakingChange(format!("{name}:{f}")));}
        }
        for (f,v) in &n.fields{
            if !m.fields.contains_key(f)&&v.field.required{return Err(Error::BreakingChange(format!("{name}:{f}")));}
        }
    }
    Ok(())
}
