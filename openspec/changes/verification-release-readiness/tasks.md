# Tasks
## 1. Implementación
- [x] Runner por perfiles, política de digests y scripts de laboratorio.
- [x] Pruebas de lógica del gate, negativa RLS/rollback y matriz acumulada.
- [x] Integrar CI y configuraciones RustRover sin secretos.
- [x] Generar SBOM npm desde lock real.
- [x] Documentar evidencia, riesgos, ADR y procedimiento.
## 2. Verificación y aprobación
- [ ] Revisar y aprobar Cargo.lock, toolchain y digests de imágenes.
- [x] Ejecutar cargo check/test/clippy, integración DB/API/RabbitMQ/workflow y fault/restore en el perfil lab aislado.
- [x] Revisar la instantánea y las licencias locales, generar SBOM Rust, npm y OpenTelemetry ARM64 y ejecutar sus escaneos defensivos.
- [ ] Completar SBOM y escaneos de las imágenes candidatas restantes, revisar el historial de distribución y verificar licencias y avisos en el artefacto final (seguimiento de 1F a 1J, 2A y CRM).
- [x] Confirmar que RustRover reconoce y ejecuta la configuración 01-Cargo-Check.
- [ ] Ejecutar E2E con el IdP objetivo autorizado y flujos de usuario, incluida la aprobación de 1G y la conversión CRM con maestros de 2A, pruebas de carga representativa y evaluación de seguridad independiente del gateway, del motor declarativo y del motor de procesos y del motor de integración (seguimiento 1D a 1H, 2A y CRM).
- [ ] Verificar política de cierre y revocación con el IdP objetivo para el cliente web, el motor declarativo y el motor de procesos, CSP/TLS del despliegue y accesibilidad integral del cliente web (seguimiento 1E).
- [ ] Validar capacidad y alta disponibilidad de RabbitMQ, AMQPS y permisos del vhost objetivo, y aceptación controlada del receptor HTTPS y del egreso (seguimiento 1H).
- [ ] Verificar MFA, revocación de sesiones y cambios concurrentes de membresía con el IdP objetivo. Revisar identidad individual de administradores, cobertura y retención de auditoría, y probar rotación de credenciales y recuperación en el entorno objetivo (seguimiento 1J).
- [ ] Registrar `Cargo.lock` en el repositorio de distribución antes de la liberación (seguimiento 1D).
- [ ] Verificar los controles de acceso, TLS y retención de observabilidad, y medir carga representativa, alta disponibilidad y objetivos de recuperación en el entorno objetivo (seguimiento 1I).
- [ ] Ejecutar la CI alojada y obtener reporte release con 21 PASS y candidato verificable (seguimiento 1I).
- [ ] Aprobar acta KAIROS, incluida la revisión G1/G2 de 1F y 1G y las revisiones de 1H, 1I, 1J, 2A y CRM, firma y rollback antes de archivar.

La [revisión de 1K](../../../docs/VALIDACION_1K.md) registra el laboratorio aprobado, los bloqueos de registros y el escaneo del manifiesto ARM64 exacto de OpenTelemetry. Las aprobaciones del lock, las imágenes y la liberación siguen pendientes.

La selección de las imágenes DHI y del Jaeger candidato sigue pendiente de acceso a los registros autorizados.

La [prueba local de carga y recuperación](../../../docs/VALIDACION_1K.md#carga-y-recuperación-sin-imágenes-candidatas) verifica la continuidad de ventas ante un corte del broker, la recuperación de PostgreSQL y una restauración en otro clúster. Quedan pendientes las condiciones de aceptación de carga, alta disponibilidad y recuperación del entorno objetivo.

La [revisión local de seguridad, licencias y SBOM](../../../docs/VALIDACION_1K.md#revisión-local-de-seguridad-licencias-y-sbom) registra los controles y la cobertura de avisos que aún requiere revisión. El [ZIP de diagnóstico](../../../docs/VALIDACION_1K.md#validación-del-empaquetado-de-licencias) verificó la inclusión del LICENSE y de los avisos sin generar un candidato.

El [conjunto de avisos de distribución](../../../release-policy/third-party-notices/NOTICE.md) incorpora los textos de los cuatro crates pendientes. Su [laboratorio de validación](../../../docs/VALIDACION_1K.md#avisos-de-distribución-de-la-aplicación) verificó el ZIP diagnóstico. Sigue pendiente el cotejo con el candidato de liberación final y la revisión de imágenes OCI.

El [preflight de distribución y CI alojada](../../../docs/VALIDACION_1K.md#preflight-del-repositorio-de-distribución-y-ci-alojada) confirma que Cargo.lock conserva su SHA-256 al entrar al índice local. Siguen pendientes el destino del código, el checkout reproducible y la validación alojada.
