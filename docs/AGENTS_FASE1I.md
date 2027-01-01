# Arumbral Core — Fase 1I
Leer phase0/AGENTS.md, docs/AGENTS_FASE1H.md y precedentes, FASE1I.md y OpenSpec. Prototipo original, sin copiar código ni desplegar sin autorización.
- Migraciones 0001–0007 inmutables. No alterar RLS/OIDC/SoD/Outbox. La observabilidad nunca usa rol privilegiado ni GUC de cliente, ni contiene IDs de tenants, usuarios, registros, tokens, payloads o rutas arbitrarias.
- arum-ops exporta OTLP sólo opt-in al collector local, nombres/atributos finitos; conservar fallo de telemetría separado del dominio. No introducir tracing con captura automática de headers/payloads.
- Health ready no expone detalles de dependencias. Timeout de worker significa resultado incierto; recuperar mediante lease y dedup de 1H, no repetir transacciones de dominio.
- Incident ledger local operador, no autorización ERP ni auditoría inmutable frente a administrador OS; resolución manual con evidencia. No enviar notificaciones ni webhooks reales.
- CI usa permisos mínimos, no tokens externos, sólo PR/push y candidato manual con lockfile/auditorías. No publicar ni desplegar. Verificar SHA de acciones e imágenes antes de promoción.
- Pruebas estáticas, unitarias, e2e mock, integración real, fault lab y evidencias separadas. No inventar Cargo.lock, resultados, aprobación KAIROS ni licencia.
