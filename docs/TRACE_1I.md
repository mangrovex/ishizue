Requisito | Código/evidencia | Estado
---|---|---
OTLP + métricas | crates/arum-ops, API y worker, smoke-observability | código, prueba runtime pendiente
Readiness | API/oidc/PgStore, OpenAPI | contrato validado, runtime pendiente
Prometheus/Grafana | infra/observability | YAML/JSON estáticos correctos, runtime pendiente
Incidentes | ops/incidents.py, Python tests | 4 tests correctos
Supervisor | ops/supervise.py, Python tests | backoff test correcto, ciclo proceso real pendiente
Resiliencia | worker timeouts, fault-rabbit-1i | script sintaxis correcta, runtime pendiente
CI/CD | .github/workflows/ci.yml | YAML estático, ejecución remota pendiente
Migraciones | docs/migrations-1h.sha256 | siete idénticas
Regresión web | docs/evidence/playwright-1i.txt | 23/23 API/IdP mock
