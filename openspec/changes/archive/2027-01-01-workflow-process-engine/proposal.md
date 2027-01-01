# Change: workflow-process-engine
## Why
Gobernar el ciclo de vida de registros declarativos con tareas, segregación y plazos.
## What Changes
Crate workflow, definición v1, instancia y evento, CLI, FSM, acciones 1F, SLA, bandeja React, cinco operaciones REST.
## Impact
Migración 0006, kernel ABI 0.3.0 conservada; guardas para rutas 1F; no producción, no motor distribuido ni editor BPMN.

## Bandeja de tareas y aprobaciones

Ampliar la bandeja por rol del flujo actual con filtro de vencimiento, actualización del listado y acceso al registro original con la proyección autorizada. Reutilizar los comandos de transición y su control de revisión.
