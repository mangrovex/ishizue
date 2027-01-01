# Event & Integration Engine (1H)
## Por qué
Los procesos 1G dejan eventos dentro de la base pero no poseen transporte fiable ni actuación automática ante SLA vencido.
## Qué cambia
- Outbox transaccional para ventas y workflow, publicación AMQP con confirmación y routing por ámbito.
- Inbox deduplicada e integridad comparada con el evento confirmado en PostgreSQL.
- Reintentos y leases con fencing, DLQ de broker y estados dead persistentes.
- Un webhook saliente opcional por configuración de worker, HTTPS + HMAC.
- Escalación opt-in de workflow, actor system, sin efecto ERP ni aprobación.
## Alcance
MUST: aislamiento, atomicidad, idempotencia, contratos, seguridad, pruebas. SHOULD: métricas y runbook. Fuera de alcance: consumidores externos, inbound HTTP, catálogo multi-destino, replay administrativo, entrega exactamente una vez, backfill, alta disponibilidad, compatibilidad de migración de definiciones. KAIROS G1/G2/G3 pendientes de evidencia; sin producción.
