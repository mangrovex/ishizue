| Requisito | Construcción | Verificación |
|---|---|---|
| OIDC | src/auth.ts | oidc.spec.ts (inicio PKCE/callback inválido); IdP real pendiente |
| Contexto / rol | src/App.tsx, GET list_quotations | gateway.spec.ts y tests DB pendientes |
| Lista / form | views/sales.json, src/views.tsx | seller, viewer, búsqueda/paginación |
| Metadatos | src/api.ts, Descriptor | extensión visible deshabilitada; mismatch y ausente |
| Precisión | src/api.ts | cents, int64 inseguro |
| Idempotencia | ScopeWorkspace | retry misma clave, DB pendiente |
| Sesión | App/auth | 401, logout local |
