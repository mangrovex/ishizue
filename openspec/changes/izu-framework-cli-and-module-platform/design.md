# Diseño de Ishizue e izu

## Context

El workspace Rust incluye un compilador de paquetes y snapshots en `arum-metadata`, un registro PostgreSQL, un gateway Axum, un worker, el cliente React y la fundación empresarial con el piloto CRM. `apps/arum-meta-cli` ya genera el binario `izu`. Su comando `plan` compila metadatos locales. `active`, `publish` y `rollback` usan identidades sintéticas de laboratorio y no son una interfaz de administración de producto. El diseño reutiliza estos puntos de entrada y conserva las especificaciones archivadas como línea base.

## Goals / Non-Goals

- Entregar primero un CLI útil sin base de datos y con proyectos generados que puedan validarse y empaquetarse en CI.
- Fijar una frontera de módulos estable para publicar aplicaciones empresariales abiertas y complementos comerciales.
- Migrar el árbol mediante cortes comprobables que preserven el comportamiento, las migraciones 0001–0009 y los contratos vigentes.
- El primer incremento termina con el CLI local y un módulo comunitario de ejemplo. La administración remota, la publicación de artefactos, el registro comercial y los cambios de esquema siguen sus propios criterios de aprobación.

## Decisions

### Runtime compartido y módulos por dominio

El Core sigue siendo un monolito modular Rust con API Axum, PostgreSQL y un worker RabbitMQ. Las aplicaciones de negocio dependen de contratos públicos del Core y pueden declarar dependencias explícitas entre sí. Un módulo aporta manifiesto TOML, modelos, vistas, permisos, acciones y workflows cuando los necesita. El compilador construye un snapshot versionado. El gateway conserva la validación de las acciones y deriva identidad, permisos y scope en servidor. Los invariantes de dominio se ejecutan en servicios tipados con UnitOfWork, RLS y control de revisión. El worker conserva outbox/inbox, idempotencia y su identidad restringida.

```mermaid
flowchart LR
  A[Autor o CI] --> B[CLI izu local]
  B --> C[Compilador y contratos]
  C --> D[Plan, lock y paquete]
  D --> E[Administración autorizada]
  E --> F[Registro de módulos por tenant]
  UI[Cliente web] --> G[Gateway y servicios tipados]
  F --> G
  G --> H[PostgreSQL con RLS]
  H --> W[Worker e integración]
```

Adoptamos de Odoo 20 Community el ciclo de módulos y las interfaces entre aplicaciones. De Axelor, la composición de vistas, modelos y acciones declarativos. ERPForAll guía los flujos de negocio y sus dependencias. Las estructuras de paquetes y su implementación se diseñan sobre los contratos actuales de Ishizue. [Arquitectura de Odoo 20](https://www.odoo.com/documentation/20.0/developer/tutorials/getting_started/01_architecture.html) · [Módulos de Axelor](https://docs.axelor.com/adk/latest/dev-guide/modules/index.html) · [ERPForAll](https://github.com/IndoERP/ERPForAll)

### Árbol objetivo y transición

```text
ishizue_core/
├── Cargo.toml, Cargo.lock, LICENSE
├── apps/
│   ├── izu/                   # CLI de autoría y adaptador administrativo futuro
│   ├── arum-api/              # gateway y composición del runtime
│   ├── arum-integration/      # worker
│   ├── arum-governance/       # operaciones administrativas específicas
│   └── arum-web/              # cliente React
├── crates/                    # kernel, metadatos, persistencia, seguridad y motores
├── contracts/                 # OpenAPI y esquemas públicos versionados de módulos
├── modules/
│   └── community/             # módulos empresariales propios de código abierto
├── examples/                  # ejemplos izu y fixtures sintéticos
├── localizations/             # perfiles técnicos y futuras extensiones por país
├── infra/, ops/, scripts/     # operación y verificación aislada
├── release-policy/            # política de artefactos y avisos
├── docs/, openspec/, website/
└── compose*.yaml              # archivos existentes
```

| Ruta actual | Trabajo de transición |
| --- | --- |
| `apps/arum-meta-cli` | Ampliar el binario existente y adaptar los comandos actuales. Mover el directorio a `apps/izu` en un cambio mecánico separado después de validar scripts, CI y RustRover. Conservar inicialmente el nombre de paquete Cargo y el nombre de binario. |
| `crates/arum-*` | Mantener nombres y rutas en el primer incremento. Usar `contracts/` para estabilizar las interfaces públicas antes de extraer SDK o renombrar crates. |
| `modules/sales.core`, `modules/sales.review`, `applications/`, `workflows/` | Mantener las rutas consumidas por pruebas y publicar un ejemplo nuevo. Tras estabilizar el contrato, trasladar o adaptar estos insumos por cortes con pruebas de compatibilidad. |
| `crates/arum-persistence/migrations/` | Conservar la ruta y los bytes de 0001–0009. Cualquier cambio posterior será aditivo y se verificará por separado. |
| Complementos comerciales | Workspace y distribución privados fuera del repositorio público. Dependen del Core y de sus contratos publicados. El Core y el catálogo abierto compilan sin ellos. |

### CLI, contrato y reproducibilidad

El primer recorrido previsto es `izu init <dir>`, `izu module new <id>`, `izu module validate`, `izu module plan --write-lock`, `izu module plan --locked`, `izu module pack --locked`. El manifiesto de proyecto declara los módulos locales explícitamente. El lock `izu.lock` guarda versión de formato, compatibilidad, versiones resueltas y digests en orden determinista. Cargo.lock fija dependencias del binario Rust. La salida JSON distingue versión de esquema, diagnósticos y resultado. Empaquetar en temporal y promover mediante escritura atómica. Ustar o ZIP y algoritmo de normalización se fijarán con una prueba de igualdad de bytes en dos rutas. Las operaciones de red y activación quedan fuera de este recorrido.

El contrato de administración posterior contempla preflight de compatibilidad, plan ligado al digest y a la revisión, autorización del servidor, aplicación atómica y rollback del puntero de metadatos con auditoría. Una reversión de metadatos conserva el historial. Una migración de datos requiere un procedimiento separado de recuperación comprobada. El CLI de usuario presenta credenciales de alcance mínimo a la API de administración. El cliente y los módulos no reciben credenciales PostgreSQL.

### Edición abierta, complementos y servicios

- **Core y productos abiertos.** Core, CLI, contratos, SDK futuro y primeros módulos empresariales originales bajo MIT como política inicial. El catálogo abierto debe permitir instalar y ejecutar el flujo de ventas comunitario sin licencia comercial. Cada paquete declara titularidad, licencia y avisos.
- **Complementos comerciales.** Candidatos para pilotos pagados incluyen conectores mantenidos con SLA, analítica avanzada y herramientas de administración de múltiples instalaciones. Los módulos comerciales consumen los contratos públicos. Su derecho de uso y ciclo de actualización se gestionan fuera de las ACL y de la lógica del Core.
- **Servicios comerciales sobre la edición abierta.** Implementación, soporte, migración, alojamiento gestionado y formación. Probar primero una oferta de implementación y soporte. Evaluar suscripciones por instalación o empresa después del primer piloto. Mantener exportación de datos y recuperación documentadas.
- **Condición para distribuir.** Aprobar titularidad y aportes, licencias directas y transitivas, separación de catálogos y CI, avisos, SBOM, matriz de soporte y condiciones de suscripción. La licencia comercial y el precio quedan para revisión antes de vender. El modelo se inspira en la oferta modular y de servicios de Odoo. [Ediciones y servicios de Odoo](https://www.odoo.com/documentation/20.0/developer/tutorials/getting_started/01_architecture.html#odoo-editions)

## Risks / Trade-offs

- **Rutas y herramientas.** Cambiar el árbol demasiado pronto puede romper scripts, fingerprints, configuraciones y empaquetado. Hacer el traslado en un corte separado con paridad de tests y sin editar los Compose.
- **Contratos abiertos.** Un API prematuramente estable limita la evolución. Versionar esquemas y matrices de compatibilidad. Usar primero el piloto como consumidor real antes de declarar una API estable.
- **Catálogos y licencias.** Una dependencia comercial transitiva o una licencia mal declarada daña la distribución comunitaria. Probar el grafo abierto, revisar la procedencia y mantener CI y artefactos separados.
- **Seguridad y operación.** Las extensiones no elevan permisos, las denegaciones no conceden derechos y la suscripción no reemplaza OIDC, RLS o SoD. Probar fallos de activación, concurrencia, recuperación y comportamiento al vencer derechos de uso.
- **Liberación.** El gate 1K conserva sus criterios, incluido el bloqueo de DHI y Jaeger. Cada hito funcional requiere pruebas aisladas y cualquier candidato de distribución requiere aprobación de su nueva evidencia.
