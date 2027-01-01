# Arumbral Core 0.7.0 — Fase 1G
Workflow & Business Process Engine. Acumulativo F0–1G. Experimental, no producción. Rust/SQLx/PostgreSQL y React/TypeScript, definición declarativa, tareas por rol, aprobación de dos supervisores, SLA y escalación manual, CAS y eventos persistentes.

## Frontend y prueba de navegador en Mac
Abrir raíz en PyCharm/Codex. Node 22.12+/24, npm, Rust estable, Docker Compose v2, Python 3 (PyYAML/jsonschema).
```bash
cd apps/arum-web
npm ci
npm run build
npx playwright install chromium
npm test
```
Playwright utiliza API/IdP mock; no sustituye E2E backend.
## Laboratorio nuevo para flujo real
Desde raíz, puerto 55437, proyecto Compose 1G, no reutilizar .env / volumen anterior.
```bash
python3 scripts/lab-env.py
bash scripts/lab-up.sh
set -a; source ./.env; set +a
cargo run -p arum-meta-cli -- publish 1 0 modules/sales.core modules/sales.review
cargo run -p arum-persistence --bin install_application -- 1 101 applications/operations.json
cargo run -p arum-persistence --bin install_workflow -- 1 101 workflows/operations-approval.json
docker compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum < infra/postgres/seed-workflow-lab.sql
```
Instalación v1 inmutable, no actualizar ni borrar; ejecutar antes de uso. 101 es operador sintético de metadatos; 8 es segundo supervisor sintético, sin OIDC hasta vincular un subject verificado. 
Configurar IdP autorizado compatible RFC9068 y SPA code+PKCE según docs/README_FASE1D.md y docs/README_FASE1E.md. Vincular los tres sujetos distintos a actor 1 vendedor, 2 supervisor y 8 otro supervisor en tenant 1 mediante operador, nunca claims arbitrarios. Iniciar cargo run -p arum-api y npm run dev (apps/arum-web), navegador 127.0.0.1:5173.
1. Vendedor: contexto 1/1, Aplicaciones > Solicitudes operativas, crear registro con ID 42, asunto, unidades, costo en centavos.
2. Procesos > Aprobación operativa, ID 42, revisión de registro 0, Iniciar proceso.
3. Supervisor 1: abrir tarea 42, Validar revisión.
4. Supervisor 2: abrir tarea, Aprobar solicitud. Si vencido, escalación manual disponible en etapa segunda; no suprime separación de funciones.
5. Consultar registro: confirmado true, revisión 3. Rechazo termina proceso sin confirmar. No reinicio/edición posterior (en esta fase).
Pruebas backend requieren lab recién creado, sin publicar catálogos manualmente:
```bash
bash scripts/verify-1g.sh --backend
```
Ver docs/FASE1G.md, VALIDACION_1G.md, TRACE_1G.md, OpenSpec. Sin infraestructura real ni licenciamiento comercial definido.
