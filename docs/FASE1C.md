# Fase 1C — Metadata Engine & Module Manager
Estado: prototipo de ingeniería v0.3.0, pendiente de compilación/ejecución. G1/G2 no aprobados. Se conserva 1B; única modificación a fuente previa es acotar test de catálogo RLS a seis tablas comerciales originales; migraciones 0001/0002 intactas.
## Arquitectura
```mermaid
flowchart TD
  M[module.toml] --> L[Package loader]
  J[models.json] --> L
  L --> V[Validación Serde y SemVer]
  V --> D[Resolver DAG determinista]
  D --> E[Compositor de extensiones]
  E --> H[Snapshot y SHA-256]
  H --> P[Plan sin escritura]
  H --> U[Unit of Work metadata]
  U --> R[(PostgreSQL registry)]
  R --> A[Active generation]
  R --> T[Audit / artifact history]
```
## Contratos
module.toml: id, version SemVer, kernel VersionReq, schema_version=1, dependencies map módulo→rango. models.json: schema_version, models, extensions. IDs ASCII lower dotted, máximo 128 chars. Tipos text, integer, boolean, money_minor, relation. relation requiere target existente y módulo dueño propio o dependencia transitiva; otros tipos no tienen target. Campos adicionales de extensión solo opcionales y prefijados por id del módulo. No se implementan herencia dinámica, campos calculados, acciones, widgets o SQL de consumidores. Ejemplo sales.core define sales.quotation y sales.order; sales.review añade sales.review.note sin modificar base.
El esquema JSON Schema es contrato estructural auxiliar; Rust/Serde y semantic checks son autoridad del compilador (JSON Schema no comprueba ciclos, referencias o versiones). Se usa formato interno v1. Solo archivos fijos del directorio explícito (no rutas declaradas); rechazo de symlink en entrada inmediata, límite 256KiB/archivo, 64 paquetes, 128 modelos/extensiones/paquete, 512 campos/modelo, 4MiB/registro. Directorios locales controlados por operador; no es sandbox de filesystem, no protege de carreras TOCTOU ni ancestros symlink. No aceptar uploads no confiables antes de diseñar staging content-addressed. Campos desconocidos rechazados por Serde. 
## Resolución y extensión
Selección explícita de una versión por módulo, constraints SemVer y versión kernel; no solver de repositorio, ni red. Orden topológico con desempate lexicográfico; revisa dependencias transitivas, modelos y campos duplicados, referencias y propietario. Maps ordenados; SHA-256 de JSON serializado por contratos Rust, no RFC 8785 universal. Orden de módulos de entrada no altera snapshot. El digest de paquete conserva el orden de listas en los archivos parseados; reordenar listas puede cambiar hash aun si resultado equivalente. Cambios de formato del serializador requieren versionado; la representación canónica debe mantenerse en lectores/escritores futuros. Hash detecta modificaciones accidentales, no firma ni autenticidad.
## Ciclo de vida de módulos
```mermaid
stateDiagram-v2
  [*] --> Candidate
  Candidate --> Validated: dependencias y tipos
  Candidate --> Rejected: inválido
  Validated --> Active: publish en Tx
  Validated --> Rejected: conflicto o CAS
  Active --> Historical: nueva generación
  Historical --> Active: rollback del puntero
```
Plan = compile sin acceso a PostgreSQL. Instalación = publicar candidato completo, con revisión esperada 0 cuando no exista. Upgrade = nueva versión explícita, compatible aditiva (no baja versión, remoción, cambio de dueño/tipo/required o nuevo obligatorio en modelo existente); misma versión/digest solamente. Sin desinstalación física o edición de campos; futuro migration planner y aprobación. El historial guarda digest por tenant/module/version; no permite reusar una versión con otra definición incluso tras rollback. Guarda snapshot efectivo y manifest versions/digests, no bytes originales de paquetes: operador debe retener paquetes fuente. No hay catálogo remoto.
## Modelo persistente
| Tabla | Clave y responsabilidad |
|---|---|
| metadata_admin | tenant+actor, rol de gestión activo |
| module_artifact | tenant+module_id+version; hash inmutable |
| registry_generation | tenant+generation, snapshot JSONB y SHA-256 |
| registry_active | tenant PK, FK compuesta a generación, revisión monotónica |
| registry_audit | tenant+revision, generación, actor, acción |
Rol arum_meta independiente, grants mínimos, FORCE RLS en cinco tablas, contexto arum.meta_tenant y arum.meta_actor transaction-local, actor autorizado en cada transacción. Registro común a todas las compañías del mismo tenant; seguridad de registros de negocio de 1B no cambia. arum_app no accede a metadata en 1C; integración futura con proyección de solo lectura y autorización. Sin acceso DB para clientes. GUC no autentica, quien posea credencial puede cambiarla; RLS no defiende contra credencial comprometida. LabAdmin fijo no autentica. La fase no resuelve revocación simultánea ni seguridad de red productiva.
## Publicación y rollback
1. Compilar fuera de Tx. Abrir Tx con app role específico y membresía. Tomar advisory lock por tenant (serializa escritor confiable, hash collision solo contención). Leer snapshot activo y verificar digest.
2. Verificar expected_revision CAS. Si digest igual a activo, no-op; revisar compatibilidad con activo; comprobar catálogo inmutable de versión. Insertar artefactos nuevos, generación (id = siguiente revisión), actualizar puntero y auditoría. Todo en misma Tx. Error aborta; no se activa parcial.
3. Rollback selecciona una generación histórica del mismo tenant, comprueba hash y CAS. Revisión sigue creciendo aunque generación disminuya; no elimina datos históricos. No hace downgrade físico ni migra registros, solo metadatos. Antes de conectar campos a datos reales, imponer compatibilidad de esquema/rollout y plan de rollback; no reutilizar este mecanismo ciegamente.
4. Riesgos: credencial con SQL directo podría escribir snapshot/digest inválido o saltar transiciones; privilegios y aplicación confiable son parte del límite. Sin firma, no prometer tamper-proof; sin backup probado, no prometer recuperación. Pruebas fallidas impiden promoción.
## Siguiente F1D
API Axum con identidad OIDC, contratos de metadata read-only asociados a tenant/compañía autorizados y publicación separada de acceso empresarial. Nunca delegar actor/rol a cliente. Después F1E render React bajo AST allowlist.
