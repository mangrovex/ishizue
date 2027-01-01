# Arumbral Core 0.6.0 — Fase 1F
Declarative Application Engine original: catálogo persistente, vistas, menús, acciones, reglas tipadas, seguridad por campo y ORM dinámico JSONB. Proyecto acumulativo F0–1F. Experimental, NO producción.

## Laboratorio de ingeniería
En Mac, descomprimir y abrir raíz en PyCharm/Codex. Node 22.12+/24, npm, Rust/Cargo, Docker Compose v2, Python 3 con PyYAML y jsonschema.
Frontend aislado:
```bash
cd apps/arum-web
npm ci
npm run build
npx playwright install chromium
npm test
```
Pruebas mock; no requieren IdP ni PostgreSQL.
Backend en raíz: proyecto Compose 1F, puerto 55436. No reutilizar .env ni volume viejo.
```bash
python3 scripts/lab-env.py
bash scripts/lab-up.sh
set -a; source ./.env; set +a
cargo run -p arum-meta-cli -- publish 1 0 modules/sales.core modules/sales.review
cargo run -p arum-persistence --bin install_application -- 1 101 applications/operations.json
```
El operador revisa el JSON antes de instalar. 101 es un administrador sintético de tenant 1, no una credencial OIDC; la CLI usa arum_meta. Solo una instalación v1 por tenant, sin sustitución. Repetir devuelve conflicto. No borrar datos. Para tests backend usar laboratorio nuevo separado:
```bash
bash scripts/verify-1f.sh --backend
```
Configurar IdP y relaciones issuer/subject como docs/README_FASE1D.md y docs/README_FASE1E.md, API y SPA. El gateway requiere access JWT RFC9068 y el frontend code/PKCE. Ejecutar cargo run -p arum-api y npm run dev en apps/arum-web. Elegir tenant 1 / empresa 1, entrar a Aplicaciones → Solicitudes operativas. Vendedor crea/edita, supervisor confirma, viewer consulta sin costo ni nota interna; servidor valida cada comando.
No crear ni configurar proveedor real automáticamente. Ver docs/FASE1F.md, docs/VALIDACION_1F.md y OpenSpec. 
