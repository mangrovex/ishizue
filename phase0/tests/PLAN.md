# Evidence and test strategy — no tests executed
Fixture: TA/TB, A1/A2/B1/B2, seller and supervisor, disallowed membership, 2×10.25 USD quote. Each case records build/hash, DB migration revision, registry hash, fixture version, actor, operation, expected/actual, timestamp, evidence artifact and owner. 
| Suite | Cases | Mechanism |
|---|---|---|
| License/dependency & architecture | T-01, T-02 | CI policy and dependency graph review |
| Authentication and authorization | T-03, T-04, T-05 | API integration + direct SQL under app role; reads/list/count/export/reference and pool reuse |
| Persistence / query | T-06, T-07 | PostgreSQL integration and property tests for exact decimals and malformed AST |
| Composition | T-08, T-09, T-10 | deterministic registry permutation, collisions, cyclic refs, UI and injection negative |
| Module lifecycle | T-11, T-12 | staged install and failing migration, dependent uninstall guard |
| Transactions | T-13, T-14, T-15 | concurrency barrier, replay, failure injection, consumer dedup |
| Operation | T-16, T-17 | backup restore, CI security checks |
| UAT | T-18 | full seller/supervisor flow and developer extension, observed adoption |
Proposed load test after functioning spike: fixed dataset 10k contacts, 20k quotes, 20 concurrent synthetic users; measure p50/p95/p99, CPU/RAM, errors and DB saturation; baseline and acceptance negotiated after measurement. No performance claim.
T-19/20 candidate; T-21/22 reserved for later releases, not executable now.
