## ADDED Requirements

### Requirement: SPEC-06 Typed persistence
Critical domain data SHALL reside in relational tables with scoped constraints and exact decimal calculation. (REQ-06)

#### Scenario: T-06
- **GIVEN** two units at 10.25 USD
- **WHEN** the quotation total is computed on the server
- **THEN** total is exactly 20.50 (no binary float)

#### Scenario: T-06b
- **GIVEN** a partner belongs to a different disallowed company
- **WHEN** a quotation references it
- **THEN** validation or scoped FK rejects and no row is created

### Requirement: SPEC-07 Bounded query engine
Filter identifiers and operators SHALL be allowlisted and values bound; policy applies before paging and counts. (REQ-07)

#### Scenario: T-07
- **GIVEN** unknown field, oversized filter or SQL-like input
- **WHEN** a list request is sent
- **THEN** invalid AST rejected or value interpreted only as literal; no unauthorized row

#### Scenario: T-07b
- **GIVEN** valid authorized filter and 150 records
- **WHEN** page size 100 is requested
- **THEN** no more than 100 scoped rows and stable cursor returned

### Requirement: SPEC-08 Registry and extension
The runtime SHALL compose a deterministic immutable registry from versioned packages and reject cycles, missing refs and conflicts before activation. (REQ-08)

#### Scenario: T-08
- **GIVEN** two compatible modules with declared dependencies
- **WHEN** they are supplied in different orders
- **THEN** effective snapshot hash matches

#### Scenario: T-09
- **GIVEN** two modules patch the same field incompatibly or create a computed dependency cycle
- **WHEN** activation is planned
- **THEN** plan fails and prior generation stays active

### Requirement: SPEC-10 Module lifecycle
The system SHALL resolve dependency versions, stage migrations and activate a generation only following successful validation. (REQ-10)

#### Scenario: T-11
- **GIVEN** a missing dependency or incompatible range
- **WHEN** installation is requested
- **THEN** the plan reports conflict without installing

#### Scenario: T-12
- **GIVEN** a staged migration fails mid-operation
- **WHEN** activation is requested
- **THEN** prior generation remains active or deployment is blocked pending safe recovery; no partial registry advertised

#### Scenario: T-12b
- **GIVEN** an installed module has dependent active modules
- **WHEN** deactivation requested
- **THEN** deactivation blocked
