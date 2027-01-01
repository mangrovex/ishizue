## ADDED Requirements

### Requirement: SPEC-01 Provenance and license
The project SHALL record provenance of direct/transitive dependencies and block distribution until license policy is approved. (REQ-01)

#### Scenario: T-01
- **GIVEN** a release candidate has a dependency with unreviewed or incompatible licensing
- **WHEN** release checks execute
- **THEN** distribution is blocked with a component report

#### Scenario: T-01b
- **GIVEN** the authorized legal owner has approved a policy and every dependency satisfies it
- **WHEN** release checks execute
- **THEN** the license gate may be reviewed with a recorded report
