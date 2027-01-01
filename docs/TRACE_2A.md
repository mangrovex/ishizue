# Trazabilidad 2A
| Requisito | Implementación | Evidencia |
|---|---|---|
| BF-01 empresa/sucursal | Kind::Company/Branch, 0009 | estática; lab pendiente |
| BF-02 clientes/proveedores | Kind::Party y roles independientes | validación Rust y lab pendientes |
| BF-03 categorías/unidades/productos | FK compuesta, validación dominio | lab pendiente |
| BF-04 referencia país | country_profile + JSON EC/US | paridad estática |
| BF-05 acceso multiempresa | UoW, RLS FORCE, roles, deny overlay | SQL fuente, lab pendiente |
| BF-06 revisión y auditoría | expected_revision, trigger, ledger | lab pendiente |
| BF-07 API | Axum + OpenAPI, HTTP examples | contrato estático; OIDC fixture pendiente |
| BF-08 release | runner 1K actualizado, restore abarca maestros | source actual; demás pendientes |
| BF-09 IDE | 12 configuraciones .run | XML; importación real pendiente |
