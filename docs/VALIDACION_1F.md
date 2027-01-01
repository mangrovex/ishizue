# Validación — Fase 1F

## Verificación experimental · 1 de enero de 2027

| Área | Resultado observado |
| --- | --- |
| Rust | Pasaron `cargo check --workspace --locked` y las 2 pruebas Rust del motor. Cubren validación de claves y operandos, proyección por rol y validación de escritura. |
| PostgreSQL | En una instancia nueva y aislada se aplicaron las migraciones y se instaló el catálogo v1 para dos tenants con el rol de metadatos. Pasaron las 2 pruebas declarativas con roles reales y las pruebas de regresión de paginación y RLS. Se verificaron el aislamiento, la ausencia de acceso sin contexto, los permisos de campo y de acción y el conflicto de revisión. |
| Navegador a base de datos | Pasaron 6 comprobaciones con Chromium, el bundle de producción, un IdP HTTPS local y PostgreSQL. Authorization Code con PKCE funcionó para vendedor, supervisor y lector. El vendedor creó la solicitud, el supervisor la confirmó y el lector obtuvo el registro persistido sin costo ni nota interna. La base registró dos eventos de auditoría para el registro. |
| Validación y dependencias | Pasaron `validate-1f.py`, la validación formal OpenAPI 3.1, OpenSpec estricto y 27 pruebas Playwright con fixtures. La instalación limpia compiló con TypeScript y Vite. El registro npm devolvió cero avisos en la consulta y se inventariaron las licencias declaradas. |
| Muestra local | 20 lecturas secuenciales de un registro desde Chromium devolvieron HTTP 200. El p95 observado fue 50 ms desde la interacción en el navegador. |

La revisión técnica contrastó los escenarios OpenSpec con el compilador de catálogos, la proyección de campos en el servidor y las operaciones de persistencia. Las operaciones usan permisos tipados en la unidad de trabajo y sentencias parametrizadas. La revisión y la auditoría de cada mutación comparten la transacción. La protección de campos depende del servidor y la de filas de RLS.

El IdP local usó almacenamiento en memoria. El proxy del laboratorio terminó TLS con un certificado efímero y la copia privada del gateway usó la confianza local y un intervalo JWKS reducido. Los tres Compose existentes conservaron sus hashes.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `declarative-application-engine` (1F) y aceptó los riesgos documentados. La aprobación autoriza sincronizar la especificación principal y archivar el cambio en OpenSpec.

El [gate 1K](../openspec/changes/verification-release-readiness/tasks.md) conserva los pendientes de liberación de 1F. Incluyen el IdP objetivo y su política de sesión, la carga representativa, la evaluación independiente de seguridad, las licencias de distribución y KAIROS G1/G2. El alcance aprobado corresponde al laboratorio experimental.

## Evidencia histórica · 31 de diciembre de 2026

2026-12-31. Resultado: frontend compilado, 19/19 pruebas de navegador con servicios simulados, validación estática aprobada.
## Observado
- TypeScript y Vite build OK. Dependencias npm conservadas de 1E, lock real con versión de paquete actualizada; se reutilizó la instalación existente para verificación, no se instaló nuevamente ni ejecutó npm audit nuevamente en 1F. No fixture de autenticación en dist.
- Playwright primera corrida 18/19: navegación móvil excedía 390px por 14px. Se corrigió wrap; segunda corrida 19/19, 33.3 segundos, Chromium 158 alternativo local (binario no incluido). Evidencia docs/evidence/playwright-1f.txt.
- Cuatro casos nuevos: selección de menú y envío de campos autorizados; viewer sin costo ni mutaciones; acción de supervisor con revisión; rechazo de respuesta que contiene campo fuera del descriptor. Quince pruebas heredadas pasan. Mock del gateway/IdP: pruebas de interfaz no demuestran autorización real.
- Validadores 1B, 1C, 1D, 1E, 1F ejecutados. Migraciones 0001–0004 byte a byte iguales a 1E, 0005 declara FORCE RLS para tres tablas, 15 operaciones OpenAPI (9 anteriores + 6 nuevas), JSON Schema fixture válido, scripts bash -n. Contrato validado estructuralmente, no validador formal completo.
## Pendientes del entorno histórico
Cargo/rustc, Docker, PostgreSQL, CLI OpenSpec y proveedor OIDC real no disponibles en entorno actual. No se ejecutaron pruebas Rust del engine, migración 0005, integración DB (ACL, scope, CAS, audit, roles) ni contra IdP; no afirmar compilabilidad ni seguridad certificada del backend. Sin Cargo.lock ficticio. Revisión de licencia y auditoría código/dependencias pendientes. Evidencia npm audit de 1E histórica, no vigente como auditoría 1F. 
## Reproducir
npm ci, npm run build, npx playwright install chromium, npm test. En lab independiente: python3 scripts/lab-env.py, bash scripts/lab-up.sh, bash scripts/verify-1f.sh --backend. No publicar manualmente catálogos 1 y 2 antes de verify-1f, requiere estado nuevo. Ejecutar openspec validate declarative-application-engine --strict con CLI instalado. Probar API real con OIDC compatible, concurrencia, revocación, pentest y límites. Gates G1/G2 pendientes, sin producción.
