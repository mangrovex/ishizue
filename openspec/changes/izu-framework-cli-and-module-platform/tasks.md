# Tasks

## 1. Contratos e inventario

- [x] 1.1 Registrar los consumidores de `arum-meta-cli` y la línea base de comandos, migraciones y Compose. Verificar los hashes e inventariar las referencias de CI, RustRover y scripts.
- [x] 1.2 Versionar los esquemas del manifiesto, lock y salida JSON. Verificar un ejemplo válido y diagnósticos estables para versión, ruta, permiso y dependencia inválidos.

## 2. MVP local de izu

- [x] 2.1 Extender ayuda y versión y conservar `izu plan`. Probar salida válida, código de error y compatibilidad de scripts de laboratorio.
- [x] 2.2 Implementar `init` y `module new`. Verificar generación válida, repetición sin sobrescritura y ausencia de archivos parciales ante fallos.
- [x] 2.3 Reusar el compilador para `module validate`, `module plan --write-lock` y `module plan --locked`. Probar sin red la igualdad entre permutaciones y el rechazo de ciclos, lock obsoleto y contenido alterado.
- [x] 2.4 Implementar `module pack --locked` con inventario, licencia y avisos. Verificar dos artefactos idénticos y rechazo de rutas externas y contenido excluido.
- [x] 2.5 Añadir un ejemplo comunitario, documentar los comandos y ejecutar el recorrido completo en macOS ARM64 sin servicios de release.
- [ ] 2.6 Ejecutar en CI alojada la matriz Linux ARM64 y x86-64 ya configurada para el ejemplo y registrar ambas conclusiones.

## 3. Transición de repositorio

- [ ] 3.1 Trasladar el directorio del CLI a `apps/izu` conservando el binario y los consumidores mediante una transición explícita. Verificar Cargo, comandos históricos, RustRover y CI desde un checkout limpio.
- [ ] 3.2 Crear `modules/community/` con el primer ejemplo empresarial y conectar el contrato al piloto CRM. Verificar ejecución abierta independiente del catálogo privado y paridad de los fixtures existentes.
- [ ] 3.3 Ejecutar una prueba acumulada de aislamiento y reversión en un laboratorio nuevo. Verificar hashes de migraciones, Compose y los resultados pendientes de 1K sin reutilizar evidencia.

## 4. Activación y distribución gobernadas

- [ ] 4.1 Implementar preflight y activación en servidor con digest, revisión, permiso y registro transaccional. Verificar concurrencia, intento cruzado entre tenants, paquete alterado, SoD y rollback de metadatos.
- [ ] 4.2 Verificar en CI los grafos y artefactos de catálogo abierto y privado. Probar un paquete abierto válido y el rechazo a una dependencia comercial transitiva del catálogo abierto.
- [ ] 4.3 Implementar la política de derecho de activación y continuidad de datos para un complemento de prueba. Verificar suscripción sin permiso, expiración con procesos iniciados y exportación autorizada.
- [ ] 4.4 Validar licencia, avisos, SBOM y matriz de compatibilidad del paquete final del primer complemento. Registrar aprobación de titularidad, soporte y condiciones comerciales antes de distribuirlo.

## Workflow follow-up

- Mantener el gate 1K abierto y completar sus verificaciones en el cambio correspondiente.
- Archivar el cambio solo cuando se hayan implementado y verificado sus deltas. El hito CLI local se puede aceptar por separado como incremento experimental.
- Desglosar los dominios posteriores en cambios independientes según el [roadmap](../../../docs/ROADMAP_IZU.md).

La [validación del MVP](../../../docs/VALIDACION_IZU.md) registra el laboratorio local, el inventario de consumidores y el lock candidato.
