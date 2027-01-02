# Hoja de ruta de Ishizue y del CLI izu

Propuesta en revisión. El primer resultado es un CLI local utilizable. La ampliación empresarial abierta y la oferta comercial se entregan después, sobre los mismos contratos públicos. El [diseño y árbol objetivo](../openspec/changes/izu-framework-cli-and-module-platform/design.md) define la transición. Los [deltas OpenSpec](../openspec/changes/izu-framework-cli-and-module-platform/specs/) fijan los comportamientos verificables.

| Hito | Entrega | Criterio de salida |
| --- | --- | --- |
| 0 · Línea base | Inventario de la plataforma experimental, contratos y dependencias. Preparar la transición de rutas. | El diseño identifica consumidores del CLI actual y registra hashes y compatibilidad de la línea base. |
| 1 · izu experimental | `init`, `module new`, `module validate`, `module plan`, `module pack`, lock y diagnósticos JSON. | Un checkout limpio puede generar, validar y empaquetar el ejemplo sin red ni base de datos. Dos ejecuciones producen los mismos bytes. Un paquete alterado o incompatible falla. |
| 2 · Plataforma de módulos | Árbol reorganizado por cortes, catálogo comunitario, contratos de extensión y activación administrativa gobernada. | Un módulo abierto se instala en un tenant aislado. Un segundo tenant no puede leerlo ni activarlo fuera de su scope. Una activación concurrente conflictiva deja el historial coherente. |
| 3 · Primer producto abierto | Maestros 2A, bandeja de aprobaciones, CRM y ventas. Aprovechar el piloto ya archivado y cerrar el flujo de oportunidad, cotización y pedido. | El recorrido opera sin catálogo comercial. Usuarios de otra empresa quedan aislados y reintentar una confirmación no duplica el pedido. |
| 4 · Cadena operativa abierta | Compras, inventario, entregas y libro mayor básico. Integrar facturación y conciliación de compras cuando sus contratos estén listos. | Recepciones parciales y despachos generan movimientos trazables. Facturas, pagos y reversos mantienen integridad contable bajo concurrencia. |
| 5 · Oferta comercial piloto | Implementación y soporte sobre la edición abierta. Probar un solo complemento privado, con derechos de uso, soporte, actualización y salida de datos. | Un cliente piloto valida un flujo pagado y su costo de soporte. La edición abierta conserva un build independiente. Se prueban compatibilidad, expiración y exportación. |
| 6 · Ampliación | Manufactura y calidad tras stock, personas y proyectos tras maestros, y localizaciones tras revisión por país. Añadir distribución gestionada y un canal de socios cuando exista demanda comprobada. | Cada dominio tiene OpenSpec, escenarios de extremo a extremo y dependencias explícitas. Las variantes comerciales acreditan titularidad, avisos, costo de mantenimiento y condiciones de soporte. |

## Sostenibilidad

La edición abierta incluye el núcleo, herramientas de autoría y módulos empresariales que permiten operar el primer flujo completo. Se puede cobrar por implementación, migración, alojamiento, formación y soporte sobre esa edición. Los complementos comerciales ofrecen capacidades adicionales mediante paquetes con contratos de mantenimiento y compatibilidad propios.

Priorizar una vertical con maestros, ventas y despacho. Medir tiempo de instalación y llegada al primer flujo útil, horas de soporte por instalación, costo de actualizaciones, conversión de pilotos pagados y renovación. La selección del primer complemento, su precio y sus condiciones se decide con evidencia de clientes y revisión de las obligaciones de distribución. [Modelo modular y servicios de referencia de Odoo 20](https://www.odoo.com/documentation/20.0/developer/tutorials/getting_started/01_architecture.html#odoo-editions)

## Evidencia de liberación

La aprobación de Cargo.lock y Rust 1.92.0 corresponde a la línea base registrada. Si el nuevo CLI requiere cambiar dependencias o toolchain, el nuevo lock se genera y revisa para el commit candidato. El [gate 1K](../openspec/changes/verification-release-readiness/tasks.md) permanece abierto. DHI y Jaeger siguen pendientes y las pruebas tempranas de izu pueden avanzar sin ellos. La [hoja de ruta funcional anterior](ROADMAP_ERP.md) conserva el inventario de dominios y sus escenarios detallados.
