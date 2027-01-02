# izu local

El ejemplo representa solicitudes comerciales sin datos externos. Ejecutar con Rust 1.92.0 desde la raíz del workspace. El CLI local está dirigido a macOS y Linux.

```sh
cargo build --locked --offline -p arum-meta-cli
work=$(mktemp -d)
cp -R examples/izu-sales "$work/project"
target/debug/izu module validate --project "$work/project" --json
target/debug/izu module plan --project "$work/project" --write-lock
target/debug/izu module plan --project "$work/project" --locked
target/debug/izu module pack example.sales --project "$work/project" --locked --out "$work/sales.tar"
tar -tf "$work/sales.tar"
```

Para iniciar otro proyecto, ejecutar `izu init <directorio-nuevo>`. Allí, `izu module new ventas.piloto` genera `modules/ventas.piloto`. Añadir esa ruta relativa al arreglo `modules` de `izu.json`. La selección explícita permite inspeccionar qué módulos forman parte del proyecto. El empaquetado comprueba toda la composición bloqueada y emite un paquete USTAR para el módulo seleccionado. Los archivos admitidos son `module.toml`, `models.json`, `LICENSE`, `NOTICE` y, opcionalmente, `application.json` con el catálogo declarativo vigente.

Las interfaces JSON v1 se describen en [contracts/izu/v1](../../contracts/izu/v1/). Una ejecución exitosa con `--json` escribe el resultado en stdout. Los errores escriben el diagnóstico JSON en stderr y devuelven un código distinto de cero. `--write-lock` actualiza `izu.lock` expresamente. `--locked` comprueba ese archivo sin actualizarlo. Conserva el lock con los manifiestos de tu proyecto. El directorio de destino de un proyecto, un módulo o un paquete debe estar libre.

El comando histórico `izu plan <module-dir>...` conserva su salida. `active`, `publish` y `rollback` siguen reservados al laboratorio sintético.
