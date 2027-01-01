# Arumbral Fase 1A — instrucciones del prototipo
Leer phase0/AGENTS.md y phase0/DOCUMENTO_MAESTRO.md. Se conserva la F0 como referencia histórica y no se alteran sus aprobaciones. Este cambio independiente es un spike descartable, no código productivo. La solicitud de continuar no confirma licencia, financiación ni G1/G2. No implementar foundation-vertical-slice automáticamente. No copiar código upstream, publicar, desplegar o crear repos externos.
- Mantener crates separados; std únicamente en 1A; sin unsafe; verificar Cargo antes de declarar compilación.
- Identidad sintética únicamente. Nunca conectar el fixture a un endpoint HTTP. Scope de toda lectura/escritura definido por contexto; no confiar en parámetros de cliente.
- Sin PostgreSQL, RLS, Axum, OIDC, metadatos de archivo o React en 1A. No confundir simulación transaccional con atomicidad durable.
- Ejecutar scripts/verify.sh en un Mac con Rust instalado; guardar salida y versión; no marcar pruebas como ejecutadas sin evidencia.
- Ajustar OpenSpec a la CLI instalada solo tras comprobar versión. Revisar docs/FASE1A.md y docs/TRACE.md antes de F1B.
