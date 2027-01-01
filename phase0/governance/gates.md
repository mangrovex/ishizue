# KAIROS — control adaptado a producto
Referencia: KAIROS Manual Maestro Entrega 09, rev 0.10 (24 diciembre 2026), y skill odoo-scope-governance. QG son quality gates del manual; G son autorizaciones transversales. No se sustituyen.
| Gate | Criterios / evidencia | Autoridad propuesta | Estado al 31/12 |
|---|---|---|---|
| G0 Discovery / QG-00 | problema, evidencia, riesgos y restricciones; sponsor por confirmar | líder + dueño | READY FOR REVIEW |
| G1 Scope Baseline / QG-01/02 | visión, BRD/BBP proporcional, MoSCoW, capacidad, exclusiones, objetivos y aceptación | sponsor + PO | NOT READY |
| G2 Engineering / QG-03 y siguientes | ADR, contracts, OpenSpec, amenazas, decisión licencia, spike autorizado y plan probado | arquitectura + PO + seguridad | NOT READY |
| G3 Acceptance | E2E, UAT, migración, controles, ADKAR, defectos y residual | PO + QA + seguridad | NOT READY |
| G4 Go-live | cutover, rollback, recuperación, monitoreo, soporte, aprobación | sponsor + operación | No-Go (no hay producto probado) |
Conservar QG-00–09 en plan definitivo, mapear cada uno según fase real del manual; esta tabla no afirma equivalencia completa.
## Acta editable por gate
Proyecto: Rust ERP | release: foundation-0.1 | baseline: draft-0.1
Gate: ___ | información revisada: ___ | IDs y versiones: ___ | evidencia: ___
Decisión (pendiente/aprobado/rechazado): ___; autoridad: ___; fecha: ___; riesgo residual aceptado: ___; acciones/plazos: ___; firma/referencia: ___.
## Change request
CR-ID; solicitante; motivación; baseline afectada; impacto en negocio/datos/arquitectura/seguridad/costo/capacidad/fecha/test; alternativas; recomendación; autoridades; decisión; fecha; evidencia. No confundir defecto con cambio del alcance.
