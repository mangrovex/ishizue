# module-manager Specification

## Purpose

Resolve explicitly supplied module versions and restrict changes to additive, compatible updates with immutable version history.

## Requirements
### Requirement: M-02 Dependencies
The manager SHALL validate supplied versions and detect cycles without downloading modules.
#### Scenario: Invalid dependency graph
- **GIVEN** cycle, missing package or unsatisfied SemVer range
- **WHEN** compilation runs
- **THEN** candidate is rejected with error
### Requirement: M-04 Compatibility
Normal publication SHALL permit only additive schema changes, prohibit downgrade and reject version reuse with changed content.
#### Scenario: Same version mutated
- **GIVEN** historical module version with a digest
- **WHEN** same version is published with a different digest after rollback
- **THEN** operation fails and current pointer remains unchanged
