# event-integration Specification

## Purpose

Event integration delivers committed business events within a provisioned company scope, coordinates bounded retries and deduplication, and supports authorized notifications and automatic workflow escalations.

## Requirements
### Requirement: publicacion transaccional
The system SHALL enqueue an immutable scoped event in the same transaction as a sales order event or workflow event.
#### Scenario: rollback
- **WHEN** the domain transaction rolls back
- **THEN** neither its domain event nor its integration outbox is committed.
#### Scenario: ambiguous confirmation
- **WHEN** a worker loses the broker confirm
- **THEN** the leased event may be published again after expiry, always with the same ID.
### Requirement: isolation
The worker SHALL operate exclusively within a provisioned tenant/company bound to its SQL login, with forced RLS.
#### Scenario: foreign event
- **WHEN** a message references a different scope or differs from the local outbox
- **THEN** the consumer rejects it without requeue and creates no inbox or webhook.
### Requirement: durable inbox
The consumer SHALL persist inbox identity and conditional webhook job atomically before acknowledging the broker.
#### Scenario: redelivery
- **WHEN** identical event is received twice
- **THEN** exactly one inbox and at most one webhook job exist.
### Requirement: bounded retry
The worker SHALL use token-fenced leases, bounded attempts, explicit terminal dead states and broker dead-letter routing.
#### Scenario: exhausted lease
- **WHEN** the fifth lease expires without a conclusive outcome
- **THEN** the record becomes dead and is not claimed automatically.
### Requirement: authenticated webhooks
The worker SHALL send only to an operator-approved HTTPS endpoint pinned to a public IPv4 using HMAC-SHA256 over the transmitted bytes, timestamp and event ID.
#### Scenario: default
- **WHEN** no endpoint is configured
- **THEN** no HTTP request or webhook job is issued.
#### Scenario: transient failure
- **WHEN** a webhook returns 429, 408, 5xx or transport error
- **THEN** it is retried within the bounded budget.
### Requirement: SLA escalation
The worker SHALL perform only overdue transitions explicitly marked automatic and valid without business actions or separation prerequisites.
#### Scenario: concurrent action
- **WHEN** a human and worker contend for a workflow revision
- **THEN** only one CAS succeeds and the losing transaction cannot leave partial record changes.
#### Scenario: automatic history
- **WHEN** the worker escalates
- **THEN** the log contains actor_kind=system, actor_id=NULL, and the record revision remains unchanged.
