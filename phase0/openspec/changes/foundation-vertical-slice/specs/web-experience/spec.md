## ADDED Requirements

### Requirement: SPEC-09 View compilation
The system SHALL render allowlisted React widgets from an authorized AST, extending using stable node IDs. (REQ-09)

#### Scenario: T-10
- **GIVEN** a valid extension and user permitted its field
- **WHEN** the effective quotation form is fetched
- **THEN** the new field is rendered without modifying the base module

#### Scenario: T-10b
- **GIVEN** a patch target is absent or widget contains arbitrary script
- **WHEN** validation runs
- **THEN** activation rejected and script never executed
