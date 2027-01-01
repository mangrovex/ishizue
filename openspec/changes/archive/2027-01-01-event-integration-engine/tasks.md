# Tasks
- [x] Diseñar contratos, arquitectura y ADR
- [x] Escribir migración 0007 y políticas RLS
- [x] Implementar worker Rust, confirms, retry, DLQ, Inbox
- [x] Implementar webhooks opt-in y escalación declarativa
- [x] Incorporar pruebas unitarias y laboratorio
- [x] Verificar resolución con el Cargo.lock existente, compilar, ejecutar Clippy y pruebas Rust
- [x] Probar migración, RLS negativa, rollback de evento y outbox, concurrencia y RabbitMQ real
- [x] Probar pérdida de confirmación, vencimiento del lease, recuperación y DLQ en broker real
- [x] Validar HMAC con receptor HTTPS sintético, clasificación de respuestas y controles locales de IP y redirección
- [x] Validar esquema de evento, OpenAPI formal y OpenSpec estricto
- [x] Registrar la aprobación del cierre experimental y la aceptación de los riesgos residuales

Los pendientes de liberación de 1H se registran en el [gate 1K](../../verification-release-readiness/tasks.md).
