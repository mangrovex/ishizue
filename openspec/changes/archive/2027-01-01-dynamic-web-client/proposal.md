# Change: dynamic-web-client
## Why
Probar una interfaz original gobernada por metadatos sobre el gateway y separada del dominio.
## What changes
React + TypeScript/Vite, OIDC public client PKCE, contexto multiempresa, vista declarativa local de cotizaciones, motor de descriptores activos, Playwright y GET paginado de cotizaciones.
## Impact
apps/arum-web, apps/arum-api, arum-persistence, contrato OpenAPI y docs. Sin cambios a migraciones, módulos o kernel ABI 0.3.0. No producción ni CRUD dinámico, no publicación de módulos por browser.
