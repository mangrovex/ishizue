#![forbid(unsafe_code)]
//! Dependency-free spike: deterministic module composition. Not production.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType { Text, Integer, Bool, MoneyMinor }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field { pub id: String, pub kind: FieldType, pub required: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model { pub id: String, pub fields: Vec<Field> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extension { pub model: String, pub field: Field }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub id: String,
    pub dependencies: Vec<String>,
    pub models: Vec<Model>,
    pub extensions: Vec<Extension>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub order: Vec<String>,
    models: BTreeMap<String, BTreeMap<String, Field>>,
}
impl Snapshot {
    pub fn model(&self, id: &str) -> Option<&BTreeMap<String, Field>> { self.models.get(id) }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidId(String), DuplicateModule(String), MissingDependency(String), Cycle,
    DuplicateModel(String), DuplicateField(String), MissingModel(String), UndeclaredDependency(String),
    InvalidRequiredExtension(String),
}
fn check_id(id: &str) -> Result<(), Error> {
    if id.is_empty() || id.len() > 128 || !id.split('.').all(|s| !s.is_empty() &&
        s.as_bytes()[0].is_ascii_lowercase() &&
        s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')) {
        return Err(Error::InvalidId(id.into()));
    }
    Ok(())
}
fn add_field(fields: &mut BTreeMap<String, Field>, f: &Field) -> Result<(), Error> {
    check_id(&f.id)?;
    if fields.contains_key(&f.id) { return Err(Error::DuplicateField(f.id.clone())); }
    fields.insert(f.id.clone(), f.clone());
    Ok(())
}
/// Pure compilation; caller only publishes on success. Lexicographic tie-break.
pub fn compile(modules: &[Module]) -> Result<Snapshot, Error> {
    let mut by_id = BTreeMap::new();
    for m in modules {
        check_id(&m.id)?;
        if by_id.insert(m.id.clone(), m).is_some() { return Err(Error::DuplicateModule(m.id.clone())); }
    }
    for m in modules {
        for d in &m.dependencies {
            if !by_id.contains_key(d) { return Err(Error::MissingDependency(d.clone())); }
        }
    }
    let mut done = BTreeSet::new();
    let mut order = Vec::new();
    let mut ancestors: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    let mut models: BTreeMap<String, BTreeMap<String, Field>> = BTreeMap::new();
    while order.len() < by_id.len() {
        let next = by_id.iter().find(|(id, m)| !done.contains(*id) &&
            m.dependencies.iter().all(|d| done.contains(d)));
        let (id, m) = next.ok_or(Error::Cycle)?;
        let mut deps = BTreeSet::new();
        for d in &m.dependencies {
            deps.insert(d.clone());
            if let Some(a) = ancestors.get(d) { deps.extend(a.iter().cloned()); }
        }
        for model in &m.models {
            check_id(&model.id)?;
            if models.contains_key(&model.id) { return Err(Error::DuplicateModel(model.id.clone())); }
            let mut fields = BTreeMap::new();
            for f in &model.fields { add_field(&mut fields, f)?; }
            models.insert(model.id.clone(), fields);
            owners.insert(model.id.clone(), id.clone());
        }
        for ext in &m.extensions {
            let owner = owners.get(&ext.model).ok_or_else(|| Error::MissingModel(ext.model.clone()))?;
            if owner != id && !deps.contains(owner) {
                return Err(Error::UndeclaredDependency(owner.clone()));
            }
            // Backfill/migration is outside this spike; reject instead of silently accepting.
            if ext.field.required { return Err(Error::InvalidRequiredExtension(ext.field.id.clone())); }
            add_field(models.get_mut(&ext.model).ok_or_else(|| Error::MissingModel(ext.model.clone()))?, &ext.field)?;
        }
        ancestors.insert(id.clone(), deps);
        done.insert(id.clone());
        order.push(id.clone());
    }
    Ok(Snapshot { order, models })
}

pub fn fixture_modules() -> Vec<Module> {
    vec![
        Module { id: "sales.core".into(), dependencies: vec![], models: vec![
            Model { id: "sales.quotation".into(), fields: vec![
                Field { id: "customer_ref".into(), kind: FieldType::Text, required: true },
            ] }
        ], extensions: vec![] },
        Module { id: "sales.review".into(), dependencies: vec!["sales.core".into()],
            models: vec![], extensions: vec![Extension { model: "sales.quotation".into(),
                field: Field { id: "sales.review.note".into(), kind: FieldType::Text, required: false } }] },
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn deterministic() {
        let a = fixture_modules(); let mut b = a.clone(); b.reverse();
        assert_eq!(compile(&a), compile(&b));
        let s = compile(&a).unwrap();
        assert!(s.model("sales.quotation").unwrap().contains_key("sales.review.note"));
        assert_eq!(a[0].models[0].fields.len(), 1);
    }
    #[test] fn missing_dependency() {
        let mut m = fixture_modules(); m[1].dependencies = vec!["missing".into()];
        assert!(matches!(compile(&m), Err(Error::MissingDependency(_))));
    }
    #[test] fn cycle() {
        let mut m = fixture_modules(); m[0].dependencies.push("sales.review".into());
        assert_eq!(compile(&m), Err(Error::Cycle));
    }
    #[test] fn collision_does_not_change_previous_snapshot() {
        let mut m = fixture_modules(); let active = compile(&m).unwrap();
        m[1].extensions[0].field.id = "customer_ref".into();
        assert!(matches!(compile(&m), Err(Error::DuplicateField(_))));
        assert!(active.model("sales.quotation").unwrap().contains_key("sales.review.note"));
    }
    #[test] fn undeclared_owner() {
        let mut m = fixture_modules(); m[1].dependencies.clear();
        assert!(matches!(compile(&m), Err(Error::UndeclaredDependency(_))));
    }
    #[test] fn required_extension_needs_migration() {
        let mut m = fixture_modules(); m[1].extensions[0].field.required = true;
        assert!(matches!(compile(&m), Err(Error::InvalidRequiredExtension(_))));
    }
}
