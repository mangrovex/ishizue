# Arumbral Core 0.11.0 — Fase 1K
**Verification & Release Readiness**. Proyecto original acumulativo F0–1K, no distribución productiva. RustRover es el IDE principal. La versión del paquete es 0.11.0; los crates conservan sus versiones históricas.
 
## Inicio
Abrir la raíz Cargo.toml en RustRover, seleccionar toolchain estable aprobada, instalar Python 3.11+ con PyYAML y jsonschema, Node/npm, Docker Compose v2 y Chromium Playwright. Leer [guía RustRover](docs/RUSTROVER_1K.md) y [manual 1K](docs/FASE1K.md).
 
    python3 ops/readiness.py --profile source
    cargo generate-lockfile
    cargo check --workspace --locked
 
Revisar Cargo.lock y fijar versiones del toolchain antes de aprobar. Instalar Chromium en apps/arum-web con npx playwright install chromium. Desde copia nueva y Docker local:
 
    python3 ops/readiness.py --profile lab --confirm-disposable-lab
 
No ejecutar contra bases existentes. Para release se requieren además digests aprobados, scanners y un laboratorio fresco; ver [procedimiento](docs/RELEASE_1K.md). No ejecutar limpieza automática ni desplegar. El ZIP es código de ingeniería, no binarios certificados.
 
## Documentos
- [Fase 1J](docs/README_FASE1J.md) y documentación histórica preservada.
- [Trazabilidad](docs/TRACE_1K.md), [validación](docs/VALIDACION_1K.md), [OpenSpec](openspec/changes/verification-release-readiness/).
- [SBOM real npm](docs/evidence/sbom/npm-lock.cdx.json).
