# Fase 1K · Verification & Release Readiness
Fecha: 31 diciembre 2026. Base: Fase 1J v0.10.0, SHA256 bd5f544653493ec71b4fedc5a84fcd1a5a31777b66d123deb7376639f31af8c1. Paquete de ingeniería v0.11.0. Estado: puerta de liberación pendiente.

## Objetivo
Cerrar la etapa Core con un proceso repetible: validar contratos, integridad de migraciones, seguridad por rol/empresa, UoW y RLS, API/metadata, workflows, outbox/inbox, fallos RabbitMQ, observabilidad y restauración. No añadir funciones ERP ni copiar Odoo/Axelor. Mantener arquitectura original modular Rust/SQLx/Axum/React.

## Diseño y estrategia de pruebas
- T0: análisis de fuentes, hashes, esquemas, sintaxis shell y XML. T1: pruebas unitarias Python y Rust, Clippy. T2: PostgreSQL con cuatro logins reales y dos empresas, migraciones y negative tests, persistencia, HTTP/OIDC fixture local, workflow, RabbitMQ. T3: web Playwright con fixtures/mocks; un IdP real y end-to-end navegador→API→DB siguen siendo pruebas de aceptación separadas. T4: pérdida y recuperación de broker, métricas y OTLP, backup y restore en DB aislada. T5: SBOM y controles de dependencias, secretos, configuración e imágenes. T6: empaquetado condicionado a evidencia.
- La nueva prueba release_readiness_lab.rs no sustituye las anteriores: comprueba fallos de aislamiento y rollback; se ejecuta sólo con lab y roles reales.
- Evidencia: etapas PASS/FAIL/BLOCKED/NOT_RUN, logs privados, tool versions, hash de fuentes, duración. Perfil source no implica lab o release. No confundir pruebas mock con pruebas de un IdP externo.
- Rendimiento: sin benchmark ni SLA certificable. Antes de producción, medir latencia p95, concurrencia, RPO/RTO, saturación, durabilidad eventos con carga representativa; aprobar objetivos con negocio.

## Ciberseguridad
Modelo de amenazas: spoofing OIDC, IDOR multiempresa, escalación RBAC/ABAC, abuso de acciones/campos, fuga de secretos/telemetría, corrupción de ledger, replay de eventos, dependencia comprometida, imágenes mutables, pérdida de disponibilidad. Controles: OIDC validado en servidor, scope derivado, deny-by-default, RLS FORCE, roles DB sin membresías inesperadas, transacciones, idempotencia, auditoría, secretos privados, lab local, escaneos fail-closed. DBA, operador Docker y cadena de herramientas son fronteras de confianza.
- cargo audit (avisos y warnings), npm audit high, Trivy high/critical vuln/misconfig, Gitleaks con redacción. Syft para lock Rust e imágenes; npm SBOM CycloneDX directo del lock. La excepción de escaneo es sólo el fixture de clave sintética TEST_ONLY_private.pem con hash exacto declarado en ops/supply_chain.py; no excluye claves reales. Escaneo de snapshot, no historial Git; revisar historial por separado.
- SBOM npm incluye desarrollo y plataformas del lock, no afirma inventario del bundle desplegado. Rust e imágenes pendientes; no hay revisión de licencias ni análisis CVE concluyente. Scanners y DB de avisos se deben obtener de fuentes oficiales, fijar versión, verificar integridad y actualidad antes de ejecutar.
- Revisar licencias directas/transitivas, notices, política de distribución, SBOM y obligaciones con asesoría; sin resolución legal automática.

## Gobierno
TOGAF ADM: B alcance de aceptación, C contratos/metamodelos y datos, D tecnología y supply chain, E/F transición, G gobierno del cambio y H mejora. KAIROS (aplicación propuesta al Core): puerta 1 alcance y riesgos; 2 diseño/ADR; 3 construcción y pruebas; 4 verificación y seguridad; 5 autorización, rollback y acta. 1K está en puerta 4; no autoriza puerta 5. ADKAR: awareness de riesgo; desire mediante valor de confianza; knowledge con guía RustRover; ability mediante lab reproducible; reinforcement con revisión periódica de evidencia. OpenSpec conserva cambio activo, tareas reales pendientes, trazabilidad.
