# Module Distribution

## Purpose

Distribuir módulos reproducibles y administrar su activación con controles de procedencia, licencia y acceso separados del Core.

## ADDED Requirements

### Requirement: Paquetes reproducibles y trazables

El empaquetador SHALL generar contenido reproducible e incluir manifiesto, requisitos de compatibilidad, licencia, inventario de archivos y avisos aplicables. SHALL excluir secretos, fixtures privados y rutas fuera del módulo.

#### Scenario: Empaquetado repetido
- **WHEN** se empaquetan las mismas entradas en dos laboratorios
- **THEN** coinciden los digests y el contenido declara su licencia y dependencias.

#### Scenario: Entrada insegura
- **WHEN** un archivo apunta fuera del módulo o el contenido está excluido por la política
- **THEN** el empaquetador rechaza la entrada sin emitir un paquete final.

### Requirement: Cierre de dependencias de la edición abierta

La distribución abierta SHALL poder compilar, probarse y ejecutarse con un grafo formado únicamente por módulos y dependencias de licencia abierta aprobada.

#### Scenario: Dependencia comercial desde un módulo comunitario
- **WHEN** la validación encuentra una dependencia comercial en el grafo transitivo abierto
- **THEN** rechaza la composición abierta e identifica el recorrido de la dependencia.

### Requirement: Activación gobernada

Tras habilitar la administración en servidor, la activación SHALL verificar identidad, alcance, permiso, revisión esperada, procedencia y digest. Si el módulo requiere suscripción SHALL comprobar también el derecho de activación por separado. Una comprobación fallida SHALL conservar la generación vigente.

#### Scenario: Suscripción sin permiso de administración
- **GIVEN** un usuario con suscripción válida que carece de permiso en el tenant
- **WHEN** solicita activar el módulo
- **THEN** la petición se deniega y no se modifica el registro.

#### Scenario: Artefacto alterado
- **WHEN** un paquete presentado para activación difiere del digest aprobado
- **THEN** se rechaza sin sustituir la generación activa.

### Requirement: Continuidad de los datos comerciales

La política comercial SHALL separar las nuevas operaciones premium de la conservación de datos. La expiración de una suscripción SHALL preservar el acceso de lectura y exportación autorizado y la integridad de las transacciones en curso.

#### Scenario: Expiración con procesos activos
- **WHEN** expira el derecho de uso de un módulo comercial
- **THEN** se impiden nuevas operaciones premium sujetas a suscripción, se conserva la lectura y exportación con ACL y se aplica una transición operativa controlada para los procesos iniciados.
