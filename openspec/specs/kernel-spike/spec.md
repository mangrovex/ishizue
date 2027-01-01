# kernel-spike Specification

## Purpose

Validate deterministic metadata composition and scoped quotation approval in an experimental in-memory kernel using synthetic actors.

## Requirements
### Requirement: Deterministic metadata composition
The compiler SHALL return equal snapshots for equivalent package orderings and reject missing dependencies, cycles and conflicts.
#### Scenario: Input permutation
- **GIVEN** core and extension with declared dependency
- **WHEN** compiler receives either order
- **THEN** effective model snapshot equals and base remains unchanged
#### Scenario: Invalid extension
- **GIVEN** previous snapshot and conflicting field
- **WHEN** compilation of candidate fails
- **THEN** previous snapshot remains unchanged

### Requirement: Scoped commercial transition simulation
The store SHALL enforce scope and role for the approve action, exact integer minor units, revision and replay.
#### Scenario: Supervisor approval
- **GIVEN** a pending quote priced 2 x 1025 minor units and authorized supervisor
- **WHEN** approve and replay with same key
- **THEN** one order for 2050 minor units, one audit, one event
#### Scenario: Cross-scope request
- **GIVEN** a quote and supervisor from another company or tenant
- **WHEN** read or approve is called
- **THEN** no record is accessible and no event created
#### Scenario: Injected failure
- **GIVEN** pending quote
- **WHEN** the simulator fails before assignment of the new Store
- **THEN** old state remains unchanged, without order, audit or outbox
