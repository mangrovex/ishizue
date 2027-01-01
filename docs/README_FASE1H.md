# Arumbral Core 0.8.0 — Fase 1H
**Event & Integration Engine**. Incremento acumulativo F0–1H. Rust, PostgreSQL/SQLx, RabbitMQ (AMQP 0-9-1), React/TypeScript. Prototipo de ingeniería, no apto para producción. Se conserva la API/SPA 0.7.0; ver docs/README_FASE1G.md para el flujo funcional.

## Mac · PyCharm + Codex + OpenSpec
Abrir esta raíz en PyCharm/Codex. Requiere Rust estable (al menos 1.85 para Lapin; comprobar dependencias resueltas), Docker Compose v2, Python 3 + PyYAML/jsonschema, Node 22.12+/24 y npm. No reutilizar el .env ni el volumen de 1G. No hay Cargo.lock resuelto en esta entrega: generar, revisar y versionar después de compilar.
```bash
python3 scripts/validate-1h.py
python3 scripts/lab-env.py
bash scripts/lab-up.sh
set -a; source ./.env; set +a
cargo check --workspace
cargo run -p arum-meta-cli -- publish 1 0 modules/sales.core modules/sales.review
cargo run -p arum-persistence --bin install_application -- 1 101 applications/operations.json
cargo run -p arum-persistence --bin install_workflow -- 1 101 workflows/operations-approval.json
docker compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum < infra/postgres/seed-workflow-lab.sql
cargo run -p arum-integration
```
En otras terminales, cargar .env y arrancar arum-api y SPA con OIDC autorizado según README_FASE1G. El worker local dispone exclusivamente de tenant 1/empresa 1, base 55438 y broker 5678 (loopback). Otras compañías conservan outbox, no se entregan sin aprovisionamiento futuro. No hay webhook por defecto.
## Validar antes de habilitar integraciones
En un laboratorio NUEVO (sin instalaciones manuales, sin worker activo):
```bash
bash scripts/verify-1h.sh --backend
```
Para flujo real Rabbit y prueba de recuperación, continuar con docs/FASE1H.md. La prueba automatizada de la UI usa API/IdP simulados. No activar webhook real hasta aprobar destino, secreto y verificador del receptor.
