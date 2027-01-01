# Arumbral Core 0.9.0 · Fase 1I
Platform Operations & Reliability Engine. Acumulativo F0–1I, experimental. API/worker 0.9.0, SPA 0.7.0. Conserva las siete migraciones anteriores. Ver docs/README_FASE1H.md para el piloto funcional.
## Mac / PyCharm / Codex
Requiere Rust stable, Docker Compose v2, Node 22+, npm y Python 3.11+ con PyYAML/jsonschema. Abrir raíz. Usar laboratorio nuevo; genera .env 0600, proyecto Compose arumbral-phase1i-lab, PostgreSQL 55439 y AMQP 5679. Detener laboratorio anterior si ocupa puertos de observabilidad. No reutilizar .env.
```bash
python3 scripts/validate-1i.py
python3 -m unittest discover -s ops/tests -v
python3 scripts/lab-env.py
bash scripts/lab-up.sh
bash scripts/observability-up.sh
set -a; source ./.env; set +a
cargo check --workspace
# sin API o worker activos, laboratorio recién inicializado
bash scripts/verify-1i.sh --backend
```
Para piloto manual en laboratorio nuevo seguir instalación de README_FASE1H, configurar OIDC autorizado, activar `export ARUM_TELEMETRY=1`, iniciar API con cargo run -p arum-api, worker con cargo build -p arum-integration y python3 ops/supervise.py. No habilitar webhooks reales. La API está en localhost:8080/health/live y /health/ready.
## Consolas locales
Grafana http://localhost:3000 (admin y secreto ARUM_GRAFANA_PASSWORD en .env); Prometheus http://localhost:9090; Alertmanager http://localhost:9093; Jaeger http://localhost:16686. No exponga puertos. Panel Arumbral Core · Platform Operations. Alertas no envían mensajes externos.
## Incidentes
```bash
mkdir -m 700 -p .ops
curl --noproxy '*' --fail --max-time 5 http://127.0.0.1:9093/api/v2/alerts -o .ops/alerts.json
python3 ops/incidents.py import .ops/alerts.json
python3 ops/incidents.py list
python3 ops/incidents.py acknowledge 1 --reason investigating
python3 ops/incidents.py resolve 1 --reason service_restored
```
ID 1 es ejemplo: usar ID real después de comprobar recuperación. Importación manual, sin remitentes externos. Ver docs/FASE1I.md y runbooks.
## CI/CD
.github/workflows/ci.yml: pruebas, integración local en runner efímero, gate manual y candidato Linux auditable (sin despliegue). Cargo.lock no disponible en entrega; resolver/revisar y versionar antes del gate manual.
