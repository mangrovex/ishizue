# Arumbral Core 0.1.0 — Fase 1A (spike)
Prototipo original **no productivo**. No requiere dependencias externas de Cargo. Rust stable (edition 2021); versión exacta se registrará al ejecutar.
## Ejecutar localmente
1. Descomprimir y abrir esta carpeta raíz en RustRover o PyCharm con Codex.
2. Confirmar que `rustc --version` y `cargo --version` funcionan. Si no están instalados, usar el instalador oficial en https://rustup.rs/ y seguir su guía; no se instala automáticamente.
3. Desde terminal, ejecutar `bash scripts/verify.sh`. Genera Cargo.lock si hace falta y registra salida de pruebas.
4. Demo: `cargo run --offline -p arum-demo`.
5. Aportar resultados a Codex; corregir diagnósticos, revisar y probar antes de promover el spike.
El comando demo debería mostrar el modelo efectivo (incluye sales.review.note), una orden de USD 20.50 y tres contadores (1,1,1). Es expectativa, no salida observada.
## Organización
- crates/arum-registry: grafo, orden determinista, campos y extensiones.
- crates/arum-kernel: contexto fixture, autorización, dinero en centavos, cotización→pedido, simulación de auditoría/outbox e idempotencia.
- apps/arum-demo: CLI con datos sintéticos.
- phase0/: paquete base recuperado íntegro, incluyendo ADR y OpenSpec.
- [Especificación principal del kernel](../openspec/specs/kernel-spike/spec.md) y [cambio experimental archivado](../openspec/changes/archive/2027-01-01-kernel-spike/tasks.md).
- docs/: límites, trazabilidad y siguiente fase.
- scripts/verify.sh: comprobación de toolchain, fmt en modo check, test y demo; no instala nada.
## Estado
No hay Rust/Cargo ni PostgreSQL en el entorno de generación. El código y sus pruebas se entregan sin compilación comprobada. No activar producción, SaaS ni datos reales. Licencia y marca pendientes; publish=false. No hay UI, servidor, REST, archivo de metadatos ni base de datos.
