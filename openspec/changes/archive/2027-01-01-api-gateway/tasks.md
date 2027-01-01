## 1. Implementation
- [x] Axum gateway and explicit DTO
- [x] OIDC discovery, JWT verification and bounded key refresh
- [x] Persistent identity mapping and membership UoW integration
- [x] Migration 0004 and read-only active metadata RLS
- [x] OpenAPI contract and negative test source
## 2. Verification and gates
- [x] Document architecture, ADR, trace and lab workflow
- [x] Resolve and verify the existing Cargo.lock, compile and run Clippy, and record the formatting check failure.
- [x] Track the pending release-source Cargo.lock commit in verification-release-readiness.
- [x] Run workspace tests and the 1B, 1C and 1D PostgreSQL integration tests in a fresh lab.
- [x] Validate OpenSpec, the OpenAPI 3.1 document and the exercised live HTTP responses.
- [x] Interoperate with a local HTTPS OIDC provider and verify key rotation, local access revocation, expiration, discovery timeout and diagnostic load.
- [x] Record release follow-ups for the target IdP, user flow, representative load and independent security assessment in verification-release-readiness.
- [x] Review licensing, notice provenance and the dependency audit for the gateway.
- [x] Record experimental closure approval and acceptance of the documented limitations before archive.
