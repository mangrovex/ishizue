# Validación del MVP local de izu

Se construyó y probó en el laboratorio nuevo y privado `.readiness/izu-mvp.3jSSMgbW/`, con una copia del workspace, directorio de compilación nuevo y Rust 1.92.0 en macOS ARM64. Cargo usó el lock local y modo offline. Las pruebas del CLI usaron proyectos desechables y no necesitaron base de datos, broker ni registros de imágenes.

| Control | Resultado |
| --- | --- |
| Cargo y Clippy | Pasaron `cargo check --workspace --locked --offline`, el build del CLI y Clippy del CLI con `-D warnings`. |
| Compilador de metadatos | 11 pruebas pasaron. Dos pruebas que requieren PostgreSQL quedaron ignoradas. |
| Compatibilidad | Ayuda, versión y `izu plan modules/sales.core modules/sales.review` pasaron. La ruta administrativa rechazó un tenant ajeno al alcance sintético. |
| Autoría y diagnósticos | Generación atómica, colisión concurrente, ausencia de sobrescritura y diagnósticos para formato, ruta, rol de acción y dependencias. Los ejemplos de proyecto, lock, respuesta y error validaron contra los esquemas JSON v1. |
| Lock y paquete | Un cambio de orden del manifiesto produjo el mismo plan. Se rechazaron ciclos, diferencias de bytes bajo la misma versión, enlaces y archivos excluidos. Dos checkouts con el mismo contenido produjeron USTAR idénticos. |
| Ejemplo comunitario | `example.sales` pasó validación, planificación bloqueada y empaquetado. El SHA-256 del ejemplo fue `441a00c83c8ecc4139df7e0b888383bffc896c87f86f3df3af3a4e78519c0ade`. |
| Verificación acumulada de fuente | Pasaron la validación estática 2A y las 18 pruebas Python de operaciones. Las migraciones 0001–0009 y los tres Compose conservaron sus hashes. |
| CI alojada | Se configuró una matriz Linux ARM64 y x86-64 que construye el CLI y ejecuta el ejemplo sin servicios de release. Este incremento se validó localmente. La nueva matriz alojada queda por ejecutar. |

## Consumidores y lock

Los scripts `verify-1c.sh` e `integration-1k.sh` invocan el `plan` histórico. `ops/readiness.py` construye el paquete Cargo `arum-meta-cli` y la política de empaquetado de release consume el binario `izu`. RustRover trabaja sobre el workspace de la raíz y sus configuraciones compartidas no apuntan a una ruta nueva del CLI. El MVP conserva nombre de paquete, ruta y comando histórico.

Cargo actualizó el lock local al añadir al CLI las dependencias directas `arum-declarative`, `rustix`, `serde` y `sha2`, ya presentes en el workspace. El diff de Cargo.lock respecto a la referencia publicada se limita a esas cuatro relaciones. Ninguna versión resuelta cambió. SHA-256 del lock candidato: `e68a6e064e909db86aa1a4a8db6ea3cec11f3429e8cf445f3b7a760c1ea2cb0d`. La aprobación de 1K corresponde al lock publicado anterior. El lock del MVP queda para revisión antes de promover el nuevo candidato.

DHI y Jaeger siguen pendientes. El gate 1K y el cambio del CLI permanecen abiertos.

El usuario aprobó explícitamente el Cargo.lock del MVP con SHA-256 `e68a6e064e909db86aa1a4a8db6ea3cec11f3429e8cf445f3b7a760c1ea2cb0d` y autorizó su publicación en mangrovex/ishizue main. Esta aprobación no cierra 1K.

El MVP se publicó en main en el commit 301842bdb0b8e54fce3f6831b01511da70bde08a. La [CI alojada](https://github.com/mangrovex/ishizue/actions/runs/53223512256) pasó los jobs izu-local en Linux x86-64 (43 s) y ARM64 (42 s). La evidencia y el cierre de la tarea 2.6 se registraron localmente después del push. Los tres Compose conservaron sus hashes.

## Traslado a apps/izu

El commit local de traslado cambia el miembro del workspace a `apps/izu` y conserva byte por byte el manifiesto y las fuentes de la aplicación. El paquete sigue siendo `arum-meta-cli` y el binario `izu`. Los consumidores de scripts y CI siguen usando el nombre de paquete. En el checkout nuevo de `.readiness/izu-relocate.74tNqch3/` pasaron Cargo Check, pruebas del workspace, Clippy, build y la suite de CI del MVP ejecutada localmente. RustRover ejecutó `01-Cargo-Check` en ese checkout con el toolchain local y modo offline, con código 0. Cargo.lock y los tres Compose conservaron sus hashes. La matriz alojada para el traslado todavía no se ha ejecutado.

El traslado se publicó en main con el commit 188864750d4995eb7a1c7ba2e4539ee9ef719b75. La [matriz alojada del traslado](https://github.com/mangrovex/ishizue/actions/runs/53224344822) pasó en Linux x86-64 y ARM64. Se cerró la tarea 3.1 en OpenSpec local.

## Módulo empresarial comunitario y piloto CRM

Cargo metadata confirmó que `apps/izu/Cargo.toml` declara un objetivo `bin` llamado `izu` con entrada `apps/izu/src/main.rs`. Es un paquete ejecutable de Cargo dentro de un workspace. El manifiesto verifica la estructura actual del binario, pero no documenta qué comando creó el proyecto.

En el laboratorio nuevo `.readiness/izu-community.TmqVaYxA/` se empaquetó `crm.opportunity` con su dependencia abierta `sales.core` y se publicó el snapshot en el tenant sintético 1 de PostgreSQL 18. El gateway sirvió el descriptor al vendedor autorizado y rechazó la consulta cruzada. Pasaron `community_crm_metadata`, `crm_gateway` y `crm_lab` con el router real, OIDC sintético y roles de base de datos. La suite del CLI pasó. El plan de los fixtures históricos coincidió byte por byte con el binario anterior y sus archivos quedaron intactos. PostgreSQL se detuvo al finalizar. Se cerró la tarea 3.2; DHI y Jaeger quedan pendientes, el gate 1K sigue abierto y los Compose conservaron sus hashes.
