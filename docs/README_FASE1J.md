# Arumbral Core 0.10.0 — Fase 1J
Identity, Governance & Audit Hardening. Proyecto acumulativo F0–1J experimental. RustRover es el IDE principal. API y worker 0.10.0; SPA 0.7.0 sin cambios. No producción.

## Inicio en RustRover (Mac)
Descomprimir y abrir carpeta raíz con Cargo.toml desde File → Open. Seleccionar Rust estable instalado; Docker Compose v2, Node 22+/npm y Python 3.11+ (PyYAML/jsonschema) para auxiliares. Configuraciones Cargo compartidas .run sin secretos; seleccionar Check, Security Tests, Workspace Tests desde Run/Debug. Si RustRover no importa XML, recrear comandos de docs/RUSTROVER.md.

    python3 scripts/validate-1j.py
    python3 scripts/lab-env.py
    bash scripts/lab-up.sh
    python3 scripts/secret-files.py

Lab fresco (no reutilizar .env/volúmenes), Compose arumbral-phase1j-lab, DB 55440, AMQP 5680. Revisar migración 0008 antes de aplicar. No activar webhooks externos.

## Validación backend
En terminal RustRover, laboratorio descartable sin API/worker:

    cargo check --workspace
    cargo test -p arum-security
    bash scripts/verify-1j.sh --backend
    # Pruebas acumuladas en lab nuevo antes de instalar catálogos manualmente:
    bash scripts/observability-up.sh
    bash scripts/verify-1i.sh --backend

Scripts lab cargan .env; no mezclar NAME y NAME_FILE. Para API/worker desde IDE usar archivos privados .secrets y variables NAME_FILE en configuraciones locales, más OIDC autorizado. Ver docs/RUSTROVER.md. Cargo.lock debe resolverse y revisarse en RustRover antes del gate de candidato.

## Gobierno (terminal)

    set -a; source ./.env; set +a
    cargo run -p arum-governance -- set-restriction 10 app.edit 100000
    cargo run -p arum-governance -- audit 0 25
    # Restablece baseline previa aprobación:
    cargo run -p arum-governance -- set-restriction 10 - -

Actor 10, empresa 1, ejemplo sintético. Límite 100000 centavos USD 1000.00. CLI deriva empresa del login, no de argumentos; - significa sin restricción adicional, no permiso fuera del rol. Nunca exponer auditoría en logs CI. Ver docs/FASE1J.md y OpenSpec. Overlay de denegaciones y ABAC de cotizaciones, no gestor general de asignaciones dinámicas.
