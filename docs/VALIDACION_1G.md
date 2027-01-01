# Validación — Fase 1G

## Verificación experimental · 1 de enero de 2027

| Área | Resultado observado |
| --- | --- |
| Compilación y contratos | Pasaron `cargo check --workspace --locked`, las dos pruebas Rust del motor, `validate-1g.py`, la validación formal OpenAPI 3.1 y OpenSpec estricto. |
| PostgreSQL | Pasaron dos pruebas del workflow en una instancia recién aprovisionada con roles separados. Se verificaron RLS sin contexto, aislamiento entre empresas y tenants, filtros antes de paginar, denegación tras revocar permisos, separación de funciones y una sola aprobación aceptada ante dos transiciones concurrentes. |
| Navegador a PostgreSQL | Pasaron siete comprobaciones en Chromium con el bundle de producción, un IdP HTTPS local y Authorization Code con PKCE. El vendedor inició el flujo, el revisor abrió el registro original y validó la revisión, otro supervisor escaló la tarea vencida y aprobó la solicitud. El perfil de consulta no recibió tareas. PostgreSQL registró cuatro eventos para el proceso. |
| Frontend y dependencias | Pasaron TypeScript, Vite y 27 pruebas Playwright con fixtures, incluida la eliminación de controles tras un conflicto de revisión. El registro npm devolvió cero avisos. Las 28 entradas del inventario de paquetes instalados declaraban licencia. |
| Muestra local | Veinte actualizaciones secuenciales de la bandeja desde Chromium devolvieron HTTP 200. El p95 observado fue 51 ms e incluye la interacción del navegador. |

El laboratorio redujo el SLA del estado de segunda aprobación a 12 segundos en una copia del catálogo para observar el vencimiento con el reloj real de PostgreSQL. El IdP era local y usó almacenamiento en memoria. El gateway del laboratorio usó confianza TLS local e intervalo JWKS reducido. Se retiraron los servicios del laboratorio al finalizar y se conservaron los hashes de los tres Compose.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `workflow-process-engine` (1G) y aceptó los riesgos documentados. La aprobación autoriza sincronizar la especificación principal y archivar el cambio en OpenSpec.

El [gate 1K](../openspec/changes/verification-release-readiness/tasks.md) conserva los pendientes de liberación de 1G. Incluyen el IdP objetivo y su política de sesión y revocación, la carga representativa, la evaluación independiente de seguridad, las licencias de distribución y KAIROS G1/G2. La aprobación se limita al alcance experimental.

## Evidencia histórica · 31 de diciembre de 2026

2026-12-31. **Frontend compilado, 23/23 pruebas de navegador con servicios simulados, validación estática aprobada.**
## Ejecutado
- TypeScript y Vite build OK. Dependencias npm sin cambios, lock conserva árbol 1F (version raíz 0.7.0); se reutilizó instalación previa. No npm audit nuevo; evidencia 1E histórica. Bundle no contiene token mock/harness.
- Playwright 23/23 (31.5 s, Chromium 158 alternativo local, no empaquetado). 19 anteriores + 4 nuevas: inicio con revisión registro, revisión y ocultamiento de segunda aprobación, escalación mostrada por servidor, viewer sin tareas ni inicio. Evidencia docs/evidence/playwright-1g.txt. API/IdP interceptados, no PostgreSQL real. El test de escalación simulado comprueba solicitud y presentación, no tiempo PG.
- Validadores 1B–1G OK. Cinco migraciones byte a byte; 0006 declara tres tablas FORCE RLS. 20 operaciones REST; JSON Schema fixture válido y referencias verificadas estáticamente. Shell syntax. No validador oficial OpenAPI completo ni OpenSpec CLI.
## Limitaciones del entorno histórico
Cargo/rustc, PostgreSQL/Docker, OpenSpec y proveedor OIDC no disponibles. Pruebas unitarias Rust (DAG, SoD, SLA, efecto) y lab (bypass, scope, CAS concurrente, evento único, RLS sin scope) preparadas, no ejecutadas. No afirmar compilación backend, SQL o seguridad efectiva. Sin Cargo.lock ficticio. No relay, tareas personales, temporizador distribuido ni editor visual.
## Reproducir
npm ci, npm run build, npx playwright install chromium, npm test. Fresh lab: python3 scripts/lab-env.py, bash scripts/lab-up.sh, bash scripts/verify-1g.sh --backend. Este último instala catálogo, ejecuta pruebas anteriores sin workflow, instala definición y segundo supervisor y ejecuta workflow_lab. No ejecutar sobre lab poblado. Validar flujo con sujetos OIDC distintos y clock PostgreSQL, escenarios vencidos reales, escalamiento, revocación, pruebas concurrencia/rollback, licencia y seguridad. G1/G2 pendientes.
