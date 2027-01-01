# Evidencia de GitHub — 31/12/2026
Lecturas de archivos mediante GitHub, solo GET/búsqueda sin modificación. Refs de ramas consultadas: Odoo 19.0 `96a5827dd8ffdae00a57ccfee0339d12c3b34695`; Axelor main `705e2f301eddd1508db75a86c8921f02898df6a4`. Los primeros archivos se consultaron por rama; las referencias SHA identifican el HEAD observado, no una comprobación de cada blob contra ese commit. Los marcados SHA se recuperaron por commit. No se clonó/ejecutó ningún proyecto. Hallazgos parafraseados.

| ID | Archivo observado | Ref leída | Hallazgo |
|---|---|---|---|
| SRC-01 | [odoo/orm/models.py](https://github.com/odoo/odoo/blob/19.0/odoo/orm/models.py) | rama | Metaclase, nombres de modelos y herencia |
| SRC-02 | [odoo/orm/registry.py](https://github.com/odoo/odoo/blob/19.0/odoo/orm/registry.py) | rama | Registry de BD y carga |
| SRC-03 | [odoo/orm/environments.py](https://github.com/odoo/odoo/blob/19.0/odoo/orm/environments.py) | rama | Contexto de usuario y transacción |
| SRC-04 | [odoo/modules/loading.py](https://github.com/odoo/odoo/blob/19.0/odoo/modules/loading.py) | rama | Grafo de módulos, instalación y actualización |
| SRC-05 | [odoo/addons/base/models/ir_rule.py](https://github.com/odoo/odoo/blob/19.0/odoo/addons/base/models/ir_rule.py) | rama | Reglas por modelo, modo y dominio |
| SRC-06 | [odoo/addons/base/models/ir_ui_view.py](https://github.com/odoo/odoo/blob/19.0/odoo/addons/base/models/ir_ui_view.py) | rama | Herencia y validación de vistas XML |
| SRC-07 | [LICENSE](https://github.com/odoo/odoo/blob/19.0/LICENSE) | rama | Licencia raíz LGPLv3 |
| SRC-08 | [addons/sale/__manifest__.py](https://github.com/odoo/odoo/blob/19.0/addons/sale/__manifest__.py) | rama | Ejemplo manifiesto y dependencias |
| SRC-09 | [axelor-core/build.gradle](https://github.com/axelor/axelor-open-platform/blob/main/axelor-core/build.gradle) | rama | Guice, Groovy, Hibernate |
| SRC-10 | [axelor-web/build.gradle](https://github.com/axelor/axelor-open-platform/blob/main/axelor-web/build.gradle) | rama | RESTEasy y compilación frontend |
| SRC-11 | [axelor-tools/build.gradle](https://github.com/axelor/axelor-open-platform/blob/main/axelor-tools/build.gradle) | rama | Herramientas Java y JAXB |
| SRC-12 | [axelor-core/src/main/java/com/axelor/meta/MetaStore.java](https://github.com/axelor/axelor-open-platform/blob/main/axelor-core/src/main/java/com/axelor/meta/MetaStore.java) | rama | Consultas de acciones, permisos y metadatos |
| SRC-13 | [axelor-core/src/main/java/com/axelor/db/JPA.java](https://github.com/axelor/axelor-open-platform/blob/main/axelor-core/src/main/java/com/axelor/db/JPA.java) | rama | JPA, EntityManager e Hibernate |
| SRC-14 | [axelor-core/src/main/java/com/axelor/meta/ActionHandler.java](https://github.com/axelor/axelor-open-platform/blob/main/axelor-core/src/main/java/com/axelor/meta/ActionHandler.java) | rama | Acciones, permisos, eventos y contexto |
| SRC-15 | [axelor-front/package.json](https://github.com/axelor/axelor-open-platform/blob/main/axelor-front/package.json) | rama | React TypeScript Vite |
| SRC-16 | [LICENSE](https://github.com/axelor/axelor-open-platform/blob/main/LICENSE) | rama | Licencia raíz AGPLv3 |
| SRC-17 | [axelor-core/src/main/java/com/axelor/meta/loader/XMLViews.java](https://github.com/axelor/axelor-open-platform/blob/705e2f301eddd1508db75a86c8921f02898df6a4/axelor-core/src/main/java/com/axelor/meta/loader/XMLViews.java) | SHA | Valida XML mediante XSD y consulta vistas |
| SRC-18 | [axelor-core/src/main/java/com/axelor/db/JpaSecurity.java](https://github.com/axelor/axelor-open-platform/blob/705e2f301eddd1508db75a86c8921f02898df6a4/axelor-core/src/main/java/com/axelor/db/JpaSecurity.java) | SHA | Interfaz de controles de acceso |
| SRC-19 | [odoo/addons/base/models/ir_model.py](https://github.com/odoo/odoo/blob/96a5827dd8ffdae00a57ccfee0339d12c3b34695/odoo/addons/base/models/ir_model.py) | SHA | Metadatos de modelos/campos |
| SRC-20 | [addons/web/static/src/views/view_service.js](https://github.com/odoo/odoo/blob/96a5827dd8ffdae00a57ccfee0339d12c3b34695/addons/web/static/src/views/view_service.js) | SHA | Servicio de vistas cliente |
| SRC-21 | [odoo/orm/fields.py](https://github.com/odoo/odoo/blob/96a5827dd8ffdae00a57ccfee0339d12c3b34695/odoo/orm/fields.py) | SHA | Campos y dependencias |
| SRC-22 | [axelor-core/src/main/java/com/axelor/meta/loader/ModuleManager.java](https://github.com/axelor/axelor-open-platform/blob/705e2f301eddd1508db75a86c8921f02898df6a4/axelor-core/src/main/java/com/axelor/meta/loader/ModuleManager.java) | SHA | Gestión de dependencias y actualización |
| SRC-23 | [axelor-core/src/main/java/com/axelor/meta/loader/ViewGenerator.java](https://github.com/axelor/axelor-open-platform/blob/705e2f301eddd1508db75a86c8921f02898df6a4/axelor-core/src/main/java/com/axelor/meta/loader/ViewGenerator.java) | SHA | Generación de vistas computadas |
| SRC-24 | [axelor-tools/src/main/java/com/axelor/tools/code/entity/EntityGenerator.java](https://github.com/axelor/axelor-open-platform/blob/705e2f301eddd1508db75a86c8921f02898df6a4/axelor-tools/src/main/java/com/axelor/tools/code/entity/EntityGenerator.java) | SHA | Generación de entidades y extensiones |
| SRC-25 | [axelor-core/src/main/resources/domain-models.xsd](https://github.com/axelor/axelor-open-platform/blob/705e2f301eddd1508db75a86c8921f02898df6a4/axelor-core/src/main/resources/domain-models.xsd) | SHA | Esquema declarativo de modelos |
| SRC-26 | [axelor-core/src/main/resources/object-views.xsd](https://github.com/axelor/axelor-open-platform/blob/705e2f301eddd1508db75a86c8921f02898df6a4/axelor-core/src/main/resources/object-views.xsd) | SHA | Esquema declarativo de vistas y acciones |

Consulta tentativa de Generator.java devolvió 404; se localizó EntityGenerator.java mediante árbol Git. KAIROS: Manual Maestro Entrega 09 rev 0.10, revisión 24/12/2026, portada y primeras fases; skill odoo-scope-governance, referencias de gates, gobernanza, alcance, seguridad y OpenSpec. OpenSpec: [repositorio oficial](https://github.com/Fission-AI/OpenSpec); estructura propuesta, CLI no ejecutada. Licencias: [LGPLv3](https://www.gnu.org/licenses/lgpl-3.0.html), [AGPLv3](https://www.gnu.org/licenses/agpl-3.0.html). Todo el análisis es estático y parcial, no auditoría exhaustiva ni prueba funcional.
