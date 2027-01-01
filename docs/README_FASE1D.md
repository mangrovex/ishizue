# Arumbral Core 0.4.0 — Fase 1D
API Gateway experimental, original en Rust. Incluye F0–1C, Axum REST, OpenAPI 3.1, OIDC discovery/JWKS, autorización por tenant/compañía y lectura del registro de metadatos activo. El kernel y crates previos conservan versión 0.3.0 (ABI declarativa); el gateway y esta distribución son 0.4.0.

## Laboratorio local en Mac / PyCharm / Codex
Abrir esta carpeta como proyecto. Requisitos: Rust stable y Cargo, Docker Compose v2, Python 3. No reutilizar el .env de 1C: proyecto Compose 1D, puerto 55434.
```bash
python3 scripts/lab-env.py
bash scripts/lab-up.sh
bash scripts/verify-1d.sh
```
El último comando requiere registro tenant 1 vacío e incluye las pruebas de fases previas y las nuevas fixtures. No reinicia datos. Las pruebas crean datos sintéticos. No ejecutado durante generación. Conservar Cargo.lock real tras resolver y auditar dependencias.

## Prueba manual con proveedor OIDC de desarrollo autorizado
Alternativamente, en un laboratorio nuevo (sin ejecutar verify-1d), publicar primero el registro:
```bash
set -a; source ./.env; set +a
cargo run -p arum-meta-cli -- publish 1 0 modules/sales.core modules/sales.review
```
Configurar un emisor HTTPS que anuncie JWKS del mismo origen y emita access tokens RS256 RFC 9068 (typ at+jwt; aud específica, iat, exp, sub, jti, client_id). No se incluyen credenciales ni bypass. Ejemplo de variables, sustituir valores por los de tu entorno:
```bash
export ARUM_OIDC_ISSUER='https://issuer.example/realm'
export ARUM_OIDC_AUDIENCE='arum-api'
```
Un operador verifica subject y vincula cada usuario con actor/tenant mediante infra/postgres/bind-oidc-lab.sql. Ejemplo SOLO en el laboratorio: actor 1 vendedor, tenant 1.
```bash
docker compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum \
  -v tenant=1 -v actor=1 -v issuer="$ARUM_OIDC_ISSUER" -v subject='SUB_REAL_VERIFICADO' \
  < infra/postgres/bind-oidc-lab.sql
cargo run -p arum-api
```
El servidor escucha exclusivamente 127.0.0.1:8080. Obtener token por el flujo autorizado del IdP (por ejemplo Authorization Code + PKCE en un cliente separado), no ID token; no pegar credenciales en código, logs ni historial. Consultar:
```bash
curl -fsS http://127.0.0.1:8080/health/live
curl -fsS http://127.0.0.1:8080/openapi.yaml
# Usar cliente REST local con Bearer guardado en su almacén seguro:
# GET /api/v1/tenants/1/companies/1/metadata/models
```
Ningún proveedor se ha desplegado ni probado. Proveedor incompatible con el perfil estricto requiere ADR y pruebas, no desactivar controles. Para parar: Ctrl-C y docker compose stop postgres. Sin eliminación automática de datos.

Ver docs/FASE1D.md, docs/VALIDACION_1D.md, docs/TRACE_1D.md, contracts/api/openapi.yaml, la [especificación principal](../openspec/specs/api-gateway/spec.md) y el [cambio archivado](../openspec/changes/archive/2027-01-01-api-gateway/tasks.md). No producción: faltan TLS de entrada, límites de concurrencia y rate limiting, observabilidad, pentest, integración IdP real y gates KAIROS.
