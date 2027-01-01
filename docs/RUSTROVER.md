# Guía RustRover — Arumbral
IDE oficial desde F1J. En macOS configurar toolchain Rust estable en Settings → Rust y verificar cargo/rustc en Terminal. Abrir raíz con workspace Cargo.toml, permitir indexación. Abrir OpenSpec/AGENTS desde árbol de proyecto, usar Codex sobre esta raíz (sin sincronizar archivos sensibles).
## Configuraciones compartidas
.run contiene configuraciones Cargo sin credenciales. En Run → Edit Configurations verificar tipo Cargo, working directory raíz, comando. Si no son reconocidas, crear localmente:
- cargo check --workspace
- cargo test -p arum-security
- cargo test --workspace
- cargo run -p arum-api
- cargo run -p arum-integration
- cargo run -p arum-governance -- audit 0 25
- cargo test -p arum-persistence --test governance_lab -- --ignored --test-threads=1
Documentación oficial: https://www.jetbrains.com/help/rust/cargo-run-debug-configuration.html
No se ha abierto RustRover real aquí, XML validado sintácticamente; confirmar importación en tu instalación.
## Secretos por configuración local
Después de lab-up y secret-files.py, crear configuración local no compartida. API: ARUM_APP_URL_FILE=/ruta/absoluta/.secrets/arum_app_url, ARUM_OIDC_ISSUER y ARUM_OIDC_AUDIENCE de IdP autorizado; worker: ARUM_WORKER_URL_FILE y ARUM_AMQP_URL_FILE; auditor: ARUM_AUDITOR_URL_FILE; gobernador: ARUM_GOVERNOR_URL_FILE. Migrate: ARUM_MIGRATOR_URL_FILE, metadata: ARUM_META_URL_FILE. No copiar contenido del secreto. No cargar .env en proceso IDE si usa NAME_FILE. No usar debugger para capturar secretos, no enviar dumps. Telemetría opcional ARUM_TELEMETRY=1 con Collector local.
## Flujo
1. Leer AGENTS.md y cambio OpenSpec; validar alcance, ADR, tests y amenaza.
2. Crear rama local, cambios pequeños, cargo fmt en archivos nuevos sin reformatear legado, cargo clippy --workspace --all-targets, cargo check/test.
3. Terminal para lab-up, Playwright y observabilidad; RustRover para Rust, TS y contratos. OpenSpec CLI opcional comprobar versión; no archivar sin gate.
4. Revisar Cargo.lock generado, licencias CVE, diferencias y secretos; commit sólo código/config. CI candidato sin deploy remoto.
5. Cierre KAIROS con evidencia real y aprobación.
