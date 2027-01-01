# platform-operations Specification

## Purpose

Platform operations provides bounded telemetry, readiness checks, incident tracking, controlled recovery, and verification gates for operating and releasing the platform.

## Requirements
### Requirement: safe telemetry
The platform SHALL emit bounded operation and outcome telemetry only when explicitly enabled.
#### Scenario: sensitive request
- **WHEN** an authenticated request includes a token, IDs or payload
- **THEN** only bounded operation and outcome values reach OTLP, not request data.
#### Scenario: collector outage
- **WHEN** the local collector is unavailable
- **THEN** domain processing does not depend on exporter success.
### Requirement: readiness
The API SHALL distinguish liveness from readiness with a bounded dependency check.
#### Scenario: database unavailable or stale JWKS
- **WHEN** SELECT 1 fails or cached keys expire
- **THEN** readiness returns 503 and no diagnostic details; liveness remains independent.
### Requirement: alerting and incident lifecycle
The platform SHALL provide local Prometheus alerts and a deduplicated operator incident ledger.
#### Scenario: repeated active alert
- **WHEN** an operator imports an identical recognized active alert
- **THEN** the existing open or acknowledged incident is retained.
#### Scenario: closure
- **WHEN** a recognized incident has been acknowledged and recovery confirmed by operator
- **THEN** manual resolution records actor, time, action and controlled reason.
### Requirement: safe recovery
The worker SHALL apply bounded timeouts and a local restart budget without replaying domain writes.
#### Scenario: ambiguous publish
- **WHEN** confirm or processing deadline expires
- **THEN** worker exits and existing fenced leases allow recovery; duplicate deliveries remain possible.
### Requirement: delivery gate
CI SHALL run source, build, test, integration and candidate checks without deploying.
#### Scenario: missing reviewed dependency lock
- **WHEN** manual candidate workflow lacks Cargo.lock
- **THEN** release gate fails, with no candidate publication.
