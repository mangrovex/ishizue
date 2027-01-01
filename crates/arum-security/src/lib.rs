#![forbid(unsafe_code)]
pub mod secrets;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Role { Seller,Supervisor,Viewer }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Permission { QuoteRead,QuoteCreate,QuoteSubmit,QuoteApprove,MetadataRead,AppRead,AppCreate,AppEdit,AppAction,FlowRead,FlowStart,FlowStep }
impl Permission {
 pub const ALL:[Self;12]=[Self::QuoteRead,Self::QuoteCreate,Self::QuoteSubmit,Self::QuoteApprove,Self::MetadataRead,Self::AppRead,Self::AppCreate,Self::AppEdit,Self::AppAction,Self::FlowRead,Self::FlowStart,Self::FlowStep];
 pub fn key(self)->&'static str{match self{Self::QuoteRead=>"quote.read",Self::QuoteCreate=>"quote.create",Self::QuoteSubmit=>"quote.submit",Self::QuoteApprove=>"quote.approve",Self::MetadataRead=>"metadata.read",Self::AppRead=>"app.read",Self::AppCreate=>"app.create",Self::AppEdit=>"app.edit",Self::AppAction=>"app.action",Self::FlowRead=>"flow.read",Self::FlowStart=>"flow.start",Self::FlowStep=>"flow.step"}}
 pub fn parse(s:&str)->Option<Self>{Self::ALL.into_iter().find(|p|p.key()==s)}
}
pub fn allows(role:Role,permission:Permission,denied:&[String])->bool{
 if denied.iter().any(|s|s==permission.key()||Permission::parse(s).is_none()){return false}
 use Permission::*;
 match permission{
  QuoteRead|MetadataRead|AppRead|FlowRead=>true,
  QuoteCreate|QuoteSubmit=>role==Role::Seller,
  QuoteApprove=>role==Role::Supervisor,
  AppCreate|AppEdit|AppAction|FlowStart|FlowStep=>matches!(role,Role::Seller|Role::Supervisor)
 }
}
pub fn submit_owner(actor:i64,owner:i64)->bool{actor>0&&actor==owner}
pub fn approve_attributes(actor:i64,owner:i64,minor:i64,limit:Option<i64>)->bool{
 actor>0&&owner>0&&actor!=owner&&minor>0&&limit.is_none_or(|n|n>0&&minor<=n)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn baseline_and_deny_precedence(){
  assert!(!allows(Role::Viewer,Permission::QuoteApprove,&[]));assert!(!allows(Role::Seller,Permission::QuoteApprove,&[]));
  assert!(allows(Role::Supervisor,Permission::QuoteApprove,&[]));
  assert!(!allows(Role::Supervisor,Permission::QuoteApprove,&["quote.approve".into()]));
  assert!(!allows(Role::Supervisor,Permission::QuoteApprove,&["unknown".into()]));
 }
 #[test]fn abac_owner_and_limit(){assert!(!submit_owner(1,2));assert!(submit_owner(2,2));assert!(!approve_attributes(2,2,10,None));assert!(approve_attributes(2,1,100,Some(100)));assert!(!approve_attributes(2,1,101,Some(100)));assert!(!approve_attributes(2,1,100,Some(0)));}
 #[test]fn permission_roundtrip(){for p in Permission::ALL{assert_eq!(Permission::parse(p.key()),Some(p));}}
}
