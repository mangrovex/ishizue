# Verification & Release Readiness
## Why
F0–1J requiere un gate acumulativo antes del desarrollo funcional ERP.
## What Changes
- Automatizar validación de fuentes, Rust, web, integración PostgreSQL/RabbitMQ, resiliencia y restauración.
- Inventario CycloneDX real, escaneos, locks revisados y candidato técnico condicionado.
- RustRover como IDE oficial; evidencia y autorización diferenciadas.
## Impact
No cambia contratos públicos ni migraciones 0001–0008. Cambia pipeline y entorno lab. No despliega. Las pruebas aún pendientes bloquean release.
