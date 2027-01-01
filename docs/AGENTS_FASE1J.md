# Arumbral Core — Fase 1J
Entorno principal RustRover + Codex, abrir raíz Cargo.toml. Leer phase0/AGENTS.md, docs/AGENTS_FASE1I.md y precedentes, docs/FASE1J.md, OpenSpec. Prototipo original; no copiar código ni desplegar sin permiso.
- 0001–0007 inmutables. 0008 aditiva, roles governor y auditor aprovisionados antes de migrate. Mantener ACL modelo/campo, OIDC y SoD. Rol nunca viene de claims; permiso tipado obligatorio en UnitOfWork; deny overlay nunca concede derecho nuevo.
- Scope humano via UoW y RLS; GUC no es credencial, no dar acceso DB al cliente. Worker/operador/auditor con vínculo fijo y login independiente. DBA sigue frontera de confianza.
- Ledger transaccional sin datos completos, secretos o PII externa, definer estrecho sólo trigger, search_path cerrado, sin EXECUTE público. No afirmar inmutabilidad ante DBA, cadena criptográfica, auditoría de todas las denegaciones o no repudio.
- Secretos env XOR NAME_FILE, local privado 0600, nunca .env, .secrets, tokens, certificados, IDE env o logs en Git/artefactos. No habilitar webhook real.
- No introducir roles dinámicos de concesión ni editar permisos desde cliente. Gobernador puede restringir o restaurar baseline; auditor no muta. Cambios administrativos requieren acta, revisión humana y pruebas negativas.
- Verificar estática, cargo check/test, DB con roles reales, RLS, reversión, CI, SBOM/digests/scan y revisión KAIROS. No inventar Cargo.lock ni evidencias.
