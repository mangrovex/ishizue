# Arumbral Fase 1C
Leer phase0/AGENTS.md, docs/AGENTS_FASE1A.md, docs/AGENTS_FASE1B.md (históricos), docs/FASE1C.md y OpenSpec. La autorización se limita al incremento de laboratorio: G1/G2 y licencia pendientes. No desplegar ni modificar repos externos.
- Fuente original; no copiar Odoo/Axelor. Preserve migraciones 0001/0002 byte a byte; nuevas migraciones numeradas. No DDL automático desde metadata; solo descriptores y snapshot.
- No aceptar ejecutables, eval, SQL, scripts ni rutas proporcionadas por manifest; el loader toma directorios explícitos de un operador autorizado. Limitar tamaño, validar referencias, SemVer, namespace y colisión. Nada de descargas automáticas.
- Rol arum_meta separado de migrador y app; RLS FORCE, contexto local y membresía admin a nivel tenant. Nunca exponer LabAdmin o GUC al cliente. No compartir URL ni semillas con producción.
- Publicación atómica: lock por tenant, CAS expected_revision, artefactos inmutables por módulo+versión, generación, puntero y audit. Rechazar cambios destructivos/versión reutilizada. Rollback solo puntero, no datos ni DDL.
- No editar fuentes 1A ni 1B salvo correcciones justificadas y trazadas. El test 1B de conteo RLS se acota a sus seis tablas porque ahora se añaden cinco.
- No afirmar compilación ni éxito de SQL/OpenSpec sin evidencia. Conservar Cargo.lock real después de resolver y revisar dependencias/licencia. Pruebas en laboratorio nuevo, no reset destructivo.
