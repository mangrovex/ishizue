# Validación — Fase 1H

## Verificación experimental · 1 de enero de 2027

- **Rust y contratos.** Pasaron `cargo check --workspace --locked`, Clippy para todos los targets de `arum-integration`, las dos pruebas no ignoradas del worker, `validate-1h.py`, OpenAPI 3.1 formal y OpenSpec estricto. El lock existente resolvió Lapin 4.13.1. La aprobación del lock y de los digests de distribución queda en el gate 1K.
- **PostgreSQL.** Se aplicaron las migraciones en un clúster nuevo con los roles aprovisionados por separado. Pasaron las pruebas de persistencia, workflow e integración, incluida la escalación automática con actor de sistema, el rechazo de un evento fuera del ámbito, y la deduplicación de Inbox y del trabajo de webhook sintético. Una transacción de prueba comprobó la presencia de un evento en el outbox antes del rollback y la ausencia de ambas filas después.
- **Webhook de laboratorio.** En una copia privada, el método de envío usó un cliente de prueba que confiaba en un certificado efímero y conectaba a un receptor HTTPS en loopback. El receptor corroboró HMAC sobre los bytes exactos, la marca de tiempo y el identificador estable. El emisor clasificó 408, 429 y 500 como reintentos, 302 y 400 como terminales y 204 como éxito. No siguió la redirección. Las pruebas del código original rechazaron direcciones privadas y reservadas. La prueba HTTPS utilizó un cliente inyectado y no valida la configuración del destino público ni el control de egreso de un despliegue.

- **RabbitMQ 4.1.** Se usó un contenedor nuevo, un vhost dedicado y puertos loopback, con las colas quorum y la política de transferencia a DLQ del proyecto. Con el broker detenido, el worker salió y PostgreSQL conservó diez eventos pendientes. Tras el reinicio, un proxy de laboratorio suprimió una confirmación positiva del publicador. El worker salió dejando el primer lease activo. Cuando PostgreSQL venció ese lease de 60 segundos, un worker nuevo republicó el evento y quedaron todos los eventos del ámbito en estado `sent` con su Inbox. La fila recuperada registró más de un intento y la identidad de Inbox siguió siendo única.
- **DLQ y limpieza.** Un mensaje sintético inválido llegó a la DLQ real sin crear una fila Inbox. La entrega HTTPS permaneció deshabilitada en los workers del laboratorio. Se detuvieron PostgreSQL y los workers y se retiró el contenedor temporal. Los tres archivos Compose conservaron sus hashes.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `event-integration-engine` (1H) y aceptó los riesgos documentados. La aprobación autoriza sincronizar la especificación principal y archivar el cambio en OpenSpec.

El [gate 1K](../openspec/changes/verification-release-readiness/tasks.md) conserva los pendientes de liberación de 1H. Incluyen alta disponibilidad y carga representativa del broker, AMQPS y permisos del vhost objetivo, aceptación controlada del receptor HTTPS y del egreso, evaluación independiente de seguridad, revisión de dependencias y licencias, digests y revisión KAIROS. La aprobación se limita al alcance experimental.

## Evidencia histórica · 31 de diciembre de 2026

Ejecutado en entorno disponible: validate-1h.py (OK, checksum seis migraciones, validación schema de evento positivo/negativo, contratos heredados, sintaxis shell, TOML y YAML); npm run build (OK, TypeScript y Vite); Playwright Chromium (23/23, API/IdP simulados, dependencias instaladas previamente, no se tocó lock npm). Evidencia docs/evidence/playwright-1h.txt. No disponibles cargo, rustc, docker ni psql: no se ejecutó compilación Rust, migración SQL, tests de worker, RabbitMQ, HMAC en red, pruebas de crash, RLS real o prueba de SSRF. Las pruebas incorporadas constituyen intención verificable, no evidencia. Lapin 2.5.5 documentado como publicado; API y resolución de dependencias aún no probadas. No Cargo.lock inventado. Estado **experimental: pendiente validación backend e integración**, no producción.
