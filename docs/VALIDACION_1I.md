# Validación — Fase 1I

## Verificación experimental · 1 de enero de 2027

| Área | Resultado observado |
| --- | --- |
| Compilación y controles | Pasaron `cargo check --workspace --locked`, las dos pruebas Rust de `arum-ops`, Clippy para todos sus targets, 13 pruebas Python, OpenAPI 3.1 formal y OpenSpec estricto. Las pruebas Python cubrieron deduplicación y ciclo del incidente, minimización del registro y presupuesto de reinicios. |
| Validación y CI | El validador de 1H buscaba solo su cambio activo. Se corrigió para aceptar la especificación principal sincronizada y pasó la cadena `validate-1i.py`. Actionlint validó localmente la sintaxis del workflow de CI. La ejecución alojada de CI queda pendiente. |
| Observabilidad | El SDK Rust entregó el contador esperado a Prometheus por OTLP y se observaron trazas en Jaeger. Promtool validó la configuración y siete reglas. Amtool validó la ruta local de notificaciones y Alertmanager respondió por su API. Grafana sirvió el tablero provisionado de ocho paneles con autenticación. Se usaron contenedores nuevos y endpoints del host publicados en loopback. |
| API ante fallos | Chromium autenticó un usuario sintético con un IdP HTTPS local. Las trazas observadas del gateway conservaron etiquetas acotadas y no incluyeron el contenido sintético. Una escritura autorizada pasó con el Collector detenido. Al detener PostgreSQL, la API devolvió readiness 503 con el estado mínimo y liveness 200. |
| Recuperación | Con RabbitMQ detenido, se conservaron diez eventos pendientes. Después de reiniciarlo, el proxy del laboratorio suprimió una confirmación positiva. El worker salió y, tras el vencimiento natural del lease, el nuevo worker republicó el evento y el Inbox conservó su identidad única. El mensaje sintético inválido llegó a la DLQ. |
| Restauración | Se restauró una copia de PostgreSQL en otra base del clúster desechable. Coincidieron los recuentos de 11 tablas y los indicadores RLS por tabla. La restauración local no establece objetivos de tiempo o pérdida de datos para producción. |

La copia de laboratorio del gateway usó confianza TLS local y un intervalo reducido de refresco JWKS. El IdP guardó la sesión en memoria. Se retiraron los servicios temporales al finalizar. Los tres archivos Compose conservaron sus hashes.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `platform-operations-reliability` (1I) y aceptó los riesgos documentados. La aprobación autoriza sincronizar la especificación principal y archivar el cambio en OpenSpec.

El [gate 1K](../openspec/changes/verification-release-readiness/tasks.md) conserva los pendientes de liberación de 1I. Incluyen la CI alojada y el candidato de liberación, CVE, licencias, SBOM y aprobación de digests, controles de acceso, TLS y retención de observabilidad, alta disponibilidad y carga representativa, objetivos de recuperación y revisión KAIROS. La aprobación se limita al alcance experimental.

## Evidencia histórica · 31 de diciembre de 2026

Ejecutado: Python validate-1i.py OK (incluye hashes 0001–0007, checks anteriores, YAML/JSON/TOML, paridad alertas y CLI, 8 paneles, contrato readiness y sintaxis scripts); Python unittest 5/5; npm run build OK, Playwright 23/23 con API/IdP mock y dependencias previamente disponibles (sin actualizar lock npm). ZIP validado al empaquetar.
No disponibles cargo/rustc/docker/psql: no compilación Rust, no ejecución de SDK, parse real Collector/Prometheus/promtool, Grafana, broker o PostgreSQL, fault lab, GitHub Actions, auditoría CVE, SBOM o release candidato. No Cargo.lock inventado. Las configuraciones/periodos/SLO son diseño piloto y deben verificarse con métricas reales. Estado experimental.
