# Validación — Fase 1E

## Cierre técnico experimental · 1 de enero de 2027

- **Frontend.** Instalación limpia con `npm ci --ignore-scripts` en Node 24.13.0 y compilación de producción de Vite con chequeo TypeScript. Pasaron 27 pruebas Playwright con fixtures. El registro npm devolvió cero avisos y el inventario local encontró 28 entradas con licencia declarada. La revisión de licencias para distribución queda pendiente.
- **Rust y PostgreSQL.** Pasó `cargo check --locked` sin conexión. Se aprovisionaron bases nuevas con roles separados, migraciones y datos sintéticos. Pasaron las pruebas de paginación keyset, RLS, aislamiento por empresa y regresiones de persistencia, metadatos y gateway.
- **Contrato.** Pasaron `validate-1e.py`, el validador OpenAPI 3.1 y `openspec validate dynamic-web-client --strict`.
- **Recorrido real.** Chromium ejecutó el bundle de producción con un IdP HTTPS local, el gateway y PostgreSQL. Pasaron 11 puntos de control, incluidos Authorization Code + PKCE, intercambio real de tokens, paginación, denegación entre empresas, escritura con centavos exactos, proyección de metadatos, expiración, callback inválido y rotación real de JWKS. Cerrar sesión limpia la sesión del cliente. El IdP conserva su propia sesión.
- **Accesibilidad.** Axe encontró contraste insuficiente en el encabezado auxiliar. Se corrigió el color y se repitió el recorrido en otro laboratorio nuevo. Axe devolvió cero incidencias en la vista de cotizaciones del perfil viewer.
- **Carga local.** Veinte consultas secuenciales desde Chromium devolvieron HTTP 200. El p95 observado fue de 51 ms, incluyendo la interacción con el navegador. La prueba de carga representativa queda pendiente.
- **Configuración del laboratorio.** Un proxy TLS local sirvió el bundle con CSP y Chromium confió en el certificado efímero por su clave pública. La copia privada del gateway usó esa confianza de laboratorio y un intervalo JWKS reducido para reproducir la rotación. El IdP usó almacenamiento en memoria. Las tres configuraciones Compose conservaron sus hashes.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `dynamic-web-client` y aceptó los riesgos documentados. La aprobación autoriza sincronizar la especificación y archivar 1E en OpenSpec.

El [gate 1K](../openspec/changes/verification-release-readiness/tasks.md) conserva los pendientes de liberación. Incluyen el IdP objetivo y la política de cierre y revocación, CSP/TLS del despliegue, revisión integral de accesibilidad, carga representativa, evaluación independiente de seguridad, licencias de distribución y revisión KAIROS G1/G2.

## Evidencia histórica · 31 de diciembre de 2026

Fecha: 2026-12-31. **Frontend compilado y probado con servicios simulados; backend/IdP real pendientes.**
## Ejecutado y observado
- npm install de dependencias directas exactas; package-lock.json real v3 generado, con checksums. Node v24.24.0; npm 11.21.3.
- tsc --noEmit: éxito; npm run build (Vite 7.3.8): éxito. Bundle no contiene fixture-token-not-a-jwt ni harness HTML. Solo se entrega fuente y lock, no dist.
- Playwright 1.66.1: **15/15 tests pasaron** en Chromium 158 (binario alternativo local, obtenido mediante paquete npm externo solo para verificación; descarga oficial Chromium de Playwright bloqueada por la red del entorno). 33.8 s. No se empaqueta el navegador. Evidencia docs/evidence/playwright-1e.txt. Test fixture intercepta REST, no proxy; OIDC inicio usa discovery y endpoint autorizado simulados, prueba code/PKCE/state y callback inválido; **no intercambio token real ni validación JWT real**. Modo producción no contiene harness.
- npm audit --json: 0 advisories reportados por el registro para árbol npm al momento de consulta; no equivale a auditoría de código, pentest ni garantía. No auditado Cargo ni licencia de distribución.
- Python validate-1b.py, validate-1c.py, validate-1d.py y validate-1e.py: OK; cuatro migraciones byte a byte, 9 operaciones OpenAPI en 8 rutas, hashes y lock. Validación documental no sustituye compilación o ejecución SQL.
## Limitaciones del entorno histórico
Rust/Cargo, PostgreSQL, Docker, OpenSpec CLI y proveedor OIDC real no disponibles en este entorno. Nuevo GET keyset y role, tests Rust pagination_lab y extensión test API listados no ejecutados; no se afirma que compile el backend. Sin Cargo.lock real, como fases anteriores. La nueva operación conserva políticas 1B/1D, no demuestra ejecución de RLS. No ejecutar la suite de backend sobre un lab con datos productivos ni usar fixtures como proveedor real.
## Casos
1. Seller: creación centavos exactos y submit.
2. Viewer: paginación, búsqueda y acciones ocultas.
3. Supervisor: reintento con misma clave tras 503.
4. Empresa no permitida.
5. Respuesta tardía de scope anterior descartada.
6. Extensión declarativa no editable.
7. Cambio de revisión del registry.
8. 401 elimina sesión.
9. int64 fuera de rango seguro rechazado.
10. Registro ausente bloquea vista.
11. Logout local.
12. Anchura móvil.
13. Precio con precisión inválida, sin escritura.
14. Inicio OIDC Authorization Code y PKCE S256.
15. Callback no correlacionado, query eliminado.
## Próximas evidencias requeridas
npm ci y suite en Mac con Chromium oficial; prueba E2E real con proveedor HTTPS, claims at+jwt RS256; tests PostgreSQL aislados, validación OpenAPI/OpenSpec CLI, precisión int64 versionada, CSP/TLS, logout/revocación, accesibilidad WCAG, revisión de dependencias y licencias, KAIROS G1/G2. No usar UI como frontera de seguridad.
