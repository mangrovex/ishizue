# Arumbral — plataforma empresarial nativa de Rust
## Documento maestro de ingeniería · Fase 0
Versión 0.1.0 · 31/12/2026 · Autoridad de decisión: pendiente de designación formal  
Estado: **READY FOR REVIEW en G0; G1/G2 NOT READY; no autorizado para construcción productiva.**

## 1. Visión y tesis estratégica
Construir una Enterprise Application Platform (EAP) original, que permita desarrollar aplicaciones de negocio componibles y extensibles sin modificar el núcleo. Odoo Community aporta una referencia de composición de modelos, contexto, módulos y vistas; Axelor aporta separación plataforma/aplicaciones, generación de entidades y metamodelado. Rust aporta tipos, concurrencia y seguridad de memoria; no garantiza seguridad lógica ni superioridad de rendimiento. PostgreSQL conserva consistencia transaccional; React consume vistas declarativas con identidad propia. API-first y AI-ready: las acciones humanas, integraciones y futuros agentes atraviesan la misma autorización y auditoría.

**Producto de plataforma** (kernel, SDK, diseñador, extensiones) separado de **producto ERP** (CRM, ventas, compras, inventarios, contabilidad, etc.). No hay objetivo de compatibilidad binaria, de addon Odoo ni de ejecutar XML de Axelor. No se necesita reemplazar Odoo existente: coexistencia por conectores públicos, propiedad de datos clara y reconciliación.

### Objetivo medible del primer incremento
Un desarrollador puede instalar un módulo de contactos y ventas, y otro módulo que añada un campo, un fragmento de formulario, una validación y una acción sin tocar el original; un vendedor crea una cotización, un supervisor la aprueba y se genera un pedido una sola vez. Se ejercitan dos tenants, dos compañías por tenant, cambios concurrentes y denegaciones. El éxito es evidencia E2E, no cantidad de pantallas.
### Actores
Sponsor (financiación y estrategia); product owner (alcance y valor); arquitecto (contratos y ADR); ingeniería Rust y React (implementación); DBA/DevSecOps (datos y operación); QA (evidencia); seguridad/compliance (controles); usuarios piloto vendedor/supervisor (aceptación). Todos son roles propuestos, no personas ni firmas asignadas.

## 2. Investigación comparativa
Se inspeccionaron archivos públicos de Odoo Community 19.0 y Axelor Open Platform main, no Enterprise ni Studio propietario. Véase [registro de evidencia](research/repositorios.md). No se copiaron implementaciones, esquemas XSD, interfaces ni elementos visuales. No se escribió en GitHub.
| Dimensión | Odoo: observación | Axelor: observación | Arquitectura propuesta |
|---|---|---|---|
| Identidad de modelo | Clases y metaclase con extensiones por nombre | Entidades Java, definición de dominio XML, generación | Identificadores estables namespace/model, descriptor validado |
| Registro | Registry específico de BD y clases efectivas | MetaStore consulta campos, acciones, permisos, caché | Snapshot inmutable por despliegue/tenant, hash de esquema |
| Contexto | Environment vincula cursor, usuario, contexto y registro | ActionHandler recibe contexto, evalúa y dispara eventos | RequestContext inmutable; UnitOfWork explícita |
| Persistencia | ORM y campos con dependencias | JPA/Hibernate y EntityManager | SQLx detrás de repositorios y motor de consultas |
| Extender | _inherit y _inherits; composición dinámica y delegación | Generación amplía entidades de módulos padre | Parches de metadatos, composiciones, hooks explícitos |
| Módulos | Manifiesto y grafo de carga/actualización | ModuleManager registra dependencias y actualización | TOML, SemVer, resolución de DAG, migración y activación |
| Vistas | XML y reglas de herencia | XML validado por XSD y vistas computadas | AST JSON, parches por ID estable, React propio |
| Acciones | Métodos del negocio asociados a modelos | Registro de acciones, permisos y eventos | Comandos tipados y catálogo de capacidades explícito |
| Acceso | ACL, reglas de dominio por registro | Interfaz JpaSecurity y verificación por acción | RBAC + política ABAC acotada + RLS |
| Frontend | Servicio de vistas y registro JS | React/TypeScript/Vite en package.json | React/TS; renderizador de componentes propio |
| Licencia | LGPLv3, excepciones por archivo/dependencia | AGPLv3, excepciones por archivo/dependencia | Independiente; licencia pendiente de decisión |

**Inferencia:** reproducir la flexibilidad mediante metadatos no implica replicar MRO, reflexión JVM, Groovy, eval Python ni el API de Odoo. Campo calculado dinámico y modificación de esquema son áreas de alto riesgo. La extensibilidad debe ser verificable antes de construir módulos masivos.

## 3. Identidad: nombres candidatos
| Nombre | Historia propuesta (no etimología oficial) | Prefijo técnico | Concepto de identidad |
|---|---|---|---|
| **Arumbral** | Armazón + umbral: el núcleo resistente que abre acceso a aplicaciones nuevas | arum | Arco geométrico de tres piezas, vacío central, índigo #203D52 y cobre #C07843; logotipo tipográfico contemporáneo |
| **Raizora** | Raíz + aurora: infraestructura que sostiene un nuevo amanecer empresarial | rzra | Tres raíces que se unen en una rama, verde mangle #126B62 y oro #D8A34F |
| **Nexalume** | Nexo + lumen: conectar procesos y hacer visibles las reglas | nxl | Dos formas entrelazadas con centro luminoso, azul noche #182B46 y celeste #48C4DD |
Recomendación: Arumbral, por su metáfora de umbral y estructura. Naming de trabajo, no marca registrada ni búsqueda de disponibilidad. Antes de usar públicamente: búsqueda marcaria SENADI, mercados objetivo, dominios, repositorios, crates y conflicto fonético. No vincularlo comercialmente con Odoo/Axelor. No incorporar logos ajenos. Conceptos de isotipo escritos, no archivos gráficos terminados.

## 4. TOGAF ADM adaptado a producto (no certificación)
Preliminary/A: charter, patrocinio, criterios de inversión y principios; G0/G1. B: mapa de capacidades y primer proceso comercial; datos y actores responsables. C-data: modelos, ownership, consistencia, migración; C-app: contexto, contenedores, componentes y APIs. D: Rust, PostgreSQL, React, identidad, red, recuperación. E/F: opciones, roadmap y capacidad. G: conformidad de ADR, OpenSpec y gates G2/G3/G4. H: cambios y revisión por release. Gestión de requisitos continua: ID, justificación, trazabilidad y evidencia.
### Arquitectura de negocio (B)
Contactos y catálogo proveen datos maestros. Ventas es dueño de cotización y pedido. El supervisor autoriza descuentos y aprobación según reglas. Inventario y contabilidad serán dominios separados; el pedido confirmado no contabiliza ni reserva stock en el MVP. Flujo: vendedor crea borrador → añade líneas → solicita aprobación → supervisor aprueba → comando transaccional crea pedido → consulta y auditoría. Rechazo devuelve a borrador con motivo; cancelación preserva histórico.
### Arquitectura de datos (C)
Tenant es límite de seguridad del cliente; company es entidad jurídica dentro del tenant. Usuario OIDC se asigna a memberships; rol no equivale a alcance de compañía. Tablas relacionales para entidades críticas; campos de extensión JSONB solo para atributos no críticos en primera entrega. PostgreSQL NUMERIC para dinero, Rust decimal exacto, moneda ISO y política de redondeo explícita. Timestamp UTC, fechas comerciales locales. UUID de registros, identificadores estables de metadatos. Modelo y vista no autorizan acceso.
### Arquitectura de aplicaciones y tecnología
Ver [diagramas](architecture/README.md). Monolito modular Rust, Axum/Tokio + SQLx + Serde; React/TS; PostgreSQL; OIDC IdP externo; API y worker separado opcional para outbox. RabbitMQ, Temporal, Wasmtime y MCP diferidos y evaluables mediante contratos; no dependencia obligatoria del kernel. No prometer SDK Temporal Rust productivo sin validación; evaluar worker en lenguaje soportado o adaptador confiable.
### Alternativas
Port directo: descartado por costo, modelo runtime y licencias. Axelor/Odoo + Rust: útil para coexistencia y entregas inmediatas, pero no logra independencia de kernel. Framework original: seleccionado como propuesta, costo inicial alto. Microservicios desde inicio: descartados para MVP por consistencia/operabilidad. Rust full-stack: comparar posteriormente; React posee ecosistema de componentes y equipo más fácil de ampliar, con costo de contratos entre lenguajes.

## 5. C4 y límites
C1 contexto: operadores, desarrollador, IdP, sistemas externos; C2: web, API, BD, IdP, worker y almacenamiento futuro; C3: dispatcher, policy, registry, module planner, persistence, action service, auditoría/outbox; C4 código: contratos de puertos (no UML de clases existente). Deployment: TLS proxy, aplicación y BD red privada; instancia inicial por cliente preferible para pilotos gestionados; aislamiento tenant lógico requerido y probado incluso si la instalación es dedicada. Dos capas de defensa: predicados en app y PostgreSQL RLS.
### Dependencias
Dominios dependen del kernel/contratos, nunca React, ORM externo o SQLx directo. API llama dominio, no lógica en handlers. El kernel depende de puertos y adapters; ninguna dependencia circular. React no ejecuta código de módulos; solamente un registro de widgets permitidos. Interfaces públicas versionadas y pruebas de contrato.
### Estructura de ingeniería futura
Cargo workspace: crates/{contracts,kernel,metadata,policy,persistence,module_runtime,api,worker,testkit,cli}; modules/{base,contacts,catalog,sales,sales_approval_extension}; apps/{web,server}; migrations por paquete; docs/adr; openspec; CI. No generar Cargo vacío para fingir compilación.

## 6. ORM y metamodelado
Separar **descriptores** (modelo/campo/relación/política/vista/acción), **tipo de dominio** Rust (invariantes), **persistencia** (SQL explícito) y **proyecciones** (API/UI). Evitar un CRUD universal que permita registrar un pedido sin aplicar transición.
### Tipos y relaciones
Tipos v1: string acotado, bool, i64, decimal exacto, date, timestamp, enum, UUID, relación many-to-one. One-to-many inversa, many-to-many mediante tabla puente explícita en fase siguiente. Campos declarados: id, tipo, requerido, default literal, longitud/rango, clasificación y owner. FKs compuestas por tenant y compañía cuando el objeto no es compartido. Entidades compartidas dentro del tenant requieren política explícita. Unicidad acotada (tenant, compañía, número). Índices declarados y aprobados; prohibir identificadores SQL suministrados por usuarios.
### Dos clases de campos
1. Estáticos compilados: tablas tipadas, migrations SQL revisadas; campos contables/inventarios futuros nunca JSONB arbitrario.
2. Extension fields: descriptor registrado + JSONB validado en servidor para campos no críticos; límites de tamaño; si requerido sobre registros existentes, backfill previo o rechazo. Indexación avanzada solo con migración revisada. Campos calculados POC solo funciones Rust registradas y dependencias declaradas, DAG sin ciclos; no cálculo arbitrario en eval; computar total en misma transacción. Campos calculados que cambian permisos nunca salen por UI sin revalidación.
### Consulta y seguridad
AST allowlist de filtros: eq, in acotado, and/or acotados, comparación con tipo; operadores por tipo y campos visibles. Identificadores resueltos en metadata; valores bind. Aplicar predicados de política a read/list/count/aggregate/export, incluso relaciones; escritura valida antes y después. Paginación cursor estable (id como desempate), límite máximo 100; no SQL raw desde terceros. API genérica solo recursos explícitamente habilitados; comandos de estado específicos.
### Contexto y UoW
RequestContext contiene actor/sub, tenant, company permitidas, correlation_id, locale, policy revision, registry generation; derivado de sesión verificada y membresías, nunca a partir de parámetros no autorizados. TransactionContext no clonable fuera de la transacción; acceso DB scoped, configura tenant/actor con SET LOCAL o set_config(...,true) parametrizado. Pool sin contexto residual; roles aplicación no owner, sin BYPASSRLS; FORCE RLS where applicable; rol migrador separado. Default deny si contexto falta. Operaciones atómicas: validación, mutación, auditoría, outbox. Optimistic lock con revision; conflictos 409; reintento idempotente. No transacción de DB abierta durante llamadas de red.
### Evolución
Catálogo versionado y snapshot inmutable. Cada petición pinnea generación; al activar nuevas versiones, drenar writers incompatibles. Extensiones compiladas registradas en arranque; las definiciones dinámicas se activan dentro del conjunto de ejecutables instalados, no carga de .so arbitrarios. Generación reproducible, diff de esquemas y preflight; rollback de metadata solo cuando esquema compatible. Migraciones expand/backfill/contract; en fallo antes de commit se revierte; migraciones no transaccionales requieren procedimiento y recuperación ensayada.
### Algoritmo conceptual de registry
1. Validar manifests, firmas/hash y compatibilidad; resolver un DAG con orden topológico y desempate estable por ID.
2. Registrar bases y referencias; validar IDs únicos, ownership, tipos y relaciones.
3. Aplicar extensiones por dependencias declaradas, no por orden incidental. Colisión sobre mismo slot/atributo: error salvo composición explícitamente declarada y aprobada; no last-writer-wins.
4. Validar vistas, reglas y referencias de acciones; rechazar ciclos de cálculos; compilar AST de consultas y políticas.
5. Producir plan de migración y hash canónico; admin revisa y prueba en entorno de ensayo.
6. Migrar, validar y publicar puntero de generación de forma controlada; fallos no activan registro parcial. Caché pinneada por tenant/generación/roles/policy rev; invalidación segura.
### Contrato mínimo de paquete
Manifiesto TOML: id, version, kernel range, dependencies, entrypoint compilado, metadata, migrations, capabilities, checksums. Estado: discovered → validated → planned → staged → active; error → failed; deactivation bloqueada con dependientes/datos; desinstalación no borra datos por defecto. No install scripts arbitrarios. Roles de administración de módulos segregados; staging y producción separados. Firmas y confianza a evaluar en fase 1.
### Extensión de comportamiento
Hooks con contrato (before_validate, validate, after_commit event) y orden explícito. Cada hook tiene permisos, efectos permitidos y presupuesto; ningún hook sustituye la autorización central. Hook de validación retorna error estructurado, no escribe otros dominios. Acciones tipadas con input/output schema, roles y política por registro; idempotencia por tenant, actor, acción e idempotency key + hash body. WASM en fase posterior con fuel, memoria, timeouts, host calls mínimos, sin FS/red por defecto; no sandbox probado.
### Vistas
AST con id estable de cada nodo, label de i18n, field ref, tipo de widget permitido, reglas de visibilidad acotadas. Parches add_after/add_before/replace_property/add_section; target ausente o colisión bloquea activación. Ocultar no equivale a denegar. La API filtra campos sin permiso; cliente nunca recibe datos reservados. Render React propio; formularios/listas primero, kanban/calendario posteriores. Accesibilidad por teclado, validación de servidor, mensajes localizables.

## 7. API, eventos y consistencia
API REST /api/v1 con OpenAPI; endpoints de metadata effective, listas/lecturas y comandos explícitos. Problem Details para errores; 401 no autenticado, 403 privilegio insuficiente, 404 preferible para recurso oculto, 409 revision/idempotencia, 422 validación. Authorization server OIDC; access token validado issuer/audience/exp; browser BFF o sesión segura a decidir en ADR. Request IDs y logs sin datos sensibles. Contrato inicial en contracts/api.md.
Outbox y auditoría se escriben en la misma transacción. Worker reclama eventos en lotes, publica al menos una vez, consumidor deduplica event_id; retries acotados, DLQ/estado failed, reconciliación y alerta. Nunca prometer exactly once de transporte. Para POC worker simulado o tabla durable con consumidor prueba; RabbitMQ posterior.
### AI-ready
Catálogo de comandos incluye clasificación de riesgo y schema. MCP/LLM no tiene SQL ni credenciales administrativas; agente opera con identidad delegada, scope mínimo, aprobación humana ligada a payload hash y expiración para operaciones riesgosas. Eval de prompt injection y filtración antes de activar. No entra en MVP productivo.

## 8. Seguridad y continuidad
Ver [amenazas](governance/riesgos.md) y [seguridad](architecture/security.md). Must: OIDC validación, autorización deny-by-default, pertenencia tenant/company, RLS, controles por registro/campo y acción, inyección/validación, auditoría, concurrencia, secretos externos, backup-restauración, dependencia/licencia. SBOM, cargo audit/deny (validar versiones y política), npm lockfile y escaneo; imágenes no root y digest. HTTPS, cifrado y rotación, logs y retención minimizada. Pruebas de acceso directo API y BD en entorno propio, no sobre upstream. Rust reduce memory unsafety en código safe; dependencias, unsafe y configuración siguen siendo riesgo.
Objetivos candidatos: RPO ≤ 1 h, RTO ≤ 4 h para piloto; no SLA hasta prueba y aceptación. Backup cifrado y restauración aislada con verificación de registros, migraciones y auditoría. Observabilidad p95, errores, lock contention, colas, denegaciones y lag; no incluir PII ni tokens. Plan de incidente: contener, preservar evidencia, rotar credenciales, restaurar, reconciliar, comunicar según obligaciones y responsables.

## 9. Licenciamiento y procedencia
Odoo raíz LGPLv3, Axelor raíz AGPLv3 (archivos concretos pueden declarar variantes); los textos inspeccionados son fuentes de licencia, no dictamen. Portar o adaptar código protegido puede crear obra derivada; reescritura en otro lenguaje no elimina obligaciones. AGPL §13 exige ofrecer fuente correspondiente de versión modificada a usuarios remotos en condiciones aplicables. LGPL distingue biblioteca y obras combinadas, con condiciones de modificaciones y redistribución. API/Microservicio no garantiza por sí solo independencia legal.
Estrategia propuesta: especificaciones de comportamiento original, sin copiar archivos, XSD, preferencias visuales, código, tests o textos de upstream; revisar contribuciones y dependencias, mantener log de origen, DCO o acuerdos según política. No presentar proceso como clean room formal (el arquitecto ha leído código). Si es necesario, establecer separación de equipos y revisión legal. Alternativas: Apache-2.0 o MIT para núcleo abierto; AGPL propio para reciprocidad; licencia propietaria con SDK abierto. Recomiendo evaluar Apache-2.0 para SDK/contratos y decidir núcleo según negocio y revisión de abogado; no incluir LICENSE definitivo. Comercialización SaaS no exime obligaciones. No copiar marcas ni assets. Revisar dependencia directa/transitiva y avisos antes de distribución.
Ecuador: localización contable/SRI, privacidad y obligaciones de tratamiento se investigarán con fuentes oficiales vigentes y expertos. No se declara conformidad normativa ni disponibilidad de módulos.

## 10. KAIROS + ADKAR
Adaptación de KAIROS Entrega 09 revisión 0.10: mantener G0–G4 y relacionar QG-00–QG-09; detalle en governance/gates.md. El skill odoo-scope-governance orienta el control, adaptado a un producto no Odoo. La petición permite discovery y especificaciones borrador, no código productivo. Matriz MoSCoW y riesgos con dueños por rol, aprobación pendiente; capacidad neta en horas a confirmar.
ADKAR: Awareness, comunicar por qué plataforma propia y coexistencia; Desire, compromiso del sponsor y desarrolladores piloto; Knowledge, taller de metadatos, Rust y seguridad; Ability, operador completa cotización y desarrollador extiende módulo con pruebas; Reinforcement, métricas, retrospectiva, soporte, revisión de ADR y guías. Evidencia por rol, no mera asistencia.
## 11. Requisitos y roadmap
Ver governance/requisitos.csv y openspec/changes/foundation-vertical-slice. MVP Must incluye plataforma base y vertical mínima; Should incluye filtros guardados y diseño adicional; Could portal demo; Won't contabilidad, Studio completo, marketplace, WASM/IA en producción. No se estima paridad Odoo/Axelor.
- F0 investigación, naming, ADR, arquitectura, amenazas y propuesta G0/G1.
- F1 spike 4–6 semanas orientativas: registry, RLS, extensión, migración y CLI mínima, UI declarativa, 1 vertical end-to-end con datos sintéticos.
- F2 kernel y módulos productizables: hardening, contratos, soporte de actualizaciones, observabilidad y backup.
- F3 ERP Foundation: contactos, catálogo, CRM, ventas, compras; pedidos y aprobaciones.
- F4 inventario y contabilidad: ledger inmutable, valuación, moneda, conciliación, localizaciones verificadas.
- F5 Studio, integraciones y IA: sandbox y ejecución gobernada; Cloud y catálogo tras demostrar operación.
Estimación F1 en governance/capacidad.md; fases posteriores sin presupuesto hasta medir spike. Escalamiento orientado por resultados, no por calendario impuesto.
## 12. Criterios de salida y próximos pasos
G0: investigación, riesgos, sponsor/roles, alcance propuesto. G1: aprobar nombre provisional, objetivo, licencia objetivo, modelo de negocio, capacidad y exclusiones. G2: aprobar diseño y specs, resolver decisiones bloqueantes, demostrar prerrequisitos y plan de tests. G3: ejecución real E2E, pruebas adversariales, restauración, UAT y ADKAR; G4: readiness y autorización real. Ninguna de estas aprobaciones se presume.
Primer experimento: crear 2 tenants x 2 companies; instalar sales y extension; crear cotización de 2×10.25 USD con total 20.50; solicitar aprobación; denegar a vendedor, aprobar como supervisor; reintentar con misma clave sin otro pedido; validar auditoría y outbox; denegar a otra compañía y tenant, incluso al manipular metadata, URL o payload; instalar extensión con target inválido y comprobar que snapshot activo no cambia.
**Límite de entrega:** documento y contratos preliminares, investigación estática, comprobaciones estructurales del paquete. No hay software compilado, benchmarks ni prueba de controles. Las decisiones pendientes requieren personas autorizadas.
