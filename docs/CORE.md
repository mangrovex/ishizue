# ishizue 0.12.0 — Fase 2A
Business Foundation Engine. El CLI de metadatos es `izu`. Proyecto original acumulativo F0–2A. RustRover + Codex + OpenSpec.

    cargo run --locked -p arum-meta-cli --bin izu -- --help
 
## Alcance
Núcleo empresarial tipado Rust, persistencia SQLx/PG, cinco operaciones REST OIDC y perfiles país EC/US. Ficha empresa, sucursal, tercero (cliente/proveedor), categoría, unidad, producto. Sin impuestos ni facturación; no se modifica el aprovisionamiento de tenants. El web client previo permanece intacto; nuevas pantallas dinámicas pendientes.
 
## Inicio RustRover
Abrir esta raíz Cargo.toml. Configurar Rust estable aprobado, Python 3.11+ con PyYAML y jsonschema, Node/npm, Docker Compose v2, Chromium para pruebas. Ver docs/RUSTROVER_2A.md.
 
    python3 ops/readiness.py --profile source
    cargo generate-lockfile
    cargo check --workspace --locked
    cargo test -p arum-foundation --locked
 
No iniciar con base existente. Revisar Cargo.lock y toolchain, instalar navegador de Playwright en apps/arum-web (npx playwright install chromium). En copia fresca exclusivamente:
 
    python3 ops/readiness.py --profile lab --confirm-disposable-lab
 
Lab arumbral-phase2a-lab, puertos 55442 y 5682. No conectar webhook externo ni datos reales. Para probar API con IdP autorizado, consultar docs/RUSTROVER_2A.md y examples/foundation/requests.http. El paquete es desarrollo, no liberación certificada.
 
## Documentos
- docs/FASE2A.md, docs/TRACE_2A.md, docs/VALIDACION_2A.md y docs/RUSTROVER_2A.md
- openspec/changes/business-foundation-engine
- docs/architecture/ADR-2A-001.md y ADR-2A-002.md; diagramas Mermaid.
- docs/RELEASE_1K.md conserva procedimiento histórico; para 2A usar puerto y nombre lab actual, runner 0.12.0 y evidencia 2A nueva. El release exige todos los controles 1K más nuevas pruebas.
- [Imágenes y preflight de release](docs/RELEASE_1K_CANDIDATE_IMAGES.md).
- [Hoja de ruta funcional de ishizue](docs/ROADMAP_ERP.md).
- [CRM · Oportunidad a cotización](docs/CRM_OPPORTUNITY_QUOTATION.md).
- [Sitio en inglés](https://mangrovex.github.io/ishizue/) · [Sitio en español latinoamericano](https://mangrovex.github.io/ishizue/es-419/).

## Licencia

El código propio de ishizue está bajo la [licencia MIT](LICENSE). Los componentes de terceros conservan sus licencias y avisos.
