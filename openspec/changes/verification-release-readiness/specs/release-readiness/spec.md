## ADDED Requirements
### Requirement: VR-01 Source and test integrity
The system SHALL record reproducible source checks and classify each selected stage independently.
#### Scenario: Partial verification
- **WHEN** only source or web profile runs
- **THEN** no technical release candidate SHALL be authorized.
### Requirement: VR-02 Integrated lab
The system SHALL require fresh isolated local lab, locked Rust, real repository roles, integration, failure recovery, telemetry and restoration.
#### Scenario: Existing lab
- **WHEN** credentials or lab resources already exist
- **THEN** preflight SHALL stop without deleting resources.
### Requirement: VR-03 Supply chain
The system SHALL generate CycloneDX from actual locks and approved digest images and block on failed scanners or missing inventory.
#### Scenario: Unpinned dependency or image
- **WHEN** Cargo.lock or approved image digest lock is absent
- **THEN** candidate SHALL remain blocked.
### Requirement: VR-04 Release gate
The system SHALL require all 21 stages PASS and unchanged source for technical candidate; human approval SHALL be separate.
#### Scenario: Nonpassing result
- **WHEN** a stage is FAIL, BLOCKED, NOT_RUN or RUNNING
- **THEN** candidate generation SHALL fail.
### Requirement: VR-05 Private evidence
The system SHALL keep raw logs and reports private and SHALL NOT package lab credentials.
#### Scenario: IDE
- **WHEN** configs are shared
- **THEN** they contain no secrets and actual IDE import remains a distinct acceptance check.
