## Implementation
- [x] Typed DAG validation and separation-of-duty engine
- [x] Migration, operator CLI, instance, audit and guard 1F
- [x] Role inbox, SLA, API, OpenAPI
- [x] React process viewer and task queue
- [x] Test sources, ADR, governance docs
## Validation
- [x] TypeScript/Vite and 23 mock browser tests
- [x] JSON Schema, migration hash, structural REST/RLS declarations and shell checks
- [x] Cargo check, Rust engine, PostgreSQL RLS and concurrent transition tests
- [x] Local HTTPS IdP, real PKCE browser flow, PostgreSQL deadlines and separate approver
- [x] Formal OpenAPI 3.1 and strict OpenSpec validation
- [x] Experimental checks of current permissions, isolation, separation of duties, concurrent CAS and audit
- [x] Local inbox latency sample, npm advisory snapshot and frontend declared license inventory
- [x] Record approval for experimental closure and acceptance of residual risks

## Bandeja de tareas y aprobaciones
- [x] Añadir filtro de vencimiento paginado en API y persistencia sin modificar migraciones.
- [x] Añadir filtro, actualización y consulta autorizada del registro en el cliente.
- [x] Ejecutar pruebas de navegador y aislamiento, revocación y concurrencia en un laboratorio nuevo.

Release checks from 1G are tracked in [gate 1K](../../verification-release-readiness/tasks.md).
