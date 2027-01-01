# Trazabilidad F1B
| Spec F1B | F0 | Prueba incluida | Evidencia |
|---|---|---|---|
| P-01 | REQ-06/10 | migrate bin + dos migrations | pendiente PostgreSQL |
| P-02 | REQ-03/04/05 | scoped_membership_and_exact_money | pendiente |
| P-03 | REQ-04/05 | raw_app_rls_and_pool_reset, app_rejects_migration_role | pendiente |
| P-04 | REQ-11/12 | concurrent_replay_and_atomic_side_effects | pendiente |
| P-05 | REQ-12 | rollback_after_order_insert | pendiente |
| P-06 | REQ-13 | lab-env/lab-up/verify y bootstrap local | sintaxis verificada; ejecución con Docker/Cargo pendiente |
Los cinco tests de PostgreSQL se marcan ignore para que no se ejecuten accidentalmente contra una BD. Ejecutar explícitamente con entorno de laboratorio nuevo. No son sustituto de pruebas de seguridad adversariales, recovery, UAT o aceptación del scope.
