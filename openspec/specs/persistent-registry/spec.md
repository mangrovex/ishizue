# persistent-registry Specification

## Purpose

Publish and roll back tenant-scoped metadata snapshots atomically with revision checks, audit history and PostgreSQL row-level security.

## Requirements
### Requirement: M-05 Transactional registry
Publishing SHALL commit generation, pointer, artifact history and audit atomically with revision CAS. Rollback SHALL create a new revision pointing to prior tenant generation without deleting history.
#### Scenario: Concurrent publication
- **GIVEN** two candidates with same expected revision and changed snapshot
- **WHEN** both publish
- **THEN** one succeeds and one conflicts; registry remains consistent
#### Scenario: Metadata rollback
- **GIVEN** generations 1 and 2, active revision 2
- **WHEN** authorized administrator rolls back to generation 1
- **THEN** active pointer generation 1 with revision 3 and preserved history
### Requirement: M-06 Tenant administration
The registry SHALL isolate tenant-scoped metadata by authorization and FORCE RLS using dedicated non-owner role.
#### Scenario: Cross-tenant access
- **GIVEN** admin tenant 2 with transaction scoped to tenant 2
- **WHEN** raw SELECT or INSERT targets tenant 1
- **THEN** no tenant 1 records returned and insert fails
