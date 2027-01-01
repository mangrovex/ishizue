# Tasks
## Engineering
- [x] Crear dominio Rust y validaciones de tipo/código/ID.
- [x] Añadir 0009, FK, RLS, revisión y ledger.
- [x] Implementar PgStore y REST/OpenAPI con permisos existentes.
- [x] Añadir perfiles piloto, HTTP examples, ADR y Mermaid.
- [x] Integrar unit tests Rust, lab tests, API fixture y checks estáticos.
- [x] Actualizar gate 1K y configs RustRover.
## Verification
- [x] Verificar la resolución bloqueada de Cargo y los checksums de Cargo.lock.
- [x] Compilar workspace, cargo test y Clippy.
- [x] Ejecutar integración 2A con PostgreSQL desechable, roles, aislamiento, rollback y fixture OIDC de API.
- [x] Restaurar PostgreSQL en otra base desechable y comparar datos y políticas RLS de fundación y CRM.
- [x] Verificar la autorización de la API de fundación y las revisiones obsoletas con un IdP HTTPS local y PostgreSQL real.
- [x] Registrar la aprobación del cierre experimental y la aceptación de los riesgos documentados.

La [evidencia de 2A](../../../../docs/VALIDACION_2A.md) registra las verificaciones del alcance experimental. La CI alojada, el IdP objetivo, los digests, la revisión integral de seguridad y licencias y la aprobación de liberación siguen en el [gate 1K](../../verification-release-readiness/tasks.md).
