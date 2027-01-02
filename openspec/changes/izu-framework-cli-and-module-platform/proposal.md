# Proposal

## Why

Ishizue ya tiene un runtime experimental de metadatos y un binario `izu`, pero su ciclo de trabajo mezcla planificación local y operaciones restringidas al laboratorio. Para convertirlo en una plataforma extensible hace falta un CLI reproducible, contratos de módulos reutilizables y una frontera de distribución que permita sostener el Core abierto con productos y servicios comerciales.

## What Changes

- Definir el CLI `izu` para iniciar proyectos, generar módulos, validar, planificar y empaquetar con herramientas locales. Mantener el camino de compatibilidad del CLI experimental durante la transición.
- Ampliar la especificación del gestor de módulos con un plan reproducible y un lock independiente de Cargo.lock. Reutilizar el compilador de metadatos y mantener los invariantes de publicación.
- Definir distribución reproducible de módulos y, como segunda entrega, activación administrativa gobernada. El plan distingue la disponibilidad de una capacidad comercial de los permisos del usuario sobre los datos.
- Organizar un árbol objetivo para Core, aplicaciones ejecutables, módulos empresariales abiertos y distribución comercial externa. Situar la transición y cada dominio en el orden de entrega del roadmap.
- Mantener el gate 1K abierto. La autorización de releases, el modelo comercial definitivo y los módulos de negocio posteriores tienen sus propias puertas de aprobación.

## Capabilities

### New Capabilities

- `framework-cli` — Contrato del ejecutable izu y ciclo local de autoría.
- `module-distribution` — Artefactos verificables y política de dependencias y activación por catálogo.

### Modified Capabilities

- `module-manager` — Plan determinista y lock de módulos suministrados explícitamente.

## Impact

Cambios futuros en `apps/arum-meta-cli`, `crates/arum-metadata`, contratos y pruebas. La activación gobernada requiere integrar los mecanismos de identidad, gobierno y registro persistente en una entrega posterior. La propuesta no modifica el código, Cargo.lock, las migraciones 0001–0009, el Compose existente ni la evidencia aprobada de 1K. La distribución comercial se planifica sobre extensiones originales y contratos públicos. [Odoo 20 Community y sus ediciones](https://www.odoo.com/documentation/20.0/developer/tutorials/getting_started/01_architecture.html) · [Módulos de Axelor](https://docs.axelor.com/adk/latest/dev-guide/modules/index.html) · [ERPForAll](https://github.com/IndoERP/ERPForAll)
