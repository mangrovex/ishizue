# Informe de validación — Fase 1D
Fecha: 2026-12-31. Resultado: **validación estática aprobada; ejecución funcional no disponible**.
## Ejecutado
- python3 scripts/validate-1b.py: OK (workspace, TOML, seis declaraciones RLS 1B, shell, fixtures de test).
- python3 scripts/validate-1c.py: OK (TOML, JSON Schema, cinco declaraciones RLS 1C, shell).
- python3 scripts/validate-1d.py: OK (YAML, 8 rutas router/contrato, parámetros, marca de autenticación, referencias schema, declaraciones 0004, hashes 0001–0003, RSA fixture/JWKS coherentes, sin .env).
- Las migraciones 0001–0003 son byte a byte idénticas a la Fase 1C (hashes en migrations-1c.sha256).
- Clave RSA de prueba creada únicamente para fixtures, no representa secreto operativo. El emisor reservado .invalid no es descubrible en producción; el código de firma solo compila bajo cfg(test).
## No ejecutado
Rust/Cargo, Docker, PostgreSQL/SQLx, CLI OpenSpec y proveedor OIDC no disponibles en el entorno generador. No hay Cargo.lock porque requiere resolución real de dependencias. No se afirma que el código compile, que las migraciones ejecuten o que la autorización sea efectiva ante ataque real. No se ejecutó validador formal completo OpenAPI, únicamente parseo y consistencia estructural. 
## Ejecutar en entorno de ingeniería
1. cargo check --workspace; cargo fmt --all --check (el estilo previo puede requerir formateo); cargo clippy --workspace --all-targets.
2. python3 scripts/lab-env.py && bash scripts/lab-up.sh (laboratorio nuevo).
3. bash scripts/verify-1d.sh (workspace tests; P1B, P1C y P1D DB tests).
4. openspec validate api-gateway --strict con CLI instalado; comprobar OpenAPI con validador 3.1.
5. Probar OIDC real con access token, acceso cruzado, token expirado, clave retirada, rotation, cambio de membresía y revocación; validar contrato/headers/respuestas reales. Revisar carga y abuso, credenciales, dependencia y licencia; auditoría de seguridad.
## Criterios de aceptación pendientes
Prueba de firma JWT y negativos, SQL/RLS contra tenant y compañía, replay de aprobación, registro activo sin datos ajenos y sin catálogo administrativo, inventario de vulnerabilidades, revisión humana y aceptación G1/G2. No promover a producción por esta evidencia.

## Revalidación para cierre experimental · 1 de enero de 2027

### Compilación, dependencias y contrato

- Pasaron Cargo Check, 39 pruebas del workspace y Clippy con `--locked --offline`. `cargo fmt --all -- --check` devolvió 1 por diferencias de formato existentes. El checksum de `Cargo.lock` coincide con el inventario anterior. Este workspace carece de directorio Git local para registrar un commit.
- OpenSpec validó `api-gateway` en modo estricto y OpenAPI Spec Validator 0.7.2 aceptó el contrato 3.1. En el ensayo HTTPS local se comprobaron 26 respuestas HTTP contra los esquemas y tipos de contenido declarados. También se comprobó que `/openapi.yaml` devolvió el mismo documento que el contrato del workspace y que las respuestas 401 incluyeron `WWW-Authenticate: Bearer`.
- El SBOM Rust se regeneró y RustSec devolvió cero avisos y advertencias. El inventario Cargo incluyó 213 crates externos de compilación para cada plataforma examinada, macOS y Linux ARM64, con licencia declarada en todos. Se registró la revisión upstream de siete paquetes sin un archivo de aviso reconocible en su tarball. La licencia del código propio es MIT. Queda pendiente el cotejo de avisos contra el artefacto a distribuir. [Licencia de ishizue](../LICENSE) · [OpenTelemetry](https://github.com/open-telemetry/opentelemetry-rust/blob/285dc925f98403ff426acc70968f104dc820d4f2/LICENSE) · [OpenTelemetry OTLP](https://github.com/open-telemetry/opentelemetry-rust/blob/febe718fa9ad80c281a82f754e399d3ba6c40c26/LICENSE) · [tonic-prost](https://github.com/grpc/grpc-rust/blob/d993440cf0f035a86931e6f7dfaae35fbfe2eaa3/LICENSE) · [crc-catalog](https://github.com/akhilles/crc-catalog/tree/ed4ad631f22b05055c21a3a4127eb7cf6d75bb62/LICENSES)

### Laboratorios separados

En PostgreSQL 18.4 desechable pasaron diez pruebas de integración: cinco de persistencia 1B, dos de metadatos 1C y tres del gateway con el fixture JWT del repositorio y los logins reales de PostgreSQL. El gateway verificó alcance, roles, idempotencia de aprobación y proyección del registro activo.

En otro clúster desechable corrieron el gateway y `oidc-provider` 9.16.4 sobre Node.js 24.13.0. El emisor HTTPS local generó access tokens RS256 `at+jwt` mediante `client_credentials` con identidades sintéticas. Una copia privada del gateway incorporó exclusivamente la CA del ensayo, un puerto de loopback alternativo y una cadencia de recarga de JWKS de 3 segundos para observar el cambio de llave. Los valores de producción del workspace quedaron intactos. Se verificaron liveness y readiness, aislamiento entre tenants y empresas, audiencia y vencimiento, revocación de la identidad local y de la membresía, aceptación de la llave nueva tras recarga y rechazo de la retirada. También pasaron los escenarios de tenant sin registro e inconsistencia del digest del snapshot.

Al pausar el emisor antes del segundo arranque, falló su conexión TLS dentro del límite de 3 segundos y el gateway rechazó el arranque. Una carga diagnóstica de 80 lecturas con ocho clientes concurrentes devolvió 80 respuestas exitosas. Los tiempos medidos describen sólo ese laboratorio. El primer intento del ensayo local detectó un conflicto de fixtures al asociar dos emisores al mismo actor. El ensayo final usó una base nueva con mapeos exclusivos de su emisor.

Evidencia privada: `.readiness/gateway-rust.oflm4BiC/`, `.readiness/gateway-db.6nHt1bdS/` y `.readiness/gateway-oidc-live.duMCvChT/`. Todos los clústeres y servicios de prueba se detuvieron al finalizar. El Compose existente quedó intacto.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `api-gateway` (1D), aceptó los riesgos documentados y autorizó su archivo en OpenSpec en esta conversación. La aceptación cubre el gateway con identidades sintéticas, PostgreSQL desechable, el emisor HTTPS local y las comprobaciones del contrato y los controles descritos arriba. Se conserva el resultado de formato con código 1.

El ensayo verificó revocación de la identidad y de la membresía en PostgreSQL. La revocación inmediata de un bearer ya emitido y el vencimiento completo de la caché de claves quedaron fuera del ensayo. El IdP objetivo, el flujo de usuario, la carga representativa, la evaluación de seguridad independiente, los avisos del artefacto y el registro de `Cargo.lock` en el repositorio de distribución siguen pendientes en el [gate 1K](../openspec/changes/verification-release-readiness/tasks.md). El gate 1K permanece abierto.

[Especificación principal](../openspec/specs/api-gateway/spec.md) · [Cambio archivado](../openspec/changes/archive/2027-01-01-api-gateway/tasks.md).
