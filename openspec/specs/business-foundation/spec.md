# business-foundation Specification

## Purpose

The business foundation manages company-scoped master data and read-only pilot country profiles for authorized business operations.

## Requirements
### Requirement: BF-01 Company and branch
The system SHALL manage one company profile per previously provisioned company and scoped branches without granting memberships.
#### Scenario: Company identifier mismatch
- **WHEN** a supervisor requests a profile with id different from the authorized company
- **THEN** reject it with invalid input.
### Requirement: BF-02 Parties
The system SHALL represent clients and suppliers as one scoped party with at least one role and an allowed country.
#### Scenario: Dual roles
- **WHEN** a party is customer and supplier
- **THEN** one record SHALL represent both roles.
### Requirement: BF-03 Catalog integrity
The system SHALL maintain categories, units and products with unique codes by type and scope.
#### Scenario: Foreign company reference
- **WHEN** a product references a category or unit absent in its own company
- **THEN** reject with invalid input even when the numeric ID exists elsewhere.
### Requirement: BF-04 Country profiles
The system SHALL expose read-only, versioned country profiles to authorized members without claiming fiscal compliance.
#### Scenario: Unsupported country
- **WHEN** creation uses an unknown country
- **THEN** reject the reference.
### Requirement: BF-05 Access
The system SHALL use OIDC principal, active membership, scope RLS and permission overlay; only supervisor SHALL mutate.
#### Scenario: Denial
- **WHEN** app.read is denied or a seller/viewer requests a write
- **THEN** deny the request and commit no mutation.
### Requirement: BF-06 Revision and audit
The system SHALL require expected_revision on update, preserve references during archive and append minimized ledger event in the same transaction.
#### Scenario: Stale revision
- **WHEN** client submits stale revision
- **THEN** return conflict and no audit event for that rejected change.
### Requirement: BF-07 Release
The system SHALL include foundation tests in the prior release gate and SHALL NOT certify unexecuted tests.
#### Scenario: Missing lock or runtime
- **WHEN** compilation or integration is not verified
- **THEN** candidate SHALL remain blocked.
