# Fase 1B: Persistence Engine
Estado: fuentes experimentales, sin ejecución Rust/DB. La aprobación de G1 y G2 requiere autoridades formales; no se presupone por esta solicitud. Se eligió PostgreSQL 17 para laboratorio y SQLx 0.8.6; Tokio en rama 1, Cargo.lock generado al resolver en el Mac. Es una elección candidata, no benchmark ni comprobación de compatibilidad. No Axum, React, OIDC ni mensajería real.
## Arquitectura
```mermaid
flowchart LR
  A[CLI / tests con identidad sintética] --> S[PgStore comandos]
  S --> U[Unit of Work privado]
  U --> M[Membership y rol desde BD]
  U --> Q[Consultas SQLx con bind + scope]
  Q --> P[(PostgreSQL RLS)]
  P --> T[quotation / sales_order]
  P --> O[audit / outbox / idempotency]
  D[Migrator separado] --> P
```
## Modelo y UoW
Scope tenant/company/actor positivo; memberships gobiernan rol y estado active. No tomar identidad de headers. UoW abre una Tx, establece tres GUC locales, lee membership y resuelve rol. El pool es privado. Cada consulta de dominio tiene predicados por scope. Al terminar se consume Tx con commit; error usa rollback por Drop o explícito en fault injection. Los GUC locales no sobreviven el cierre de Tx. No llamadas de red dentro de la Tx más allá de SQL.
Catálogo tenant/company sin grants runtime. Tablas comerciales usan PK/FK compuestas; id numérico puede repetirse en otra compañía. En vez de replicar un ORM dinámico, el adapter implementa puertos concretos. Dinero USD centavos (BIGINT con checked_mul), no NUMERIC multim moneda todavía.
## Comando approve
1. Membresía activa, rol Supervisor. Adquirir advisory lock transaccional hash de scope + ID; sólo serializa escritores que usan el adapter. Colisión hash puede serializar distintos comandos, no cambia autorización. Revisión CAS y constraints son segunda defensa.
2. Leer cotización autorizada (no SELECT FOR UPDATE para evitar política UPDATE que oculta estados aprobados).
3. Consultar replay por tenant/company/actor/key; validar ID y expected_revision; retornar pedido si coincide. Si key diferente y estado/revisión previos, conflicto. Scope e identidad comprobados antes de replay.
4. CAS pending→approved, insertar pedido con FK y unicidad scoped + total confirmado por policy. Insertar audit, event outbox y replay. Commit único. Fallo simulado después del pedido fuerza rollback.
5. Si dos cotizaciones diferentes usan la misma key concurrentemente, constraint de replay falla, se revierte la perdedora. Reintentos con mismo ID y key se serializan. Sin garantía exactly-once de transporte; no worker aún.
## RLS
RLS ENABLE/FORCE en seis tablas runtime; la membership ve solo actor, ambas dimensiones y active. Funciones SECURITY INVOKER sin privilegios elevados, nombres de tablas calificados, search_path restringido. Roles separados y permisos mínimos de tabla/columna. INSERT/UPDATE se restringen por roles y estados; app no tiene UPDATE/DELETE en audit/outbox/idempotency/order. Las políticas no sustituyen las invariantes de negocio: un atacante con credencial DB puede manipular GUC o saltar el flujo mediante SQL permitido. No conceder SQL arbitrario ni confiar en RLS ante una credencial comprometida. No usar superusuario, owner ni BYPASSRLS en runtime. pg_has_role y flags comprobados al conectar; en despliegue futuro verificar también ownership, grants, roles heredados, políticas y drift de todos los objetos.
RLS no soluciona inferencia por constraints/FK, acceso de admin, logs ni backups; probar contra elevaciones y no propagar errores SQL detallados. Membership puede revocarse durante operación: las políticas consultan membership por sentencia; serialización con revocaciones y sesiones OIDC se diseñará antes de producción.
## Migraciones, rollback y secretos
0001 crea esquema/tablas/grants; 0002 activa RLS/policies. Migraciones SQLx versionadas; el lab arranca sin tráfico antes de completarlas. No hay down scripts automáticos destructivos. En errores, detener aplicación, reparar hacia adelante o restaurar snapshot aprobado; no editar migraciones aplicadas. PostgreSQL docker admin es exclusivo de laboratorio. init solo se ejecuta con volumen vacío. .env no se guarda ni se publica. No se ejecutó rollback/restauración real; siguiente fase crea runbook y evidencia de backup.
## Referencias de diseño consultadas
- PostgreSQL RLS: https://www.postgresql.org/docs/17/ddl-rowsecurity.html
- FORCE RLS: https://www.postgresql.org/docs/17/sql-altertable.html
- SQLx: https://docs.rs/sqlx/0.8.6/sqlx/
Los documentos guían el diseño, no certifican esta implementación.
## Salida F1B
Cargo test y pruebas ignoradas de integración deben ejecutarse contra lab real con app role. Verificar manualmente catalog role/grants/ownership y RLS; revisar Cargo.lock, audit/deny/SBOM, resultados y riesgos; G2 requiere autorización independiente. Próxima fase F1C: manifiestos, SemVer, JSON/TOML y persistencia de snapshots/metadata con migraciones planificadas. 
