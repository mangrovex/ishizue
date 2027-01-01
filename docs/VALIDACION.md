# Evidencia
Entorno: no hay cargo, rustc, docker ni psql en PATH. No se ejecutó Rust, Docker, PostgreSQL ni CLI OpenSpec. Fuente revisada estáticamente; se valida TOML, bash -n y ZIP, sin inferir compilación. fmt y clippy pueden reportar trabajo pendiente; el código no se ha formateado con rustfmt.

Resultados observados: miembros Cargo y dependencias path existentes; TOML/JSON parseados; 53 archivos F0 intactos byte a byte; 10 declaraciones #[test]; bash -n OK; validador documental F0 OK; verify.sh exit 2 (falta rustc). No hay resultado de compilación o de tests. 

## Cierre técnico de Fase 1A · 1 de enero de 2027

En el workspace acumulado se ejecutó `cargo test --workspace --offline --locked` con un directorio de compilación nuevo y Rust/Cargo 1.92.0. Pasaron 39 pruebas, incluidas las 10 del kernel y registry. Las 20 pruebas ignoradas del workspace se ejecutan por separado con sus prerrequisitos. La demo mostró `sales.review.note`, pedido 7 por USD 20.50 y contadores `(1, 1, 1)`. Clippy pasó con `-D warnings`. `cargo fmt --all -- --check` devolvió 1 por diferencias de formato. La tarea del spike pide evaluar el formato y registrar el resultado.

La revisión del alcance confirmó que la demo usa solo los crates locales `arum-kernel` y `arum-registry`, con actores sintéticos y almacenamiento en memoria. Los escenarios cubren alcance, roles, replay y reversión simulada. El workspace declara `publish = false` y este cierre técnico conserva pendiente la decisión de licencia del producto y sus gates. La salida y las versiones quedan en `.readiness/close-kernel.jkxxsmmf/`.
