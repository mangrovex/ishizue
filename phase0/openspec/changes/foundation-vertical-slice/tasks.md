# Tasks (draft, do not execute before gates)
## 0. Governance
- [ ] 0.1 Confirm scope, sponsor, legal policy, name, capacity, and G1/G2 evidence. REQ-01, T-01.
- [ ] 0.2 Confirm Rust/CLI versions, dependency compatibility, CI policy and topology. ADR-001–012.
## 1. Foundation
- [ ] 1.1 Create Cargo workspace and typed context/ports. REQ-02, T-02.
- [ ] 1.2 Identity/OIDC, membership, RLS migration/app role, negative tests. REQ-03/04/05, T-03–05.
- [ ] 1.3 Scoped persistence, money, filters and constraints. REQ-06/07, T-06/07.
## 2. Metadata and modules
- [ ] 2.1 Registry compiler, canonicalization, dependency DAG, extensions and collision tests. REQ-08, T-08/09.
- [ ] 2.2 Manifest lifecycle, migrations and staging failure tests. REQ-10, T-11/12.
- [ ] 2.3 API metadata and React form/list renderer, view patches. REQ-09, T-10.
## 3. Sales vertical
- [ ] 3.1 Contacts, products, quotations, approval, order uniqueness, idempotency. REQ-11, T-13/14.
- [ ] 3.2 Atomic audit/outbox, retry and replay. REQ-12, T-15.
- [ ] 3.3 Extension module adding review field, validator, view node and command without base modification.
## 4. Evidence
- [ ] 4.1 CI checks, threat tests, secret/dependency scan and restore. REQ-13, T-16/17.
- [ ] 4.2 Run E2E and UAT, record ADKAR evidence. REQ-14, T-18.
- [ ] 4.3 Review G3/G4 independently. Do not deploy without approval.
