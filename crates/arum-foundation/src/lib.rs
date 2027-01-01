#![forbid(unsafe_code)]
//! Typed business master data. Scope and identity belong to the persistence adapter.
use serde::{Deserialize, Serialize};

pub const MAX_SAFE_ID: i64 = 9_007_199_254_740_991;
pub fn valid_id(id: i64) -> bool { (1..=MAX_SAFE_ID).contains(&id) }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Company, Branch, Party, Category, Unit, Product }
impl Kind {
    pub fn key(self) -> &'static str {
        match self { Self::Company=>"company", Self::Branch=>"branch", Self::Party=>"party",
            Self::Category=>"category", Self::Unit=>"unit",Self::Product=>"product" }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s { "company"=>Some(Self::Company),"branch"=>Some(Self::Branch),"party"=>Some(Self::Party),
            "category"=>Some(Self::Category),"unit"=>Some(Self::Unit),"product"=>Some(Self::Product),_=>None }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fields {
    pub code: String,
    pub name: String,
    pub active: bool,
    pub country: Option<String>,
    pub customer: bool,
    pub supplier: bool,
    pub category_id: Option<i64>,
    pub unit_id: Option<i64>,
}
impl Fields {
    pub fn valid(&self, kind:Kind) -> bool {
        let code = !self.code.is_empty() && self.code.len()<=40 &&
            self.code.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b"-_.".contains(&b));
        let name = !self.name.trim().is_empty() && self.name.chars().count()<=160 &&
            !self.name.chars().any(char::is_control);
        let country = self.country.as_ref().is_some_and(|s| s.len()==2 && s.bytes().all(|b| b.is_ascii_uppercase()));
        let refs = self.category_id.is_none() && self.unit_id.is_none();
        let roles = !self.customer && !self.supplier;
        code && name && match kind {
            Kind::Company | Kind::Branch => country && roles && refs,
            Kind::Party => country && (self.customer || self.supplier) && refs,
            Kind::Category | Kind::Unit => self.country.is_none() && roles && refs,
            Kind::Product => self.country.is_none() && roles &&
                self.category_id.is_some_and(valid_id) && self.unit_id.is_some_and(valid_id),
        }
    }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Create { pub id:i64, pub fields:Fields }
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit { pub expected_revision:i64, pub fields:Fields }

#[cfg(test)]
mod tests {
    use super::*;
    fn base()->Fields { Fields{code:"ACME-01".into(),name:"Compañía".into(),active:true,country:Some("EC".into()),customer:false,supplier:false,category_id:None,unit_id:None} }
    #[test]fn roles_are_independent(){let mut f=base();assert!(!f.valid(Kind::Party));f.customer=true;assert!(f.valid(Kind::Party));f.supplier=true;assert!(f.valid(Kind::Party));assert!(!f.valid(Kind::Branch));}
    #[test]fn product_requires_both_refs(){let mut f=base();f.country=None;f.category_id=Some(1);assert!(!f.valid(Kind::Product));f.unit_id=Some(2);assert!(f.valid(Kind::Product));f.unit_id=Some(0);assert!(!f.valid(Kind::Product));}
    #[test]fn validation_and_ids(){let mut f=base();assert!(f.valid(Kind::Company));f.code="bad code".into();assert!(!f.valid(Kind::Company));f=base();f.name="bad\nname".into();assert!(!f.valid(Kind::Branch));assert!(!valid_id(MAX_SAFE_ID+1));assert!(!valid_id(0));assert_eq!(Kind::parse("sql"),None);}
}
