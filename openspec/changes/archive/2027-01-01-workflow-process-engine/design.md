# Design
Ver docs/FASE1G.md, ADR-1G-001/002 y Mermaid. DAG inmutable validado contra catálogo. Estado activo implica rol y SLA. Inicio y transición lock record, comprobar actor/rol/estado/deadline/CAS, llamar acción terminal 1F, persistir registro, instancia y eventos en transacción. Evitar bypass por acción directa/edición. Bandeja por rol, visor de grafo, no asignación individual, escalación manual, eventos no relay.

## Filtro y navegación de la bandeja

El GET existente por modelo acepta `overdue_only` opcional. PostgreSQL aplica el filtro por vencimiento antes de paginar junto con tenant, empresa y rol de la UoW. La lista previa permanece como comportamiento por defecto. El cliente usa la lectura de proceso para abrir una tarea y el catálogo y la lectura de aplicaciones para mostrar el registro original. Las transiciones usan el endpoint existente. Un conflicto limpia la selección obsoleta, y un cambio de empresa o una denegación invalida los datos locales. No hay cambios de esquema.
