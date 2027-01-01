# Arumbral Fase 1B
Leer phase0/AGENTS.md, docs/AGENTS_FASE1A.md (histórico), docs/FASE1B.md y OpenSpec. La instrucción de continuar autoriza solo este incremento experimental; G1/G2, marca/licencia y release productiva permanecen pendientes. No modificar repositorios externos ni publicar o desplegar.
- Mantener fuentes 1A; nuevo adapter arum-persistence SQLx. No unsafe ni SQL construido con valores de usuario; parámetros bind.
- Nunca exponer LabActor, GUC, pool o credenciales a cliente externo. Identidad verificada futura OIDC y membresía consultada dentro de UoW; app role no dueño, no BYPASSRLS; separar migración y operación. GUC transaction-local; scope explícito en SQL además de RLS.
- No añadir grants a PUBLIC, TRUNCATE/DELETE a app, ni desactivar RLS/usar superusuario para tests de aislamiento. Privilegio admin solo inicia roles/fixtures de laboratorio. No migrar base real.
- Mantener DDL inmutable tras aplicación; nueva migración para cambios; entorno de laboratorio aislado. No borrar volúmenes sin autorización.
- No declarar tests/seguridad aprobados sin resultados. Registrar Cargo.lock/resolución, versiones, salida y evidencia, y revisar dependencias y licencias. Ejecutar scripts de laboratorio solo con permiso y entorno local nuevo.
- OpenSpec pendiente de validación CLI y gates. Trazar F0 a casos 1B; nunca archivar cambio por mera autoría.
