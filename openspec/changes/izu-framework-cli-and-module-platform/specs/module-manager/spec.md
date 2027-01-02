# Module Manager Delta

## ADDED Requirements

### Requirement: Plan bloqueado de composición

El gestor SHALL producir un plan determinista con versión del formato, compatibilidad del framework y orden de activación. El lock SHALL identificar cada módulo por identificador, versión y digest, y registrar las dependencias resueltas. En modo bloqueado SHALL rechazar faltantes, alteraciones y diferencias de composición.

#### Scenario: Orden de entrada distinto
- **GIVEN** dos listas permutadas de los mismos paquetes válidos
- **WHEN** se calcula el plan con el mismo contexto de compatibilidad
- **THEN** el orden resuelto, el lock y el digest del plan coinciden.

#### Scenario: Versión idéntica con bytes distintos
- **WHEN** el contenido de un paquete cambia conservando el identificador y versión del lock
- **THEN** el gestor rechaza el plan bloqueado sin descargar sustitutos ni modificar el registro.
