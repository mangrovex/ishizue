# Validación 2A

## Ejecución local del 1 de enero de 2027

- OpenSpec validó en modo estricto `business-foundation-engine` y `verification-release-readiness`. El perfil `source` pasó la validación estática, las pruebas Python del gate y la generación del SBOM npm desde el lock. La validación estática incluyó los hashes de las migraciones y el XML de las configuraciones de RustRover.
- Con Cargo 1.92.0 y un directorio de compilación nuevo, pasaron `cargo check --workspace --locked`, `cargo test --workspace --locked` y Clippy sobre todos los targets del workspace con `--locked -- -D warnings`. La ejecución de pruebas del workspace pasó 39 pruebas y dejó 17 ignoradas. La primera ejecución reutilizó un directorio de compilación y falló en diez pruebas de fixtures de metadatos. La ejecución limpia pasó esas pruebas.
- En un clúster desechable de PostgreSQL 18.4 en loopback se ejecutaron las migraciones 0001–0009 y la prueba `foundation_lab` con logins reales. Pasaron las comprobaciones de aislamiento por tenant y empresa, referencias, denegaciones, revisión optimista y reversión del evento de auditoría. También pasó `foundation_gateway_authorization` con el router y el fixture OIDC sintético.
- En ese mismo clúster se restauró un respaldo en una base nueva. Coincidieron los recuentos de las diez tablas comprobadas y la lista de tablas con FORCE RLS, incluidas las verificaciones de datos maestros y ledger. Esta prueba se ejecutó directamente con herramientas PostgreSQL.
- Los resultados de esta sesión se conservan en `.readiness/`, con acceso privado. Los resultados previos de `docs/evidence/` se conservan como evidencia histórica.

## Gate de liberación pendiente

Quedan pendientes la revisión de Cargo.lock y de los digests, el perfil integral de Compose con imágenes revisadas, las pruebas del broker y observabilidad, los controles de cadena de suministro y licencias, la ejecución desde RustRover, el E2E con IdP real y la aprobación KAIROS. El laboratorio Compose existente se preservó. El gate 1K sigue abierto.


## Revisión de cierre experimental

- En una nueva instancia PostgreSQL en loopback pasaron `foundation_lab` y `crm_lab`, además de las tres pruebas del gateway con fixtures OIDC. Una restauración a una base nueva conservó los recuentos de 11 tablas, entre ellas las de fundación y CRM, y los indicadores RLS por tabla.
- Se confirmó la resolución bloqueada y la coincidencia de los 357 paquetes de crates.io con los checksums de Cargo.lock en el [gate 1K](VALIDACION_1K.md). OpenAPI 3.1 y los dos cambios activos pasaron la validación formal. La ejecución de RustRover registrada corresponde a 1K; las configuraciones específicas de 2A tienen evidencia estática.
- En un segundo laboratorio, Chromium autenticó al vendedor y al supervisor mediante Authorization Code y PKCE con un IdP HTTPS local. La API denegó la creación al vendedor, permitió al supervisor crear y revisar el maestro y devolvió HTTP 409 al repetir la revisión anterior. El gateway usó una copia privada con confianza TLS efímera y un puerto local. El mismo laboratorio confirmó el [flujo CRM a Ventas](CRM_OPPORTUNITY_QUOTATION.md#verificación-con-un-idp-https-local).
## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `business-foundation-engine` (2A) y aceptó los riesgos documentados. La aprobación autoriza sincronizar la especificación principal y archivar este cambio antes de CRM. Los perfiles de país siguen siendo pilotos técnicos. La aceptación con el IdP objetivo, la revisión de seguridad y licencias y las verificaciones de liberación siguen en el [gate 1K](../openspec/changes/verification-release-readiness/tasks.md).
