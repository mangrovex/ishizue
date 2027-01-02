mod files;

use arum_metadata::registry::{self, Package};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use files::{publish_directory, publish_file, read, write_archive};

pub const USAGE: &str = "Uso: izu <comando>
  init <dir>
  module new <id> [<dir>]
  module validate [--project <dir>] [--json]
  module plan [--project <dir>] [--write-lock | --locked] [--json]
  module pack <id> --locked --out <archivo.tar> [--project <dir>] [--json]
  plan <module-dir>...
Laboratorio: active <tenant>, publish <tenant> <revisión> <module-dir>...,
             rollback <tenant> <revisión> <generación>";

const FORMAT: u32 = 1;
const LICENSE: &str = include_str!("../../../LICENSE");

type Result<T> = std::result::Result<T, Diagnostic>;
type Assets = BTreeMap<String, Vec<u8>>;

#[derive(Debug, Serialize)]
struct Diagnostic {
    code: &'static str,
    location: String,
    message: &'static str,
}

fn issue(code: &'static str, location: impl Into<String>, message: &'static str) -> Diagnostic {
    Diagnostic {
        code,
        location: location.into(),
        message,
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    schema_version: u32,
    modules: Vec<PathBuf>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct LockedModule {
    version: String,
    digest: String,
    dependencies: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Lock {
    schema_version: u32,
    framework: String,
    order: Vec<String>,
    modules: BTreeMap<String, LockedModule>,
}

struct Module {
    package: Package,
    assets: Assets,
}

struct Composition {
    modules: BTreeMap<String, Module>,
    lock: Lock,
}

fn framework() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("Cargo package version is SemVer")
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

fn valid_id(id: &str) -> bool {
    id.len() <= 120
        && id.split('.').all(|part| {
            part.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        })
}

fn encode(value: &impl Serialize) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).expect("local contracts serialize to JSON");
    bytes.push(b'\n');
    bytes
}

fn read_json<T: for<'a> Deserialize<'a>>(path: &Path, location: &str) -> Result<T> {
    serde_json::from_slice(&read(path, location)?).map_err(|_| {
        issue(
            "INVALID_JSON",
            location,
            "El archivo no cumple el contrato JSON.",
        )
    })
}

fn init(dest: &Path) -> Result<Value> {
    publish_directory(dest, |stage| {
        fs::create_dir(stage.join("modules")).and_then(|()| {
            fs::write(
                stage.join("izu.json"),
                encode(&Project {
                    schema_version: FORMAT,
                    modules: Vec::new(),
                }),
            )
        })
    })?;
    Ok(json!({"created": "project"}))
}

fn module_new(id: &str, dest: &Path) -> Result<Value> {
    if !valid_id(id) {
        return Err(issue(
            "MODULE_ID",
            "module",
            "Identificador de módulo inválido.",
        ));
    }
    publish_directory(dest, |stage| {
        let manifest = format!("id = \"{id}\"\nversion = \"0.1.0\"\nkernel = \"={}\"\nschema_version = 1\n\n[dependencies]\n", framework());
        fs::write(stage.join("module.toml"), manifest)?;
        fs::write(
            stage.join("models.json"),
            encode(&json!({
                "schema_version": 1,
                "models": [{"id": format!("{id}.record"), "fields": [{"id": "name", "kind": "text"}]}]
            })),
        )?;
        fs::write(stage.join("LICENSE"), LICENSE)?;
        fs::write(
            stage.join("NOTICE"),
            "No se declaran componentes de terceros en este módulo de ejemplo.\n",
        )
    })?;
    Ok(json!({"created": "module", "id": id}))
}

fn registry_error(error: registry::Error) -> Diagnostic {
    use registry::Error::*;
    let (code, message) = match error {
        UnsupportedFormat => (
            "MODULE_VERSION",
            "Versión de esquema de módulo incompatible.",
        ),
        IncompatibleKernel(_) => (
            "FRAMEWORK_VERSION",
            "El módulo requiere otra versión del framework.",
        ),
        MissingDependency(_) | VersionMismatch(_) | UndeclaredDependency(_) => (
            "DEPENDENCY",
            "La dependencia falta, es incompatible o no está declarada.",
        ),
        Cycle => ("DEPENDENCY_CYCLE", "El grafo de módulos contiene un ciclo."),
        _ => (
            "MODULE_INVALID",
            "El módulo no cumple el contrato de metadatos.",
        ),
    };
    issue(code, "module.toml / models.json", message)
}

fn compose(root: &Path) -> Result<Composition> {
    let project: Project = read_json(&root.join("izu.json"), "izu.json")?;
    if project.schema_version != FORMAT {
        return Err(issue(
            "PROJECT_VERSION",
            "izu.json",
            "Versión de proyecto incompatible.",
        ));
    }
    if project.modules.is_empty() || project.modules.len() > 64 {
        return Err(issue(
            "MODULE_COUNT",
            "izu.json.modules",
            "Declare entre uno y 64 módulos.",
        ));
    }
    let mut modules = BTreeMap::new();
    let mut packages = Vec::new();
    for (index, relative) in project.modules.iter().enumerate() {
        let location = format!("izu.json.modules[{index}]");
        let path = files::module_path(root, relative, &location)?;
        let module = load_module(&path, &location)?;
        packages.push(module.package.clone());
        if modules
            .insert(module.package.manifest.id.clone(), module)
            .is_some()
        {
            return Err(issue(
                "DUPLICATE_MODULE",
                location,
                "El identificador de módulo está repetido.",
            ));
        }
    }
    let kernel = framework();
    let snapshot = registry::compile(&packages, &kernel).map_err(registry_error)?;
    let records = modules
        .iter()
        .map(|(id, module)| {
            let manifest = &module.package.manifest;
            let dependencies = manifest
                .dependencies
                .keys()
                .map(|dep| {
                    (
                        dep.clone(),
                        modules[dep].package.manifest.version.to_string(),
                    )
                })
                .collect();
            (
                id.clone(),
                LockedModule {
                    version: manifest.version.to_string(),
                    digest: digest(&encode(&inventory(&module.assets))),
                    dependencies,
                },
            )
        })
        .collect();
    Ok(Composition {
        modules,
        lock: Lock {
            schema_version: FORMAT,
            framework: kernel.to_string(),
            order: snapshot.order,
            modules: records,
        },
    })
}

fn load_module(path: &Path, location: &str) -> Result<Module> {
    let assets = files::assets(path, location)?;
    let text = |name: &str| -> Result<&str> {
        std::str::from_utf8(&assets[name])
            .map_err(|_| issue("INVALID_TEXT", name, "Se requiere UTF-8."))
    };
    let package = registry::parse(text("module.toml")?, text("models.json")?)
        .map_err(|_| issue("DESCRIPTOR", location, "Manifiesto o modelo inválido."))?;
    if let Some(app) = assets.get("application.json") {
        let diagnostic = || {
            issue(
                "APPLICATION_CONTRACT",
                "application.json",
                "El catálogo contiene un modelo, vista, acción o rol inválido.",
            )
        };
        let value = serde_json::from_slice(app).map_err(|_| diagnostic())?;
        arum_declarative::Catalog::parse(value).map_err(|_| diagnostic())?;
    }
    if text("LICENSE")?
        .lines()
        .next()
        .is_none_or(|line| line.trim() != "MIT License")
    {
        return Err(issue(
            "MODULE_LICENSE",
            "LICENSE",
            "El catálogo local v1 requiere licencia MIT.",
        ));
    }
    if text("NOTICE")?.trim().is_empty() {
        return Err(issue(
            "MODULE_NOTICE",
            "NOTICE",
            "Se requiere un aviso de distribución.",
        ));
    }
    Ok(Module { package, assets })
}

fn inventory(assets: &Assets) -> BTreeMap<&str, String> {
    assets
        .iter()
        .map(|(name, contents)| (name.as_str(), digest(contents)))
        .collect()
}

fn locked(root: &Path, expected: &Lock) -> Result<()> {
    let current: Lock = read_json(&root.join("izu.lock"), "izu.lock")?;
    if current.schema_version != FORMAT {
        return Err(issue(
            "LOCK_VERSION",
            "izu.lock",
            "Versión de lock incompatible.",
        ));
    }
    if current != *expected {
        return Err(issue(
            "LOCK_MISMATCH",
            "izu.lock",
            "El lock no coincide con la composición local.",
        ));
    }
    Ok(())
}

fn pack(root: &Path, composition: &Composition, id: &str, output: &Path) -> Result<Value> {
    locked(root, &composition.lock)?;
    let module = composition.modules.get(id).ok_or_else(|| {
        issue(
            "MODULE_NOT_FOUND",
            "module",
            "El módulo no figura en el plan.",
        )
    })?;
    let inventory = encode(&json!({
        "schema_version": FORMAT, "module": id, "license": "MIT",
        "framework": composition.lock.framework,
        "record": composition.lock.modules[id], "files": inventory(&module.assets),
    }));
    let archive = write_archive(&module.assets, &inventory);
    publish_file(output, &archive, false)?;
    Ok(json!({"module": id, "digest": digest(&archive)}))
}

#[derive(Default)]
struct Options {
    project: Option<PathBuf>,
    out: Option<PathBuf>,
    locked: bool,
    write_lock: bool,
    json: bool,
    positional: Vec<String>,
}

fn usage_error() -> Diagnostic {
    issue(
        "USAGE",
        "command",
        "Argumentos inválidos. Consulte izu --help.",
    )
}

fn options(args: &[String]) -> Result<Options> {
    let mut result = Options::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--project" if result.project.is_none() => {
                result.project = Some(option_path(args.next())?)
            }
            "--out" if result.out.is_none() => result.out = Some(option_path(args.next())?),
            "--locked" if !result.locked => result.locked = true,
            "--write-lock" if !result.write_lock => result.write_lock = true,
            "--json" if !result.json => result.json = true,
            flag if flag.starts_with('-') => return Err(usage_error()),
            _ => result.positional.push(arg.clone()),
        }
    }
    Ok(result)
}

fn option_path(arg: Option<&String>) -> Result<PathBuf> {
    arg.filter(|v| !v.is_empty() && !v.starts_with('-'))
        .map(PathBuf::from)
        .ok_or_else(usage_error)
}

fn run(args: &[String]) -> Result<Value> {
    match args {
        [command, dest] if command == "init" && !dest.starts_with('-') => init(Path::new(dest)),
        [command, sub, id, rest @ ..]
            if command == "module"
                && sub == "new"
                && rest.len() <= 1
                && rest.first().is_none_or(|dest| !dest.starts_with('-')) =>
        {
            let default = Path::new("modules").join(id);
            let dest = rest.first().map_or(default.as_path(), Path::new);
            module_new(id, dest)
        }
        [command, sub, rest @ ..] if command == "module" => {
            let args = options(rest)?;
            let root = args.project.as_deref().unwrap_or_else(|| Path::new("."));
            let plain = args.positional.is_empty() && args.out.is_none();
            match sub.as_str() {
                "validate" if plain && !args.locked && !args.write_lock => {
                    let composition = compose(root)?;
                    Ok(json!({"modules": composition.lock.order}))
                }
                "plan" if plain && !(args.locked && args.write_lock) => {
                    let composition = compose(root)?;
                    if args.locked {
                        locked(root, &composition.lock)?;
                    }
                    let bytes = encode(&composition.lock);
                    if bytes.len() as u64 > files::LIMIT {
                        return Err(issue(
                            "LOCK_SIZE",
                            "izu.lock",
                            "El lock supera el límite de 256 KiB.",
                        ));
                    }
                    if args.write_lock {
                        publish_file(&root.join("izu.lock"), &bytes, true)?;
                    }
                    Ok(json!({"digest": digest(&bytes), "lock": composition.lock}))
                }
                "pack" if args.locked && !args.write_lock => {
                    let ([id], Some(output)) = (args.positional.as_slice(), args.out.as_deref())
                    else {
                        return Err(usage_error());
                    };
                    pack(root, &compose(root)?, id, output)
                }
                _ => Err(usage_error()),
            }
        }
        _ => Err(usage_error()),
    }
}

pub fn dispatch(args: &[String]) -> std::result::Result<(), String> {
    let json_mode = args.iter().any(|arg| arg == "--json");
    match run(args) {
        Ok(result) => {
            let report = if json_mode {
                json!({"schema_version": FORMAT, "ok": true, "result": result})
            } else {
                result
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&report).expect("report serializes")
            );
            Ok(())
        }
        Err(error) if json_mode => {
            Err(json!({"schema_version": FORMAT, "ok": false, "diagnostic": error}).to_string())
        }
        Err(error) => Err(format!(
            "{} [{}]: {}",
            error.code, error.location, error.message
        )),
    }
}
