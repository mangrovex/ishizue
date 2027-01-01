# Design
See docs/FASE1E.md and ADR-1E-001..003.
- OIDC library only; no home-grown token verification, no token persistence. State transient for callback.
- Same-origin API client with fixed typed DTO and status handling. Backend remains authoritative.
- Context selected by IDs, checked via paginated list, active registry then gates views. Cancel and discard on scope change.
- List/command form generated from local reviewed descriptor, registry descriptor previews disabled. No arbitrary HTML/scripts/SQL.
- Exact cent conversion and safe-int rejection, bounded keyset page. Browser approval retries same key while scope lives.
- Test harness isolated with API interception, production entry tested for PKCE start and invalid callback; full IdP/PostgreSQL integration pending.
