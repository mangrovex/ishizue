# workflow-process-engine Specification

## Purpose

The workflow process engine governs the lifecycle of company-scoped records through role-based tasks, deadlines, separation of duties, and audited transitions.

## Requirements
### Requirement: Workflow publication
The system SHALL validate an immutable acyclic workflow against the application catalog.
#### Scenario: Invalid graph
- **WHEN** a cycle, unreachable state, invalid action or bypassable separation predecessor is declared
- **THEN** publication is rejected
### Requirement: Start and isolation
The service SHALL start one instance per scoped record with current record revision.
#### Scenario: Direct command bypass
- **WHEN** a caller tries direct action of a governed model or edits a started record
- **THEN** the service denies the operation
### Requirement: Segregated transitions
The workflow engine SHALL enforce state, current role and distinct required previous actors.
#### Scenario: Same reviewer attempts final approval
- **WHEN** the reviewer requests approve after initial review
- **THEN** deny without state change
### Requirement: Task and SLA
The engine SHALL maintain a role task with deadline from server clock for each nonterminal state.
#### Scenario: Explicit escalation
- **WHEN** a valid escalation action is requested before its due time
- **THEN** reject; after due time allow only if role and revision pass
### Requirement: Atomic event
The service SHALL commit record, instance and audit events atomically with CAS.
#### Scenario: Stale revision
- **WHEN** a valid actor sends an older revision
- **THEN** reject without duplicate event
### Requirement: Workflow client
The web client SHALL show role task queue, graph summary and server-projected transitions.
#### Scenario: Restricted action
- **WHEN** the service omits second approval from reviewer response
- **THEN** no approval control is shown

### Requirement: Task inbox filters and source records
The system SHALL show active workflow tasks for the authenticated member role and active company, filter overdue tasks before pagination using database time, and use current server permissions and revision to open or act on a task.
#### Scenario: Deadline filter
- **WHEN** a member requests overdue-only tasks
- **THEN** the page contains only matching role tasks with an elapsed deadline in that company
#### Scenario: Open original record
- **WHEN** a member opens the record from a task
- **THEN** the client uses the scoped application read and displays only projected fields
#### Scenario: Revoked permission or stale revision
- **WHEN** a member loses access or the selected task revision changes before an action
- **THEN** the action fails and the client discards stale action controls
#### Scenario: Different company or tenant
- **WHEN** a member opens a task from another company or tenant
- **THEN** the service denies access or returns no matching task in the member's authorized scope
