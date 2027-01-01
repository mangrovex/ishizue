## ADDED Requirements

### Requirement: SPEC-13 Continuity and delivery security
The delivery process SHALL maintain dependency/security evidence and restore an encrypted backup to an isolated environment. (REQ-13)

#### Scenario: T-16
- **GIVEN** a verified test backup and recovery plan
- **WHEN** an isolated restore is executed
- **THEN** counts, relationships, audit and version reconcile; RPO/RTO measured

#### Scenario: T-17
- **GIVEN** a committed secret or unresolved critical vulnerability is detected
- **WHEN** CI security checks run
- **THEN** release is blocked and remediation registered

### Requirement: SPEC-14 End-to-end and adoption
The release SHALL demonstrate the complete authorized sales flow and extension scenario with recorded operator/developer acceptance. (REQ-14)

#### Scenario: T-18
- **GIVEN** a synthetic deployment with two tenants and extension package
- **WHEN** operator creates, submits, supervisor approves and dev installs valid extension
- **THEN** order, audit and event are correct; cross-scope attempts denied; operator and developer outcomes recorded
