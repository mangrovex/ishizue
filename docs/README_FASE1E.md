# Arumbral Core 0.5.0 — Fase 1E: Dynamic Web Client
Paquete experimental acumulativo F0–1E. Aplicación web original React + TypeScript + Vite, OIDC, vistas/formularios declarativos, listado paginado y pruebas Playwright. ABI de kernel 0.3.0; crate arum-api 0.5.0. No producción.

## 1. Frontend local (Mac/PyCharm/Codex)
Requisitos: Node 22.12+ o 24 LTS, npm, Rust estable, Docker Compose v2 para backend. Descomprimir y abrir esta raíz. Desde apps/arum-web:
```bash
npm ci
npm run build
npx playwright install chromium
npm test
```
Las pruebas Playwright usan harness y API interceptada, no requieren base de datos ni IdP. En entorno de pruebas controlado se admite PW_CHROMIUM_PATH apuntando a Chromium instalado. No usar test server como sitio real.

## 2. Backend nuevo con PostgreSQL y metadatos
En raíz, laboratorio separado (puerto 55435, proyecto Compose 1E). Nunca sobrescribir .env existente.
```bash
python3 scripts/lab-env.py
bash scripts/lab-up.sh
set -a; source ./.env; set +a
cargo run -p arum-meta-cli -- publish 1 0 modules/sales.core modules/sales.review
```
Publicar solo si registro tenant 1 vacío. Para pruebas de backend, ejecutar verify-1d.sh en laboratorio NUEVO antes de publicar manualmente.
Configurar emisor HTTPS y audiencia como docs/README_FASE1D.md. Registrar SPA pública en IdP con Authorization Code + PKCE S256, redirect exacto http://127.0.0.1:5173/auth/callback y origen http://127.0.0.1:5173. Debe emitir access token at+jwt RS256 con la audiencia de API y claims exigidos en 1D, y permitir CORS para discovery y token. No registrar secreto de cliente.
Operador autorizado: vincular issuer/subject/actor/tenant en el laboratorio como en README 1D y verificar membresías. 
```bash
export ARUM_OIDC_ISSUER='https://issuer.example/realm'
export ARUM_OIDC_AUDIENCE='arum-api'
cargo run -p arum-api
```
No usar dominios de ejemplo como proveedor real. En otra terminal, apps/arum-web:
```bash
cp .env.example .env.local
# Edita valores públicos del proveedor; sin secretos.
npm run dev
```
Abrir http://127.0.0.1:5173. Proxy Vite local dirige /api al gateway en 8080. Iniciar sesión, introducir tenant y empresa asignados, pulsar Consultar empresa. Sin catálogo de membresías global, selección por IDs. Registro activo obligatorio para habilitar vistas. Cerrar sesión local no termina sesión IdP. Recarga pierde sesión en memoria; volver a iniciar.

## 3. Guías y evidencias
docs/FASE1E.md · docs/VALIDACION_1E.md · docs/TRACE_1E.md · docs/architecture/web-*.mmd · openspec/changes/dynamic-web-client · contracts/api/openapi.yaml.
