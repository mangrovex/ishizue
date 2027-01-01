# isolation Specification

## Purpose

Enforce tenant and company isolation for PostgreSQL runtime operations with active membership, transaction-local scope and row-level security.

## Requirements
### Requirement: P-02 Scope validation
Runtime SHALL derive role from an active membership and enforce tenant and company on each command.
#### Scenario: Different company or tenant
- **GIVEN** a quote and separate valid memberships
- **WHEN** a different scope attempts read or mutation
- **THEN** no record is visible or altered
### Requirement: P-03 Database defense
Runtime tables SHALL use FORCE RLS and restricted grants; scope settings SHALL be transaction-local.
#### Scenario: Raw application credential without scope
- **GIVEN** connection with app role and no scope
- **WHEN** query lists quotations
- **THEN** zero rows returned
#### Scenario: Cross-scope write and reused connection
- **GIVEN** local scope set in transaction
- **WHEN** INSERT crosses scope, then transaction rolls back and connection is reused
- **THEN** INSERT denied and subsequent unscoped query sees zero rows
