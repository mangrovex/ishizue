# Diseño del cambio
Estado DRAFT. Consulta [documento maestro](../../../DOCUMENTO_MAESTRO.md), [ADR](../../../adr/INDEX.md), [arquitectura](../../../architecture/README.md), [API](../../../contracts/api.md).
## Decisiones
ADR-001–012 propuestas. Monolito modular y adapter SQLx; OIDC externo; context scoped, policy y RLS; registry de snapshot, model metadata, AST vistas y patches; comandos transaccionales y outbox. Sin ejecución arbitraria. Original, no fork.
## Cambio de estado / rollback
Modificación de metadata se planifica offline, valida DAG/schema/referencias y obtiene hash; migraciones versionadas revisadas, ensayo y backup. Falla en preflight no cambia registro activo. Si DDL no permite rollback seguro, marcar despliegue fallido sin activar y aplicar plan forward-fix/restore aprobado. En activación orquestada, impedir escritores incompatibles y publicar generación solo al terminar preflight/migration/verification. No eliminar campos físicamente al desactivar. 
## Contratos
Identidad: subject+issuer, tenant derivado, company scope de memberships. REST /api/v1, problem+json, idempotencia scoped, CAS. Money decimal strings y NUMERIC. Filtros AST acotados; no SQL/eval. Audit/outbox commit con acción. Los diagramas no certifican implementación.
## Prueba
Datos sintéticos: tenants TA/TB, companies A1/A2 y B1/B2; vendedor V y supervisor S de A1; comprador X ligado a A1. Cotización Q con qty=2, unit_price=10.25 USD. Pruebas positivas, negativas, concurrency, no context, pool reuse, restart/restore, malformed metadata, XSS. Registrar cada ejecución con build, entorno, datos, resultado y evidencia. 
## Pendientes bloqueantes G2
Licencia/estrategia comercial, autenticación browser (BFF/cookie), RLS test spike con app role, plan schema evolution y topología aislamiento, capacidad, dependencias exactas y versión OpenSpec; aprobación del scope.
