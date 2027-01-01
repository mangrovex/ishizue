Requisito | Código | evidencia
---|---|---
RBAC 12 permisos | arum-security + UoW | paridad schema/SQL estática; unitarios Rust pendientes
ABAC | approve_attributes/submit_owner + 0008 restrictive RLS | unitarios y DB lab pendientes
RLS admin | governance_scope, restriction y auditor | estática, pruebas negativas DB pendientes
Auditoría | capture_governance, ledger | código, atomicidad real pendiente
Secretos | secrets.rs y secret-files.py | scripts auxiliares validados; Rust pendiente
RustRover | .run y docs/RUSTROVER.md | XML sintaxis correcta; import pendiente
CI/CD | ci.yml | YAML estático, ejecución pendiente
Regresión | Playwright | 23 aprobadas mock
