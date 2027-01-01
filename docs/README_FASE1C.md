# Arumbral Core v0.3.0 — Fase 1C
Metadata Engine & Module Manager, **experimental / no productivo**. Preserva F0, F1A y F1B incluidas sus migraciones inmutables. Nueva 0003 y crate arum-metadata. Sin HTTP ni ejecución de código desde metadata. Documentación en docs/FASE1C.md.
## Primer experimento offline (sin PostgreSQL)
Rust/Cargo stable instalado, acceso a crates.io para resolver dependencias:
```bash
cargo test -p arum-metadata --test compiler
cargo run -p arum-meta-cli -- plan modules/sales.core modules/sales.review
```
Plan muestra snapshot efectivo y huella. No genera DDL ni cambia base de datos. Pruebas no ejecutadas en el entorno de generación.
## Laboratorio PostgreSQL nuevo
No reutilizar .env/volumen de 1B: Compose usa proyecto arumbral-phase1c-lab y puerto 55433 en loopback. Requisitos: Docker Compose v2, Rust y Python 3. Desde raíz:
```bash
python3 scripts/lab-env.py
bash scripts/lab-up.sh
```
Genera secretos locales, inicia roles independientes, aplica 0001–0003 y siembra fixtures sintéticas. No despliega en cloud.
### Opción A — ejecutar pruebas (tenant 1 debe estar vacío)
```bash
bash scripts/verify-1c.sh
```
Las pruebas de metadata publican y cambian el registro sintético; no son repetibles sobre un tenant 1 ya poblado sin provisionar un laboratorio nuevo autorizado. Las pruebas 1B se ejecutan también. No hay limpieza destructiva automática.
### Opción B — demostración interactiva en laboratorio nuevo, antes de las pruebas
```bash
set -a; source ./.env; set +a
cargo run -p arum-meta-cli -- active 1
cargo run -p arum-meta-cli -- publish 1 0 modules/sales.core
cargo run -p arum-meta-cli -- publish 1 1 modules/sales.core modules/sales.review
cargo run -p arum-meta-cli -- active 1
cargo run -p arum-meta-cli -- rollback 1 2 1
```
Esperado (no observado): gen=1 rev=1; gen=2 rev=2 con campo opcional; rollback gen=1 rev=3. Si hay estado previo, revisar active y utilizar la revisión real; no sobrescribir. La CLI es solo para tenants sintéticos 1/2. 
```bash
docker compose stop postgres
```
Mantiene los datos. No ejecutar down -v salvo autorización y respaldo.
## Alcance y límites
SemVer comprueba solo versiones ya suministradas, no descarga ni resuelve repos remotos. Snapshot JSONB persistente y hashes; registro administrativo tenant-scoped, todavía no vinculado al ORM o API 1B. Campos declarados no crean columnas ni se validan en operaciones reales; sin UI, OIDC, firmas, migración física de campos ni desinstalación automática. Rollback afecta solo metadatos. No confiar en LabAdmin ni GUC como identidad real. Versión Cargo.lock pendiente de resolver, requiere auditoría de dependencias.
