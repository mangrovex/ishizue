# metadata-registry Specification

## Purpose

Compose a deterministic model snapshot from local versioned descriptors and validate extensions before activation.

## Requirements
### Requirement: M-01 Declarative descriptors
The compiler SHALL load versioned TOML and JSON from explicit local packages, reject unknown fields and validate kernel compatibility.
#### Scenario: Original and extension
- **GIVEN** sales.core and sales.review packages
- **WHEN** compile receives either order
- **THEN** same effective snapshot and digest, with base unchanged
### Requirement: M-03 Safe extension
The composer SHALL reject duplicate fields, unresolved relations and required extension fields.
#### Scenario: Invalid extension
- **GIVEN** required new field or duplicate field or unresolved relation
- **WHEN** candidate is compiled
- **THEN** candidate is rejected without activation
