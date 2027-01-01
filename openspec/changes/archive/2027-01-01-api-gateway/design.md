# Design
See docs/FASE1D.md and docs/architecture/gateway-*.mmd.
## Decisions
- Fail closed on JWT signature, issuer, audience, expiration, typ and unknown kid; trust config only.
- Transaction-local mapping by tenant/issuer/subject, membership by actor and requested company, role plus FORCE RLS.
- Separate command DTOs, idempotent approve in existing UoW. Registry read limited to active generation; typed digest verification and model projection.
- Local development only; no arbitrary SQL/DDL. Contract errors explicit, framework extractor errors documented.
## Risks and mitigations
Token replay within lifetime, stale keys (bounded TTL), concurrent revocation (new transactions blocked), DB credential compromise (process trust), no field-level ACL (limit published descriptors), manual API contract drift (structural checks and future runtime contract tests).
