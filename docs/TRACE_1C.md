# Trazabilidad incremental
| Spec | F0 | Evidencia propuesta |
|---|---|---|
| M-01 | REQ-08/10 | deterministic_and_extension, malformed_schema, incompatible_kernel |
| M-02 | REQ-08/10 | missing_dependency, version_mismatch, cycle |
| M-03 | REQ-08 | collision, required_extension_rejected, unknown_relation |
| M-04 | REQ-08/10 | upgrade_only_additive, refuse_same_version_modified |
| M-05 | REQ-08/10/12 | durable_publish_upgrade_rollback_and_replay |
| M-06 | REQ-03/04/05 | raw_rls_and_role_separation |
Todos los casos Rust y PostgreSQL pendientes de ejecución; control documental únicamente. No se cierran requisitos F0.
