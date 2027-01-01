use arum_metadata::registry::{self,Package,Error,Kind,Field};
use semver::{Version,VersionReq};
use std::path::{Path,PathBuf};
fn root()->PathBuf{Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules")}
fn packages()->Vec<Package>{["sales.core","sales.review"].iter().map(|m|registry::load(&root().join(m)).unwrap()).collect()}
fn kernel()->Version{Version::new(0,3,0)}
#[test] fn deterministic_and_extension(){
    let p=packages();let mut r=p.clone();r.reverse();
    let a=registry::compile(&p,&kernel()).unwrap();let b=registry::compile(&r,&kernel()).unwrap();
    assert_eq!(a,b);assert_eq!(registry::digest(&a),registry::digest(&b));
    assert_eq!(a.models["sales.quotation"].fields["sales.review.note"].owner,"sales.review");
    assert_eq!(p[0].definition.models[0].fields.len(),3);
}
#[test] fn missing_dependency(){assert!(matches!(registry::compile(&packages()[1..],&kernel()),Err(Error::MissingDependency(_))));}
#[test] fn version_mismatch(){
    let mut p=packages();p[0].manifest.version=Version::new(2,0,0);
    assert!(matches!(registry::compile(&p,&kernel()),Err(Error::VersionMismatch(_))));
}
#[test] fn cycle(){
    let mut p=packages();p[0].manifest.dependencies.insert("sales.review".into(),VersionReq::STAR);
    assert_eq!(registry::compile(&p,&kernel()),Err(Error::Cycle));
}
#[test] fn collision(){
    let mut p=packages();let f=p[1].definition.extensions[0].fields[0].clone();p[1].definition.extensions[0].fields.push(f);
    assert!(matches!(registry::compile(&p,&kernel()),Err(Error::DuplicateField(_))));
}
#[test] fn required_extension_rejected(){
    let mut p=packages();p[1].definition.extensions[0].fields[0].required=true;
    assert!(matches!(registry::compile(&p,&kernel()),Err(Error::InvalidField(_))));
}
#[test] fn unknown_relation(){
    let mut p=packages();p[0].definition.models[1].fields[0].target=Some("missing.model".into());
    assert!(matches!(registry::compile(&p,&kernel()),Err(Error::MissingModel(_))));
}
#[test] fn upgrade_only_additive(){
    let mut p=packages();let a=registry::compile(&p,&kernel()).unwrap();
    p[0].manifest.version=Version::new(0,1,1);
    p[0].definition.models[0].fields.push(Field{id:"memo".into(),kind:Kind::Text,required:false,target:None});
    let b=registry::compile(&p,&kernel()).unwrap();assert!(registry::compatible(&a,&b).is_ok());
    assert!(registry::compatible(&b,&a).is_err());
    p[0].definition.models[0].fields[0].kind=Kind::Integer;
    let c=registry::compile(&p,&kernel()).unwrap();assert!(registry::compatible(&a,&c).is_err());
}
#[test] fn refuse_same_version_modified(){
    let mut p=packages();let a=registry::compile(&p,&kernel()).unwrap();
    p[1].definition.extensions[0].fields[0].kind=Kind::Boolean;
    assert!(registry::compatible(&a,&registry::compile(&p,&kernel()).unwrap()).is_err());
}
#[test] fn malformed_schema(){
    let d=serde_json::from_str::<registry::Definition>(r#"{"schema_version":1,"models":[],"extensions":[],"eval":"evil"}"#);
    assert!(d.is_err());
}
#[test] fn incompatible_kernel(){assert!(matches!(registry::compile(&packages(),&Version::new(0,2,0)),Err(Error::IncompatibleKernel(_))));}
