# security-governance Specification

## Purpose

Security governance enforces scoped authorization and separation of duties, records committed governance events, and defines how operators manage access and credential sources.

## Requirements
### Requirement: Mandatory permission
The platform SHALL enforce a typed permission in every human UnitOfWork after resolving active membership.
#### Scenario: deny precedence
- **WHEN** baseline grants operation but actor has persisted denial
- **THEN** operation fails before accessing business data.
#### Scenario: unauthorized role
- **WHEN** no valid active membership exists
- **THEN** operation fails closed.
### Requirement: contextual sales authorization
The system SHALL require quotation owner for submission, distinct approval actor, and configured limit.
#### Scenario: amount exceeds limit
- **WHEN** supervisor attempts to approve above limit
- **THEN** no order, audit approval or outbox event is committed.
#### Scenario: replay after revoke
- **WHEN** previous successful approval is replayed after permission revocation
- **THEN** it is denied before returning order.
### Requirement: scoped administration
The system SHALL bind governor and auditor separately to a trusted company scope and deny cross-scope operations.
#### Scenario: cross-company policy
- **WHEN** governor writes restriction in another company
- **THEN** PostgreSQL RLS rejects it.
### Requirement: transactional audit
The system SHALL capture scoped quotation, dynamic audit, workflow event, membership and restriction changes atomically.
#### Scenario: rollback
- **WHEN** domain or policy transaction rolls back
- **THEN** no corresponding event commits.
#### Scenario: unauthorized audit mutation
- **WHEN** app, worker, governor or auditor attempts ledger mutation
- **THEN** grants/RLS prohibit it.
### Requirement: secret sources
Runtime credentials SHALL be read from exactly one env or private file source.
#### Scenario: unsafe secret
- **WHEN** both sources present, file not regular/has group access or final path symlink
- **THEN** startup fails without printing value.
### Requirement: engineering workflow
The repository SHALL contain secret-free RustRover configuration and security test gates.
#### Scenario: missing runtime
- **WHEN** Cargo, DB or scanners cannot execute
- **THEN** evidence identifies pending checks.
