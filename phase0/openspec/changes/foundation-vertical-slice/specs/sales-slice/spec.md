## ADDED Requirements

### Requirement: SPEC-11 Quotation and order commands
Sales SHALL apply allowed state transitions, authorization, revision and idempotency, generating one order per approved quotation. (REQ-11)

#### Scenario: T-13
- **GIVEN** an A1 seller submits a draft with valid lines
- **WHEN** seller tries approval then supervisor approves
- **THEN** seller denied, supervisor succeeds and exactly one order exists

#### Scenario: T-14
- **GIVEN** two simultaneous approvals with same revision and different keys
- **WHEN** both execute
- **THEN** one order committed, other conflicts or returns authorized prior result

#### Scenario: T-14b
- **GIVEN** same key and same payload already succeeded
- **WHEN** authorized client retries
- **THEN** original result returned without another order

#### Scenario: T-14c
- **GIVEN** same key but changed payload
- **WHEN** client retries
- **THEN** 409 conflict

### Requirement: SPEC-12 Audit and outbox
The transaction SHALL persist domain write, audit, durable event and idempotency result together. (REQ-12)

#### Scenario: T-15
- **GIVEN** failure after order write before commit
- **WHEN** the transaction aborts
- **THEN** no order, success audit or outbox event remains

#### Scenario: T-15b
- **GIVEN** a successful approve and worker crash after delivery before acknowledgement
- **WHEN** worker resumes
- **THEN** event may replay and consumer deduplicates event_id
