# declarative-application-engine Specification

## Purpose

The declarative application engine lets authorized operators install tenant catalogs and lets application users work with role-filtered views, records and bounded actions within their company scope.

## Requirements
### Requirement: Persistent application catalog
The system SHALL validate and install one immutable catalog v1 per tenant by an authorized metadata operator.
#### Scenario: Invalid definition
- **WHEN** a catalog contains unknown keys, invalid references or action expressions
- **THEN** the installer rejects it before persistence
### Requirement: Declarative views and menus
The service SHALL expose only the role-filtered catalog and render menus, form and list from it.
#### Scenario: Hidden field
- **WHEN** a viewer accesses a model with restricted cost
- **THEN** the catalog and record omit that field
### Requirement: Field security
The ORM SHALL reject unknown, hidden and non-writable fields submitted by a caller.
#### Scenario: Direct state modification
- **WHEN** a seller attempts to write confirmed directly
- **THEN** the command is denied
### Requirement: Bounded actions and rules
The engine SHALL evaluate only declared typed constraints and eq/gte conditions.
#### Scenario: Confirm request
- **WHEN** a supervisor invokes confirm with current revision and conditions hold
- **THEN** the engine sets confirmed and persists revised record and audit in one transaction
### Requirement: Dynamic record isolation
The ORM SHALL use parameterized SQL and transaction-local scope with RLS and revision checks.
#### Scenario: Stale revision
- **WHEN** an authorized caller edits a record using a stale revision
- **THEN** return conflict without updating record or audit
#### Scenario: Cross company
- **WHEN** a user without active membership requests a different company
- **THEN** no records or definition are returned
