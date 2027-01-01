## Implementation
- [x] React shell + typed API client
- [x] OIDC code + PKCE adapter
- [x] Scoped keyset list and OpenAPI extension
- [x] Declarative operational form/list and descriptor preview
- [x] Scope cleanup, error and monetary handling
- [x] Playwright tests and governance docs
## Verification
- [x] TypeScript and production Vite build. 27 Playwright fixture tests passed.
- [x] npm advisory snapshot and static migration and contract checks.
- [x] Locked Rust compilation and PostgreSQL RLS for the new GET and previous flows in a fresh lab.
- [x] Browser-to-DB flow with local HTTPS IdP, real code exchange, local logout, expiry and JWKS rotation.
- [x] OpenAPI 3.1 validation and OpenSpec CLI strict validation.
- [x] Inventory declared licenses for installed frontend dependencies.
- [x] Record the human approval of the experimental scope and residual risks before syncing and archiving.

Release verification is tracked by [gate 1K](../../verification-release-readiness/tasks.md) after experimental closure.
