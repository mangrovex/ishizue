# Arumbral Core Fase 1D
Leer phase0/AGENTS.md, docs/AGENTS_FASE1A.md, docs/AGENTS_FASE1B.md, docs/AGENTS_FASE1C.md y docs/FASE1D.md. Prototipo original; G1/G2 y licencia pendientes. No copiar fuentes Odoo/Axelor, desplegar ni modificar repositorios externos.
- Mantener migraciones 0001–0003 byte a byte. 0004 añade identidad OIDC y lectura activa RLS. Prohibido entregar acceso SQL genérico o confiar en claims de roles/compañías.
- Solo el middleware verifica JWT y construye Principal::Oidc. Nunca deserializar Principal, LabActor ni actor interno desde HTTP. Las credenciales de arum_app son frontera de confianza; GUC no es identidad.
- OIDC HTTPS, issuer exacto, audiencia y firma RS256, typ at+jwt, kid conocido, tiempo válido, claves desde discovery mismo origen sin redirects. Falla cerrada. Test key únicamente cfg(test). No incluir tokens en logs ni ejemplos reales.
- UoW resuelve identidad y membresía en la misma transacción; rol/responsabilidad y RLS preservados. La API lee proyección de metadata, no administra el registro ni ejecuta DDL.
- Los contratos OpenAPI se versionan y cambian junto al router. No afirmar validación funcional sin cargo, PostgreSQL y proveedor real. No crear lockfile ficticio. Revisar dependencias/licencias y ejecutar tests de aislamiento antes de promoción.
