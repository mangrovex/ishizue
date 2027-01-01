//! Trusted operator configuration. Never format secret value or path in errors.
use std::{fmt,io::Read,path::Path};
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct SecretError;
impl fmt::Display for SecretError{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("missing, ambiguous or unsafe secret configuration")}}
impl std::error::Error for SecretError{}
fn validate(s:String)->Result<String,SecretError>{
 if s.is_empty()||s.len()>4096||s.chars().any(|c|c.is_control()){Err(SecretError)}else{Ok(s)}
}
#[cfg(unix)]
pub fn read_file(p:&Path)->Result<String,SecretError>{
 use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
 let f=std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(p).map_err(|_|SecretError)?;
 let m=f.metadata().map_err(|_|SecretError)?;
 if !m.is_file()||m.mode()&0o077!=0||m.len()>4097{return Err(SecretError)}
 let mut buf=Vec::new();f.take(4098).read_to_end(&mut buf).map_err(|_|SecretError)?;
 if buf.last()==Some(&b'\n'){buf.pop();}
 if buf.last()==Some(&b'\r'){buf.pop();}
 validate(String::from_utf8(buf).map_err(|_|SecretError)?)
}
#[cfg(not(unix))]
pub fn read_file(_: &Path)->Result<String,SecretError>{Err(SecretError)}
pub fn read(name:&str)->Result<String,SecretError>{
 let a=std::env::var_os(name);let b=std::env::var_os(format!("{name}_FILE"));
 match(a,b){(Some(v),None)=>validate(v.into_string().map_err(|_|SecretError)?),(None,Some(p))=>read_file(Path::new(&p)),_=>Err(SecretError)}
}
#[cfg(all(test,unix))]
mod tests{
 use super::*;
 use std::{os::unix::fs::{OpenOptionsExt,PermissionsExt,symlink},io::Write};
 #[test]fn file_loader_rejects_permissions_symlinks_and_multiline(){
  let d=std::env::temp_dir().join(format!("arum-secret-test-{}-{:?}",std::process::id(),std::thread::current().id()));
  std::fs::create_dir(&d).unwrap();std::fs::set_permissions(&d,std::fs::Permissions::from_mode(0o700)).unwrap();
  let p=d.join("secret");let mut f=std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&p).unwrap();f.write_all(b"synthetic-value\n").unwrap();drop(f);
  assert_eq!(read_file(&p).unwrap(),"synthetic-value");
  let link=d.join("link");symlink(&p,&link).unwrap();assert!(read_file(&link).is_err());
  std::fs::set_permissions(&p,std::fs::Permissions::from_mode(0o644)).unwrap();assert!(read_file(&p).is_err());
  std::fs::set_permissions(&p,std::fs::Permissions::from_mode(0o600)).unwrap();std::fs::write(&p,b"x\ny").unwrap();assert!(read_file(&p).is_err());
  std::fs::remove_dir_all(d).unwrap();
 }
}
