# RustRover · Fase 1K
En Mac: abrir raíz Cargo.toml (File > Open), configurar Rust instalado en Settings > Rust, verificar toolchain y arquitectura arm64/x86_64 en Terminal. Instalar dependencias aprobadas en entorno Python 3.11+, PyYAML y jsonschema. Docker Desktop local, Node/npm y Chromium para Playwright. Ver docs/RUSTROVER.md para secretos y configuraciones de API/worker.
 
1. Terminal: python3 ops/readiness.py --profile source
2. Generar y revisar Cargo.lock con cargo generate-lockfile, documentar toolchain, commit local tras revisión.
3. Run/Debug: .run incluye 10 configuraciones Cargo, 3 nuevas: Clippy release, tests bloqueados por lock, laboratorio DB. Verificar tipo Cargo, working directory y command; el test DB requiere lab inicializado y variables privadas locales, nunca guardar credenciales en XML. Si el IDE no reconoce XML, recrear desde comandos declarados.
4. Terminal del IDE: cd apps/arum-web; npm ci --ignore-scripts; npx playwright install chromium; npm test. Volver a raíz.
5. Usar perfiles lab/release descritos en RELEASE_1K.md desde copias descartables; revisar todos los resultados antes de crear candidato. Abrir evidence/summary desde el árbol del IDE.
6. Codex: leer AGENTS.md + OpenSpec del cambio, ejecutar y registrar pruebas reales, pedir aprobación para cambios de alcance. No archivar prematuramente.
 
Importación y ejecución en RustRover pendientes: aquí se validan los XML, no se abrió el IDE. Guía oficial: https://www.jetbrains.com/help/rust/cargo-run-debug-configuration.html
