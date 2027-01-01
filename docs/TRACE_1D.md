# Trazabilidad 1D
| Requisito | Construcción | Evidencia prevista |
|---|---|---|
| Token verificado | apps/arum-api/src/oidc.rs | fixtures positivas y negativas, provider real pendiente |
| Scope multiempresa | 0004, Principal/UoW | gateway_identity_scope_commands_and_metadata, postgres_lab |
| Comando atómico | handlers + approve_inner | replay e integration tests 1B |
| Metadatos activos | active_metadata, snapshot/model | integración listado/ausencia/cruce tenant; corrupción pendiente |
| OpenAPI | contracts/api/openapi.yaml | estructura y rutas; contrato runtime pendiente |
| Gobierno | AGENTS, ADR, OpenSpec | revisión G1/G2 pendiente |
