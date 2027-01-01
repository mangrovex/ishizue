# Arumbral Core v0.2.0 — Fase 1B
**Experimental, local y no productivo.** F0 y 1A conservadas, con un crate SQLx y PostgreSQL. No se ha compilado ni ejecutado en el entorno de generación.
## Requisitos
Rust stable/Cargo, Docker con Compose v2, Python 3 y conexión para bajar imagen y dependencias. PostgreSQL 17 candidato para el laboratorio. No se instalarán herramientas automáticamente. En Mac M4 usar RustRover o PyCharm + Codex.
## Arranque (solo laboratorio nuevo)
Desde la raíz:
```bash
python3 scripts/lab-env.py
bash scripts/lab-up.sh
bash scripts/verify-1b.sh
```
La primera orden genera contraseñas aleatorias y .env 0600 sin mostrarlas. Puesto local 127.0.0.1:55432; cambiar el puerto y ambas URLs si hay conflicto (no editar credenciales en volumen existente). No reutilizar base de producción. El script descarga dependencias y Docker image; no publica ni aprovisiona cloud. El migrador ejecuta SQLx migrate; el administrador local inserta fixtures fuera de migraciones. Cargo.lock se generará en primera resolución y deberá revisarse/guardarse para reproducibilidad. No se incluye lockfile inventado.
```bash
docker compose stop postgres
```
Conserva el volumen. Eliminarlo destruiría los datos de laboratorio; no se automatiza.
## Estructura
- crates/arum-registry, arum-kernel y apps/arum-demo: código original 1A, sin cambios de fuentes.
- crates/arum-persistence: UnitOfWork, comandos, migraciones SQLx, binario migrate, pruebas PostgreSQL.
- infra/postgres: roles y fixtures de laboratorio; compose.yaml.
- [Persistencia](../openspec/specs/persistence/spec.md), [aislamiento](../openspec/specs/isolation/spec.md) y [cambio experimental archivado](../openspec/changes/archive/2027-01-01-postgres-persistence/tasks.md).
- docs/FASE1B.md: arquitectura, límites, controles, diagrama y siguiente fase.
- docs/TRACE_1B.md: escenarios y evidencia; phase0: base histórica.
## Seguridad
La identidad de laboratorio es sintética, nunca autentica usuarios reales. GUC de contexto no es secreto ni credencial; RLS es defensa en profundidad ante SQL omitido en backend, no ante credencial comprometida/inyección SQL capaz de ejecutar set_config. No entregar conexión app a clientes. No exponer servidor públicamente. Controles, dependencias, TLS, vault, OIDC, roles operativos y pruebas de recuperación se deberán verificar antes de uso empresarial.
