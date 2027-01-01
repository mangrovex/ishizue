# Trazabilidad experimental (todos los tests pendientes de ejecución)
| Caso | Requisito F0 | Unidad Rust | Evidencia pendiente |
|---|---|---|---|
| S-01 | REQ-08 | deterministic | Orden y campos iguales con entrada permutada |
| S-02 | REQ-10 | missing_dependency, cycle | Rechazo de dependencias ausentes/ciclo |
| S-03 | REQ-08 | collision_does_not_change_previous_snapshot, undeclared_owner | Colisión y dependencia no declarada |
| S-04 | REQ-10 | required_extension_needs_migration | Campo obligatorio sin backfill no se acepta |
| S-05 | REQ-06/11 | exact_amount_and_replay | USD 20.50, rol vendedor denegado, replay sin duplicado |
| S-06 | REQ-03/04/05 | isolation | Aislamiento lógico fixture entre tenant y compañía |
| S-07 | REQ-12 | failure_is_atomic_in_memory | Rollback simulado |
| S-08 | REQ-06/05 | overflow_and_visibility | Overflow y privilegios |
Son 10 funciones de test; no reemplazan los T-01–18 de F0 y no validan PostgreSQL, API, UI ni seguridad real. 
