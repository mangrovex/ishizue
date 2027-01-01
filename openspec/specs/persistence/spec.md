# persistence Specification

## Purpose

Define versioned PostgreSQL persistence, transactional quotation approval, replay behavior and provisioning of the disposable laboratory.

## Requirements
### Requirement: P-01 Versioned schema
The adapter SHALL apply versioned migrations with a separate migration role and scoped composite keys.
#### Scenario: New local database
- **GIVEN** initialized lab roles
- **WHEN** SQLx runs migrations twice
- **THEN** schema is initialized and second invocation validates applied migrations without duplicating schema
### Requirement: P-04 Atomic approval
The Unit of Work SHALL commit approval, order, audit, outbox and idempotency as a single unit.
#### Scenario: Concurrent retry
- **GIVEN** a pending quote and supervisor
- **WHEN** two approvals use the same key and payload
- **THEN** each returns the same order and exactly one order, audit and outbox entry exist
### Requirement: P-05 Rollback
The command SHALL roll back on a failure before commit.
#### Scenario: After order insert
- **GIVEN** a pending quote
- **WHEN** injected fault occurs after order insert
- **THEN** quote remains pending and no order, audit, outbox or replay row persists
### Requirement: P-06 Lab provisioning
The local lab SHALL use generated secrets, loopback binding and explicit commands.
#### Scenario: Existing environment
- **GIVEN** an existing .env
- **WHEN** generation is repeated
- **THEN** existing secrets are not overwritten
