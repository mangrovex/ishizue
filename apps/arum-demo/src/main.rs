#![forbid(unsafe_code)]
use arum_kernel::{synthetic_context, Scope, Store};
use arum_registry::{compile, fixture_modules};
fn run() -> Result<(), String> {
    let registry = compile(&fixture_modules()).map_err(|e| format!("{e:?}"))?;
    let fields = registry.model("sales.quotation").ok_or("missing model")?;
    println!("Registry: {:?}", registry.order);
    println!("Effective fields: {:?}", fields.keys().collect::<Vec<_>>());
    let scope = Scope { tenant: 1, company: 1 };
    let seller = synthetic_context(1, scope).map_err(|e| format!("{e:?}"))?;
    let supervisor = synthetic_context(2, scope).map_err(|e| format!("{e:?}"))?;
    let mut store = Store::default();
    store.create(&seller, 7, 2, 1025).map_err(|e| format!("{e:?}"))?;
    store.submit(&seller, 7, 0).map_err(|e| format!("{e:?}"))?;
    let order = store.approve(&supervisor, 7, 1, "demo-key").map_err(|e| format!("{e:?}"))?;
    println!("Order {}: USD {}.{:02}", order.id, order.total_minor / 100, order.total_minor % 100);
    println!("Scoped counts (orders, audit, events): {:?}", store.counts(&supervisor));
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("Demo error: {e}"); std::process::ExitCode::FAILURE }
    }
}
