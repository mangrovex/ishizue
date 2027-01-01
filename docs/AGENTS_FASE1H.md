# Arumbral Core — Fase 1H
Leer phase0/AGENTS.md, docs/AGENTS_FASE1G.md y precedentes, docs/FASE1H.md y openspec/changes/event-integration-engine. Framework original experimental; no copiar repositorios, no desplegar ni contactar sistemas externos sin aprobación.
- Migraciones 0001–0006 inmutables; 0007 aditiva. Mantener UoW, RLS FORCE, OIDC, ACL y separación de funciones.
- El evento solo se genera junto con el commit del dominio. Outbox/Inbox, entrega al menos una vez, IDs estables; nunca proclamar exactly-once. Confirmaciones mandatory, ACK de consumidor tras commit, DLQ y dead rows diferenciados.
- Worker login arum_worker con ámbito fijo por operador; nunca usar credenciales API/migrador, GUC de cliente o BYPASSRLS. No exponer secretos, cuerpos ni identificadores en logs públicos. No ampliar privilegios sin ADR y pruebas negativas.
- Webhooks exclusivamente HTTPS, endpoint y IP pública fija aprobadas por operador, sin redirecciones ni proxy; HMAC sobre cuerpo exacto, receptor debe deduplicar y verificar tiempo. En laboratorio están desactivados. No envío real sin aprobación.
- Escalación automática solo transición declarativa explícita, overdue y sin efecto de negocio; actor system sin identidad humana, no aprobar ni eludir SoD. CAS; no modificar data/revisión del registro. Definiciones existentes son inmutables.
- Antes de cerrar: validar OpenSpec, migraciones, scripts, cargo check/test, laboratorio PostgreSQL/RabbitMQ, pruebas de fallo y aislamiento. Registrar resultados reales; no inventar Cargo.lock ni aprobación KAIROS. 
