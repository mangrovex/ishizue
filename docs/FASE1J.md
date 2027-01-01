# Documento maestro incremental — Arumbral Core 0.10.0
Identity, Governance & Audit Hardening · 31 diciembre 2026. Fase experimental acumulativa sobre F0–1I. IDE principal RustRover. No producción, licencia pendiente, no código externo copiado.
## Arquitectura de autoridad
OIDC HTTPS/RS256 y mapping issuer+subject existentes; membresía activa por tenant/company desde DB, no claims de roles. Endpoint solicita ámbito; no lo convierte en identidad. UnitOfWork exige Permission enum en todas las rutas humanas de persistencia (incluye llamadas directas Rust), luego modelo/campo/estado/SoD heredados. El worker usa login y binding fijo, nunca identidad humana. Gobernador/auditor no son roles ERP de usuario; son credenciales SQL independientes vinculadas a una empresa por operador DB. C4 y secuencia en architecture.
## RBAC
Permiso | Seller | Supervisor | Viewer
---|---|---|---
quote.read | sí | sí | sí
quote.create | sí | no | no
quote.submit | sí | no | no
quote.approve | no | sí | no
metadata.read | sí | sí | sí
app.read | sí | sí | sí
app.create/edit/action | condicionado ACL | condicionado ACL | no
flow.read | condicionado ACL | condicionado ACL | condicionado ACL
flow.start/step | condicionado definición/ACL | condicionado definición/ACL | no
Todos sujetos a active membership, deny overlay y reglas específicas. La tabla security_restriction contiene denied[] y approval_limit_minor opcional por ámbito/actor. Sin fila conserva baseline para compatibilidad 1I; valores desconocidos fallan. No se crean roles arbitrarios, grupos, concesiones dinámicas ni políticas libres. Una revocación deniega acción incluso si baseline permite. El catálogo puede seguir mostrando un control cuya acción se haya denegado: servidor siempre decide; UX futura mostrará capacidades efectivas.
## ABAC
Contexto = tenant/company y actor verificados, rol, dueño de cotización, importe entero en centavos USD, estado/revisión. Sólo creador puede submit; supervisor distinto del creador y total <= límite puede aprobar. Sin límite explícito se conserva baseline anterior; configuración propuesta debe definir techos por política de negocio antes de producción. Verificar permiso, dueño, techo antes de replay idempotente. SQL AS RESTRICTIVE para quote SELECT/INSERT/UPDATE y order INSERT complementa RLS original. Denegar quote.read también puede impedir operaciones que necesitan SELECT/RETURNING. ABAC contextual puntual no universal; dynamic/workflow conserva ACL y SoD más permiso Rust, no nueva RLS específica de permisos de cada modelo.
UnitOfWork shared advisory lock por ámbito antes de leer membresía/restricción; governor exclusive lock y trigger al cambiar restricción, lock_timeout 5s en runtime/CLI. No cancela transacciones en curso; cambio espera commit/rollback. Operador privilegiado que cambia membresía/identidad directamente no participa en esa coordinación; futuras pruebas de revocación concurrente. Privilegio DB arum_app permite set_config (credencial backend confiable), no otorgarlo a usuarios. No protege de compromiso de backend/DBA; RLS per-scope no reemplaza red, roles y separación.
## 0008 governance
Tabla | Alcance | Permiso
---|---|---
governance_scope | login→tenant/company | lectura sólo propio gobernador/auditor
security_restriction | tenant/company/actor | app lee propio; governor scoped insert/update; no delete
governance_event | tenant/company + id incremental | auditor scoped select-only; definer trigger insert
No se altera 0001–0007. Para lab nuevo roles de bootstrap 04 y seed-governance-lab. Para lab existente: backup, aprovisionar roles por operador autorizado antes de migrate, verificar credenciales y migraciones, instalar bindings expresamente; no reutilizar volumen automáticamente. El esquema migrator owner es DDL privilegiado confiable. No ejecutar migration desde worker/API. No hay backfill.
## Auditoría empresarial
Trigger definer estrecho, schema-qualified INSERT, search_path cerrado pg_catalog,pg_temp, revoke public execute. La excepción SECURITY DEFINER está justificada para evitar otorgar INSERT directo a app/worker/governor, con política FORCE RLS para owner migrador; no SQL dinámico. Captura cambios de cotización (status, revision, actor), dynamic_audit (evento/record/model), workflow_event (humano/sistema), membership (role/active antes/después) y security_restriction (denies/techo antes/después). Atomicidad misma transacción; rollback no deja audit. No registra valores completos de negocio, token, secreto, subject OIDC ni cuerpos; IDs internos de actor/registro sí son datos sensibles, tratar con acceso restringido y retención. db_login=session_user identifica login DB, no humano individual de gobernador; exigir credenciales personales/federalización futura. Actor system null conserva fase 1H. Auditor CLI solo scope, paginación por id ascendente, máximo 100; salida JSONL directamente a terminal segura. Auditor no modifica. Ledger no encadenado ni WORM, owner/superuser pueden alterar; anclaje criptográfico, exportación a almacenamiento inmutable, retención y acceso a auditoría formal pendientes. No incluye intentos rechazados de todos los endpoints ni cambios OIDC/meta registry ni lectura de auditoría; logs técnicos agregados no equivalen a auditoría de seguridad. Acceso a records previos permanece basado en rules existentes.
## Secretos
Secretos runtime (DB URL app/meta/migrator/worker/governor/auditor, AMQP URL, webhook HMAC) vía variable o NAME_FILE exclusivamente. Rust Unix read_file O_NOFOLLOW|O_NONBLOCK, archivo regular, sin acceso group/other, tamaño máximo 4096 bytes de valor, una línea, no imprimir. Padre/ruta aprobada por operador; no protege de propietario malicioso ni secretos en memoria/debugger, no comprobación de UID; vault remoto y rotación automática no implementados. .env sintético lab 0600, secret-files.py exporta URLs a .secrets 0700/0600 sin sobrescribir; Docker init aún consume variables de lab. Nunca guardar valores en run config compartida, git o CI. Separar credenciales por componente. En producción vault/KMS, TLS PostgreSQL/AMQPS, identidad workload, egress y red privada, rotación automatizada revisada. 
Rotación manual propuesta: autorizar ventana, preparar secreto inspeccionado sin log, detener servicio afectado y drenar worker; cambiar credencial mediante canal seguro con DBA/gestor, actualizar archivo por reemplazo atómico privado y reiniciar sólo componente; probar conexión y revocar antigua según estrategia de doble login aprobada. HMAC rotar coordinadamente receptor y pendientes (sin reenvío automático). Si fallo, aplicar plan de rollback autorizado sin recuperar secreto expuesto. No se ejecutó rotación.
## Ciberseguridad / threat model (STRIDE)
Amenaza | Control actual | Riesgo residual / gate
---|---|---
Spoofing | OIDC firmado, mapping activo; logins fijos | MFA, lifecycle IdP, revocación token y pruebas replay
Tampering | typed RBAC/ABAC, RLS, UoW, ledger | credencial comprometida, auditoría WORM y revisión definer
Repudiation | audit atómico, db_login, actor, tiempo DB | identidad individual admins, evidencia externa, export firmado
Information disclosure | scope, ACL campos, mínimos en errores, no logs secretos, no-store, nosniff, deny frame y no-referrer | meta leaks por referencia, acceso DBA, backups cifrados y egress
DoS | pool/lock timeout, retry acotado, límites paginación | rate limit/gateway, carga/fuzz, quotas, HA
Elevation | deny-only overlay, roles no bypass, SoD | grants role inheritance revisión pg_roles, test de escalación, política de membresía
Supply chain | CI pin SHA, lock gate, cargo audit/npm audit manual release | resolver Cargo.lock, software bill of materials, CVE/digests, firma y revisión de licencia antes de liberar.
## Matriz de pruebas
- Unit Rust: roles/denial, valor desconocido, propietario y límite exacto, no self-approve, secret file perms/symlink/multiline. Pendientes ejecución.
- DB lab: vendedor distinto no submit (servicio y DML directo), límite excedido, deny precedence, aprobación límite exacto, revoke antes de replay, governor otro ámbito bloqueado, auditor no modifica y app no lee; conteos de audit. Ejecutar verify-1j --backend sólo lab fresco.
- Adicionales necesarias: self-approve tras cambio real de rol, revocación concurrente y actor inactivo, consulta/alteración de metadata, denegaciones por ACL siguiente a RBAC, rollback y race audit/commit, pool leakage con varias empresas, worker/role inheritance, OIDC expiry y audience, DoS, SSRF, secretos, restauración DR, scanner CI. No afirmar probadas.
## Operación y metodología
TOGAF B roles/SoD; C identidad/políticas/ledger; D roles DB, archivos, RLS; E/F migración aditiva; G/H evidencias y gobierno. KAIROS cinco puertas: alcance, diseño, construcción, validación, liberación; sin aprobación oficial. ADKAR: awareness riesgo autorización, desire roles trazables, knowledge capacitación de operador/IDE, ability pruebas negativas y rotación simulada, reinforcement revisión periódica de membresías, denegaciones y auditoría. OpenSpec activo no archivar. RustRover es única referencia de IDE actual, docs históricas PyCharm sólo historial; .run verifica XML no import real. 
## Prerrequisitos próximos
Antes de liberar F2: compilar todo Rust, lock revisado, ejecutar PostgreSQL/Rabbit/OTLP real, pruebas de aislamiento y auditoría, modelado amenazas revisado, SBOM, digest, scans, backup/restore, aprobación KAIROS. Proponer Fase 1K — Verification & Release Readiness antes de Business Foundation Engine.
## Referencias (documentación, no copia de código)
https://www.postgresql.org/docs/current/ddl-rowsecurity.html
https://www.postgresql.org/docs/current/sql-createfunction.html
https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html
https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html
https://www.jetbrains.com/help/rust/cargo-run-debug-configuration.html
