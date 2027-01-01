# Matriz de trazabilidad
| Control | Implementación | Evidencia actual |
|---|---|---|
| VR-01 fuentes/migraciones | scripts/validate-1k.py | ver reporte source |
| VR-02 Rust y contratos | readiness rust-check/tests/clippy | pendiente |
| VR-03 UI | npm build + Playwright mock | log en evidence |
| VR-04 multiempresa | release_readiness_lab.rs + suite 1J | pendiente PostgreSQL |
| VR-05 metadata/API/workflow | integration-1k.sh | pendiente |
| VR-06 eventos/fallos/OTLP | smoke-rabbit, fault-rabbit, observability-verify | pendiente |
| VR-07 backup restore | backup-restore-1k.sh | pendiente |
| VR-08 SBOM | supply_chain.py | npm lock real; Rust e imágenes pendientes |
| VR-09 ciberseguridad | cargo/npm audit, Gitleaks, Trivy | pendiente |
| VR-10 gate release | readiness.py, package_candidate.py, CI | unit tests; candidato bloqueado |
| VR-11 IDE | .run, RUSTROVER_1K.md | XML estático, importación pendiente |
