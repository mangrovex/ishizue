- [x] RBAC/ABAC, threat model, code and permission UoW
- [x] 0008 RLS/ledger/roles, operator CLI
- [x] Secret env/file, RustRover guide and configurations
- [x] Negative tests and CI gates
- [x] Available static checks
- [x] Compile with the existing Cargo.lock, run Clippy and Rust security tests, and verify PostgreSQL with distinct roles
- [x] Verify separation of duties after a role change, rollback of domain and restriction audit, and serialized governor overlay revocation
- [x] Verify backend, RabbitMQ recovery, isolated restore and OTLP regressions
- [x] Verify secret sources, audit CLI scope and synthetic database credential rotation
- [x] Run strict OpenSpec, formal OpenAPI and local CI lint
- [x] Record human approval of experimental closure and acceptance of residual risks

Release checks from 1J are tracked in [gate 1K](../../verification-release-readiness/tasks.md).
