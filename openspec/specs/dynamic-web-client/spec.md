# dynamic-web-client Specification

## Purpose

The dynamic web client lets authorized users discover and operate published business views within a selected company scope.

## Requirements
### Requirement: OIDC public client
The web client SHALL initiate Authorization Code with PKCE and retain user tokens only in memory.
#### Scenario: Initiate authentication
- **WHEN** the user signs in
- **THEN** authorization request uses code, state and S256
#### Scenario: Invalid callback
- **WHEN** a callback has no matching interaction state
- **THEN** the user stays signed out and callback query is removed
### Requirement: Authorized context
The client SHALL obtain membership-confirmed scope from the server; server SHALL continue to enforce RLS and membership.
#### Scenario: Switch to forbidden company
- **WHEN** the user switches to a company that returns 403
- **THEN** prior data is discarded and no previous records appear
### Requirement: Declarative view renderer
The client SHALL render operational forms and list columns from a reviewed versioned descriptor and use only fixed DTO actions.
#### Scenario: Create quotation
- **WHEN** an authorized seller creates a quotation with valid decimal unit price
- **THEN** the request contains id, qty and price_minor in exact cents only
### Requirement: Descriptor inspection
The web client SHALL render active model descriptors with non-persistent controls only.
#### Scenario: Published extension
- **WHEN** an optional extension appears in the active model
- **THEN** its control is shown as non-editable and no command is emitted
### Requirement: Quotation pagination
The backend SHALL list quotations with scope, keyset cursor and bounded page size, returning DB-derived membership role.
#### Scenario: page read
- **WHEN** an authorized user requests the next page
- **THEN** only records in scope greater than cursor are returned in ascending ID order
### Requirement: Safe command and session handling
The web client SHALL reject unsafe numeric values, preserve approval retry idempotency key within context, clear data on 401/403 and register no executable metadata.
#### Scenario: Retry after failure
- **WHEN** the supervisor retries the same approval and revision without leaving context
- **THEN** the idempotency key remains the same
