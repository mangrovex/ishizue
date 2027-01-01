# Validación — Fase 1J

## Verificación experimental · 1 de enero de 2027

| Área | Resultado observado |
| --- | --- |
| Compilación y contratos | Pasaron `cargo check --workspace --locked`, Clippy de `arum-security` y `arum-governance`, cuatro pruebas Rust de seguridad, 13 pruebas Python, `validate-1j.py`, OpenAPI 3.1 formal y OpenSpec estricto. Actionlint validó el workflow localmente. Se verificaron siete configuraciones XML de RustRover por análisis estático. |
| PostgreSQL y auditoría | Se aplicaron las migraciones en una instancia nueva con los roles aprovisionados antes de migrar. Pasaron las pruebas de límite exacto, precedencia de denegación, propietario, rechazo de replay después de revocar, aislamiento del pool y rollback de escritura. Otra prueba verificó que los cuatro logins app, worker, gobernador y auditor no pueden modificar el ledger y que una política revertida no deja una restricción ni un evento de auditoría. |
| Identidad y concurrencia | En Chromium y con un IdP HTTPS local, el creador de una cotización recibió HTTP 403 al intentar aprobarla tras pasar a supervisor. La cotización siguió pendiente. El cambio de política del gobernador esperó el lock compartido de una transacción de laboratorio. Tras el commit, el mismo usuario y la misma sesión recibieron HTTP 403 para la lectura restringida. La restauración de la política devolvió su acceso, y la desactivación de su membresía volvió a denegarlo. |
| Secretos y roles operativos | La CLI usó un archivo de secreto privado, rechazó la combinación de variable y archivo, acotó la lectura del auditor a su empresa y rechazó una credencial de aplicación en lugar de la de auditor. La rotación de una credencial sintética del auditor rechazó la anterior y mantuvo el acceso de lectura con la nueva. |
| Regresiones | RabbitMQ recuperó un evento después de perder el confirm y vencer el lease. El mensaje inválido llegó a la DLQ. Una restauración separada conservó los recuentos de 11 tablas y las banderas RLS. Pasó el pipeline OTLP a Prometheus y Jaeger y se comprobaron Alertmanager y Grafana. Las trazas observadas de la API usaron etiquetas acotadas y no incluyeron el ID de la cotización sintética ni logs de eventos. |

La copia de laboratorio del gateway usó confianza TLS local e intervalo reducido de refresco JWKS. La comprobación concurrente coordinó la restricción administrada por el gobernador con una transacción que mantenía el mismo lock compartido que usa la unidad de trabajo. La desactivación de membresía se probó en una solicitud posterior. El ledger registra cambios confirmados de las entidades cubiertas. La cobertura de denegaciones y la atribución individual de administradores siguen pendientes.

Los servicios temporales se detuvieron al finalizar. Los tres archivos Compose conservaron sus hashes.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `identity-governance-audit` (1J) y aceptó los riesgos documentados. La aprobación autoriza sincronizar la especificación principal y archivar el cambio en OpenSpec.

El [gate 1K](../openspec/changes/verification-release-readiness/tasks.md) conserva los pendientes de liberación de 1J. Incluyen el IdP objetivo y MFA, revocación de sesiones y cambios concurrentes de membresía, identidad individual de administradores, cobertura y retención de auditoría, rotación y recuperación en el entorno objetivo, CI alojada, CVE, SBOM, digests, licencias de distribución y revisión KAIROS. La aprobación se limita al alcance experimental.

## Evidencia histórica · 31 de diciembre de 2026

Ejecutado: validate-1j.py OK (7 hashes, controles SQL fuente, 12 permisos y schema, cobertura sintáctica UoW, 7 XML .run, YAML/TOML/contratos anteriores, shell syntax); npm run build OK y Playwright 23/23 con API/IdP simulados usando dependencias previamente disponibles. Reejecutadas 5 pruebas Python de F1I. Prueba de generación de archivos privados de lab aislado, sin sobrescritura, documentada en evidence. No disponibles cargo/rustc/docker/psql: compilación y tests Rust, migración SQL, pruebas reales RLS, integración Rabbit y OIDC, ejecución RustRover, CI y análisis CVE/SBOM/digests pendientes; no Cargo.lock inventado. Evidencias son estáticas y mock, no certificación. No producción.
