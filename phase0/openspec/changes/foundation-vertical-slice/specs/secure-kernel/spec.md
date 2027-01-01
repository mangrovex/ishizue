## ADDED Requirements

### Requirement: SPEC-02 Execution context
The kernel SHALL construct an immutable execution context from verified identity, membership and registry generation. (REQ-02)

#### Scenario: T-02
- **GIVEN** an authenticated permitted member
- **WHEN** the dispatcher invokes an action
- **THEN** the same actor, scope and generation flow to policy and transaction

#### Scenario: T-02b
- **GIVEN** a module depends on its own downstream consumer
- **WHEN** dependency validation runs
- **THEN** the cycle is rejected

### Requirement: SPEC-03 Identity and membership
The system SHALL validate token issuer, audience, expiry and signature and validate requested company against memberships. (REQ-03)

#### Scenario: T-03
- **GIVEN** a signed valid token and active membership
- **WHEN** the user selects a permitted company
- **THEN** authorized actions can proceed

#### Scenario: T-03b
- **GIVEN** an expired token or forged company header
- **WHEN** an API call is attempted
- **THEN** access is denied before transaction

### Requirement: SPEC-04 Tenant and company isolation
Every tenant-scoped query and mutation SHALL enforce both app policy and DB row-level protections under a restricted role. (REQ-04)

#### Scenario: T-04
- **GIVEN** user A from TA/A1 and record B from TB/B1 or TA/A2
- **WHEN** A reads, counts, updates, exports or references B via API or scoped SQL
- **THEN** B remains inaccessible and unchanged without revealing data

#### Scenario: T-04b
- **GIVEN** a pooled connection used for TA
- **WHEN** the next transaction lacks scope or uses TB
- **THEN** no TA scope remains and missing scope denies

#### Scenario: T-04c
- **GIVEN** a valid A1 member and A1 record
- **WHEN** permitted read is requested
- **THEN** the record is returned

### Requirement: SPEC-05 Field and action permissions
The system SHALL deny unauthorized fields and commands regardless of view visibility or caller. (REQ-05)

#### Scenario: T-05
- **GIVEN** a user lacks review field and approve permission
- **WHEN** metadata, list, direct endpoint or write payload is requested
- **THEN** restricted field is absent/rejected and approve denied

#### Scenario: T-05b
- **GIVEN** a supervisor has the required policy and owns the permitted record scope
- **WHEN** the command is requested
- **THEN** policy permits execution subject to invariants
