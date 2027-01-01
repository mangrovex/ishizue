# Change: api-gateway (Fase 1D)
## Why
Conectar clientes a las capacidades persistentes y declarativas ya diseñadas sin degradar las fronteras multiempresa.
## What Changes
- Axum, REST versionado, OpenAPI 3.1; endpoints comerciales y metadata de solo lectura.
- Verificación JWT de access token con OIDC discovery; mapeo persistente local y reglas RLS.
- Migración incremental 0004, pruebas negativas y guía lab en puerto separado.
## Impact
Crates: arum-api, arum-persistence (adaptación Principal y active_metadata); arum-metadata no se modifica. Kernel ABI 0.3.0. Fases previas preservadas. No producción, no OAuth client ni UI.
