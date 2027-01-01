# Reglas de ingeniería — Rust ERP Platform
## Alcance y autoridad
- Proyecto original. No copiar ni traducir código Odoo/Axelor, assets, XSD o tests. No tocar repositorios externos, ni desplegar, ni publicar sin permiso explícito.
- Nombre Arumbral provisional. No asumir licencia, marca, financiación, responsables ni aprobaciones.
- Leer DOCUMENTO_MAESTRO.md, governance/gates.md, ADR y OpenSpec antes de cada cambio.
- Fase 0 es discovery. G1 baseline y G2 readiness requieren aprobación explícita registrada. Hasta entonces solo propuestas y spikes descartables autorizados por separado. No implementar tareas de foundation-vertical-slice automáticamente.
- G0–G4 por release. Vincular requisitos → ADR/spec → tests → evidencia. No rebajar controles Must. Cambios de alcance mediante CR.
## Arquitectura
- Rust stable, versionado vía rust-toolchain.toml cuando se apruebe; workspace; Axum/SQLx/PostgreSQL y React/TS. Core sin dependencia de UI o adaptadores. No unsafe sin ADR y revisión. No panics/unwrap en paths productivos salvo invariantes justificadas.
- Modelos críticos tipados, decimal exacto, queries parametrizadas; APIs versionadas, DTO separados; transacciones explícitas.
- Denegar por defecto, validar tenant/company y roles/campo/registro/acción en servicio, RLS defensa adicional (non-owner, sin bypass). No exposición de SQL ni eval. No usar IDs de request como autorización.
- Idempotencia, revisión optimista, auditoría y outbox atómicos. No secretos/PII en logs ni commits. Migrations revisadas, expansión/contracción, backup/restore probado.
- Registry determinista, snapshots, dependencias DAG, no modificación in-place de módulos base; conflictos son errores.
- React: componentes propios, AST allowlist, i18n, accesibilidad, no render HTML arbitrario.
## Flujo OpenSpec
1. Verificar versión de CLI, estructura existente y estado gates. No instalar herramientas automáticamente.
2. Crear/actualizar propuesta, diseño, requisitos SHALL y escenarios Given/When/Then, tasks.
3. Revisión de seguridad y tests antes de construir. Tras aprobación registrar build/commit/entorno, cargo fmt/clippy/test, pruebas PostgreSQL de aislamiento, pruebas frontend, contratos, E2E y escaneo; comandos solo cuando existan.
4. No marcar tareas ni pruebas como hechas sin evidencia. No archivar cambio OpenSpec no aprobado.
5. Actualizar ADR, docs y trazabilidad conjuntamente. Revisar dependencias y licencia; conservar historial y procedencia.
## Convenciones
- IDs de módulos namespace.name, IDs estables de campo/vista, SemVer de contratos, migrations versionadas.
- Ramas y commits pequeños, revisión humana de cambios de seguridad, migración y scope; no force push.
- Datos sintéticos en todos los ejemplos. Responder en español; código y nombres técnicos en inglés.
