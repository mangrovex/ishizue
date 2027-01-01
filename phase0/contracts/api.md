# Contract sketch — v1 (not implemented)
| Method | Endpoint | Semantics |
|---|---|---|
| GET | /api/v1/metadata/models/{model} | Effective schema filtered to allowed fields, generation/ETag |
| GET | /api/v1/metadata/views/{view} | Compiled AST filtered by policy |
| GET | /api/v1/partners?cursor=... | Scoped list, opaque cursor, limit 1–100 |
| POST | /api/v1/quotations | Draft with customer_id, currency, lines (qty, unit_price decimal strings), allowed custom fields |
| POST | /api/v1/quotations/{id}/submit | expected_revision, Idempotency-Key |
| POST | /api/v1/quotations/{id}/approve | expected_revision, Idempotency-Key; atomic order + audit + outbox |
| POST | /api/v1/quotations/{id}/reject | expected_revision, reason, Idempotency-Key |
| GET | /api/v1/orders/{id} | Scoped read |
Company selection header is a requested scope, checked against authoritative membership. No tenant chosen from untrusted header. Tenant derived from validated identity organization mapping. All ID references must share permitted scope. Error: application/problem+json, type/title/status/detail/instance/code/correlation_id; do not expose hidden records. Decimal strings exact, no client total accepted. HTTP 201 create, 200 transition/replay; 401/403/404/409/422 as appropriate. Idempotency unique (tenant, actor, command, key), compare canonical payload hash including target and revision; return stored result only after reauthorization. Same key different payload -> 409. Concurrent approve different keys -> one order; unique quotation FK and revision CAS. Command scope checks repeated inside transaction.
Example event envelope: event_id UUID, tenant_id, company_id, event_type "sales.order.created.v1", aggregate_id, aggregate_revision, occurred_at UTC, correlation_id, data {order_id, quotation_id}; no PII. Worker status/attempts/next_attempt, deduplicate consumers by event_id. Integration delivery guarantees at-least-once.
