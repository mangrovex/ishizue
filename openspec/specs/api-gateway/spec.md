# api-gateway Specification

## Purpose

Expose scoped sales operations and active metadata over a versioned API that verifies OIDC access tokens before authorizing business requests.

## Requirements
### Requirement: Verified access token
The gateway SHALL require a cryptographically verified RS256 access token from the configured issuer and audience on all business and metadata routes.
#### Scenario: Reject token substitution
- **WHEN** an ID token, missing token, invalid signature, unknown kid, wrong issuer/audience or expired token is submitted
- **THEN** the gateway returns 401 and SHALL NOT invoke business persistence
### Requirement: Company scope authorization
The service SHALL resolve an active local subject mapping and active company membership inside the same transaction, enforcing role and RLS.
#### Scenario: Cross company or tenant
- **WHEN** an authenticated mapped user requests a company or tenant without active membership
- **THEN** the service returns 403 without returning records
#### Scenario: Role enforcement
- **WHEN** a viewer attempts creation or a seller attempts approval
- **THEN** the service rejects the command
### Requirement: Atomic approval
The gateway SHALL delegate approval to the existing transaction, revision check and idempotency contract.
#### Scenario: Replay
- **WHEN** a supervisor retries the same approval key and revision within the same scope
- **THEN** the same order is returned without a second order or event
### Requirement: Active model descriptors
The metadata service SHALL provide only permitted model descriptors from the active generation, after membership and digest verification.
#### Scenario: Tenant without registry
- **WHEN** an authorized member requests metadata and no active snapshot exists
- **THEN** return 404
#### Scenario: Invalid digest
- **WHEN** the persisted snapshot digest does not verify
- **THEN** return 503 without revealing the snapshot
### Requirement: Published contract
The gateway SHALL expose a versioned OpenAPI contract and public process liveness endpoint.
#### Scenario: Contract discovery
- **WHEN** a client requests /openapi.yaml
- **THEN** it receives the versioned contract, without configuration or secrets
