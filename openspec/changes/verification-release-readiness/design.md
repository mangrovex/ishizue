# Design
## Decisions
Perfiles source/web/lab/release, estado de etapas por exit code, evidencia privada, hash de fuentes, locks verificados y candidato no firmado. Lab desechable exclusivamente con Docker local y credenciales aleatorias. SBOM npm desde lock, Syft Rust e imágenes, Gitleaks/Trivy y auditorías. Sin modificación de migraciones previas. Ver docs/architecture/ADR-1K-001.md, ADR-1K-002.md y release-readiness.mmd.
## Risks
Acceso DBA/runner, supply chain, fallos de red, falsas evidencias, exposición de logs. Mitigación: aislamiento, revisión humana, inventario real, fail closed, no deploy y reportes privados. IdP externo, carga, licencias y firma son aceptación separada.
