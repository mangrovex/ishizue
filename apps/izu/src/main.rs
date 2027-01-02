#![forbid(unsafe_code)]
mod local;
use arum_metadata::{registry::{self,Package},persistence::{RegistryStore,LabAdmin}};
use std::{path::Path,env,process::ExitCode};
fn packages(paths:&[String])->Result<Vec<Package>,String>{
    paths.iter().map(|p|registry::load(Path::new(p)).map_err(|e|format!("{e:?}"))).collect()
}
fn number(s:&str)->Result<i64,String>{s.parse().map_err(|_|"Invalid number".into())}
fn legacy_usage()->String{
    "Uso: izu <comando>\n  plan <module-dir>...\n  active <tenant>\n  publish <tenant> <expected-revision> <module-dir>...\n  rollback <tenant> <expected-revision> <generation>".into()
}
#[tokio::main]
async fn main()->ExitCode{
    match run().await{Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("{e}");ExitCode::FAILURE}}
}
async fn run()->Result<(),String>{
    let args:Vec<String>=env::args().skip(1).collect();
    let Some(command)=args.first().map(String::as_str) else{return Err(local::USAGE.into());};
    if args.len() == 1 && matches!(command, "--help" | "-h") {
        println!("{}", local::USAGE);
        return Ok(());
    }
    if args.len() == 1 && matches!(command, "--version" | "-V") {
        println!("izu {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if command == "init" || command == "module" {
        return local::dispatch(&args);
    }
    if command=="plan" && args.len()>1{
        let kernel=semver::Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e|e.to_string())?;
        let s=registry::compile(&packages(&args[1..])?,&kernel).map_err(|e|format!("{e:?}"))?;
        println!("Digest: {}",registry::digest(&s).map_err(|e|format!("{e:?}"))?);
        println!("{}",serde_json::to_string_pretty(&s).map_err(|e|e.to_string())?);
        return Ok(());
    }
    if !matches!(command,"active"|"publish"|"rollback")||args.len()<2{return Err(legacy_usage());}
    let tenant=number(&args[1])?;
    // CLI is explicitly lab-only. Never route caller inputs to this fixture in a service.
    let actor=match tenant{1=>LabAdmin::TenantOne,2=>LabAdmin::TenantTwo,_=>return Err("Only synthetic tenants 1 and 2".into())};
    let url=arum_security::secrets::read("ARUM_META_URL").map_err(|_|"Missing ARUM_META_URL".to_string())?;
    let db=RegistryStore::connect(&url,2).await.map_err(|e|format!("{e:?}"))?;
    let active=match command{
        "active" if args.len()==2=>db.active(tenant,actor).await.map_err(|e|format!("{e:?}"))?,
        "publish" if args.len()>=4=>Some(db.publish(tenant,actor,number(&args[2])?,&packages(&args[3..])?).await.map_err(|e|format!("{e:?}"))?),
        "rollback" if args.len()==4=>Some(db.rollback(tenant,actor,number(&args[2])?,number(&args[3])?).await.map_err(|e|format!("{e:?}"))?),
        _=>return Err(legacy_usage()),
    };
    if let Some(a)=active{
        println!("Tenant {tenant}: revision={}, generation={}, digest={}",a.revision,a.generation,a.digest);
        println!("{}",serde_json::to_string_pretty(&a.snapshot).map_err(|e|e.to_string())?);
    }else{println!("Tenant {tenant}: inactive; revision=0");}
    Ok(())
}
