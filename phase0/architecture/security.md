# Threat boundaries and guardrails
Actors: browser (untrusted), authenticated member (not globally trusted), API (policy enforcement point), registry publisher (privileged separate identity), worker (service principal), DB (defense-in-depth), CI/dependencies (supply-chain trust).
- Tenant/company set from verified membership; re-evaluate revocation before high-risk actions; reject forged headers, tokens, membership IDs. For dedicated deployments use still tenant-aware DB role.
- All scoped tables: NOT NULL tenant, compound UNIQUE/FK; FORCE RLS where applicable; DB sessions never use owner/superuser/BYPASSRLS; background jobs use restricted scope; migrate with separate credential.
- RLS session attributes are trusted only when set by server transaction. No tenant arbitrary SQL or DB credentials. Test actual app role, wrong/no context and connection reuse.
- API rate/size limits; bounded filters and page sizes; parameterized values and allowlisted identifiers. Reject unknown fields and state mutations via generic endpoint. Deny unsafe metadata, script tags, arbitrary URLs, eval.
- OIDC issuer/audience/expiry/signature validation plus key rotation; MFA at provider; browser token/session approach pending threat review. CSRF for cookie session, strict CORS, CSP and no secrets in frontend.
- Audit records append-only for app role; external archival and tamper evidence future. Audit actor, scope, action, prior/new revisions, result, request ID, timestamp; redact sensitive fields. Denial audit outside failed business transaction in controlled security log.
- Signed releases, locked dependency versions, SBOM, CVE/license scan; exception formally documented; least privilege runtime and CI. Backups encrypted, restore test and rollback runbook; no secret values in docs.
- Authorization, business validation, and tenant boundary checked for integrations and future AI. Human approval binds actor, tenant, command and digest; re-check at execution.
