# Trazabilidad 1H
Requisito | Código | Evidencia
---|---|---
Outbox UoW | 0007 triggers | estática, rollback real pendiente
Inbox + dedup | store.rs receive | prueba ignorada laboratorio pendiente
Retry y DLQ | store.rs + main.rs topology | script smoke-rabbit-1h, fallo/DLQ pendiente
Webhook HMAC | webhook.rs | unit tests definidos, no ejecutados
RLS worker | 0007 + Store::open | estática, test DB pendiente
SLA automática y SoD | workflow lib + Store::escalate | fixture/schema y test DB pendiente
Regresión UI | apps/arum-web | 23 Playwright mock aprobados
