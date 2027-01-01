# Fase 1A — Kernel spike
Fecha de trabajo: 31/12/2026. G0 listo para revisión; G1/G2 no aprobados, G4 No-Go. Se interpreta «continúa» como autorización de avance experimental, no de construcción productiva. Arumbral nombre provisional; licencia no seleccionada.
## Hipótesis
1. Un registro original puede construir metamodelos efectivos deterministas sin traducir las clases de Odoo/Axelor.
2. La extensión es declarativa en memoria (descriptores Rust, todavía no parser TOML/JSON/YAML); orden topológico, identificadores y colisiones verificables.
3. La lógica de aprobación puede hacer cumplir scope, transición, importe exacto y replay sin acceso a una base de datos.
## Límites y diferencias respecto a F0
- Implementación std-only intencional: separa incertidumbre de diseño de dependencias. Se posponen Serde, Axum, SQLx.
- IDs sintéticos numéricos (tenant, company, record), no UUID; amounts en centavos solo USD, no generalización de moneda. Error de overflow explícito.
- Contexto sintético con actor fijo: no autenticación OIDC, no RBAC/ABAC productivo ni RLS. Scope de todas las entidades registrado. No políticas por campo ni visibilidad de metadatos por usuario.
- Registry usa BTreeMap/Set y comparación de snapshots, no hash canónico, versiones SemVer, firmas, parser, migraciones, activación atómica entre procesos ni hot reload. Campo obligatorio añadido rechazado por ausencia de backfill.
- Store clonado para simular atomicidad con fallo antes del commit; sin persistencia durable o concurrencia. Clave de idempotencia incluye scope, actor, operación implícita approve y key; compara ID y revision, no hash general.
- Solo transición Draft→Pending→Approved; no rechazo/cancelación, líneas relacionales, validación de contactos, stock, contabilidad. No vista React, validator genérico ni registro de acciones. La demo no cumple F0 completa.
## Evolución F1B propuesta
1. Medir compilación y T-spike; registrar ADR y limitaciones; aprobar G1 y G2 o alcance de un segundo experimento explícito.
2. Adaptadores PostgreSQL con tablas org_membership, quotations, orders, audit, outbox, idempotency; constraints y FKs compuestos por tenant/company; roles migración/app separados, RLS FORCE y contexto de cada transacción. Probar reutilización de pool y accesos directos. No basarse en el Store en memoria como autoridad.
3. Serde + JSON Schema, manifiesto TOML con SemVer, canonicalización, migraciones y publicación de snapshot. Probar orden y colisiones en archivo.
4. Axum + IdP OIDC y APIs versionadas; ACL por campo/registro/acción. React AST + parches semánticos; probar XSS y permisos en servidor. 
5. Transacciones reales con CAS, dedup, outbox, restore y E2E. Solo completar requisitos después de evidencia de aceptación.
## Rollback
Descartar el directorio del spike: no migraciones, persistencia ni recursos remotos. Preservar phase0; cualquier decisión nueva se propone por ADR. 
