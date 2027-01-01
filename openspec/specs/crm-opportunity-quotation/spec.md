# crm-opportunity-quotation Specification

## Purpose

The CRM opportunity flow lets authorized sellers use company master data to record an opportunity and convert it once into a scoped sales quotation.

## Requirements

### Requirement: Scoped opportunity

The system SHALL register one active customer and one active product from the authenticated seller's company and restrict seller reads to owned opportunities.

#### Scenario: Foreign or inactive master

- **WHEN** a seller supplies a customer or product unavailable as an active master in the opportunity's company
- **THEN** creation fails without writing an opportunity

#### Scenario: Foreign scope or ownership

- **WHEN** a caller requests an opportunity in an unauthorized company or tenant, or a seller requests another seller's opportunity
- **THEN** the service denies access or returns no visible record

### Requirement: Atomic quotation conversion

The system SHALL create at most one quotation per opportunity and commit the quotation, source link and audit together.

#### Scenario: Repeat or concurrent conversion

- **WHEN** the authorized owner submits the same quotation ID and original revision twice
- **THEN** both results refer to the same quotation and only one conversion is recorded

#### Scenario: Collision or changed request

- **WHEN** the quotation ID already belongs to another record or a retry changes the ID or expected revision
- **THEN** the service reports a conflict without changing the opportunity or existing quotation

#### Scenario: Revocation

- **WHEN** a required permission has been denied before a conversion or replay
- **THEN** the service denies the operation before returning a result

### Requirement: CRM workspace

The web client SHALL let a seller register and convert an opportunity and open the resulting quotation using the existing sales detail, with state scoped to the active company.

#### Scenario: Connected sales detail

- **WHEN** the seller opens the linked quotation from CRM
- **THEN** the client loads it through the existing scoped sales read
