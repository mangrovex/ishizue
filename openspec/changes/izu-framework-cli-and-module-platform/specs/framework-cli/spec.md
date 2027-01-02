# Framework CLI

## Purpose

Permitir que autores y CI creen y verifiquen proyectos y módulos de Ishizue con el mismo ejecutable y resultados repetibles.

## ADDED Requirements

### Requirement: Creación segura de proyectos y módulos

`izu init` y `izu module new` SHALL generar estructuras válidas en rutas explícitas sin pisar archivos existentes ni dejar un proyecto parcial si falla la generación.

#### Scenario: Creación y colisión
- **GIVEN** un directorio nuevo y un identificador de módulo válido
- **WHEN** se ejecutan los comandos de creación
- **THEN** se generan manifiestos que pasan validación, y un segundo intento en el mismo destino reporta la colisión y conserva los archivos.

### Requirement: Validación y planificación local

`izu module validate`, `izu module plan` y `izu module pack` SHALL operar con entradas locales y comprobar los contratos de módulo. La planificación y el empaquetado SHALL usar un lock compatible o rechazar la operación en modo bloqueado.

#### Scenario: Integración sin credenciales
- **WHEN** CI ejecuta los tres comandos sin red, base de datos ni credenciales, con módulos y lock válidos
- **THEN** valida, genera el plan y empaqueta el módulo con los mismos resultados en ejecuciones equivalentes.

### Requirement: Interfaz de automatización

Los comandos de autoría SHALL ofrecer ayuda y versión y admitir salida JSON versionada para resultados y diagnósticos de validación, planificación y empaquetado. Los errores SHALL devolver código de salida distinto de cero y omitir secretos.

#### Scenario: Paquete con una referencia inválida
- **WHEN** CI solicita validación JSON de una acción que apunta a un permiso desconocido
- **THEN** recibe un diagnóstico estructurado con código y ubicación, sin artefacto parcial ni valor secreto.

### Requirement: Compatibilidad del CLI experimental

El CLI SHALL mantener el comando experimental `plan <module-dir>...` durante la transición. Los comandos existentes de administración de laboratorio SHALL conservar su restricción a fixtures hasta contar con una ruta administrativa autorizada.

#### Scenario: Publicación con identidad de laboratorio
- **WHEN** se intenta usar la ruta de laboratorio en un tenant fuera del alcance sintético
- **THEN** el CLI rechaza la operación y el registro no cambia.
