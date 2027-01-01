# Arumbral Core · Business Foundation Engine
Versión 0.12.0; 1 enero 2027 (Ecuador). Base v0.11.0 SHA256 9ed827cafef1a08364fe783a3433141ccbc8c598cbd7880d5fee96d26834fb5b. Implementación candidata de ingeniería, no productiva. La Fase 1K sigue pendiente de verificación integral.

## Objetivos y límites
Construir datos maestros estables para ventas, compras, inventarios y contabilidad futuras. El tenant es frontera fuerte; una empresa es unidad legal y ámbito de acceso dentro del tenant; una sucursal pertenece a una empresa y no cambia la autorización o la contabilidad. La ficha company se relaciona 1:1 con la empresa ya aprovisionada (id igual a company_id). No crea empresas de seguridad, no concede membresías, no borra ni desactiva la entidad de seguridad. La marca active es estado de datos maestros, no control de acceso. Aprovisionamiento sigue en operación privilegiada. Sin consolidación, transferencias intercompañía, establecimientos fiscales ni permisos por sucursal todavía.

## Modelo de dominio
| Tipo | Significado y atributos |
|---|---|
| company | Ficha empresarial de una compañía existente; código, denominación, país |
| branch | Sucursal técnica/comercial de la compañía; código, nombre, país |
| party | Persona u organización representada mediante una ficha genérica; roles cliente y proveedor independientes, uno o ambos; país |
| category | Categoría plana de catálogo, sin jerarquía por ahora |
| unit | Unidad de medida por código, sin conversiones |
| product | SKU vinculado obligatoriamente a categoría y unidad del mismo ámbito |
| country_profile | Referencia global no confidencial, país, moneda de referencia, locale, versión |

Nombres, código, activo, revisión, ID seguro JavaScript; código único por tipo/empresa; IDs pueden repetirse en otra compañía o tipo. No hay identificación fiscal, direcciones, teléfonos, precios, existencias ni información bancaria. Se preservan referencias incluso si se archiva un maestro (sin borrado físico; un futuro dominio transaccional deberá exigir activo para nuevas operaciones). Un tercero no se duplica para convertirse en proveedor: se habilita el segundo rol. Catálogos son separados por compañía, no hay compartición implícita entre empresas. Los atributos estructurados se validan en Rust, CHECK y FK PostgreSQL; no se ejecuta SQL dinámico obtenido del cliente.

## ORM y API
arum-foundation es dominio tipado independiente de SQLx. arum-persistence::foundation aplica UnitOfWork: autenticación ya verificada → scope → membresía activa → deny overlay → rol → consulta parametrizada y filtrada → auditoría en mismo commit. Tabla discriminada tipada con FK compuesta por tenant/company/kind/id, sin JSON arbitrario. Consultas de lectura de países exigen también una membresía. Los cinco métodos HTTP bajo /api/v1/tenants/{tenant_id}/companies/{company_id}/foundation son countries GET, masters/{kind} GET/POST, masters/{kind}/{id} GET/PATCH. GET pagina por after y limit 1–100; incluye archivados para administración. POST usa ID elegido por cliente en piloto (duplicado 409, no idempotencia automática). PATCH reemplaza todos los campos con expected_revision y control de concurrencia; sin DELETE. OpenAPI describe respuesta JSON. No se autoriza mediante claims de rol.

## Seguridad y auditoría
| Rol | Lectura | Creación/edición |
|---|---|---|
| Viewer | app.read | No |
| Seller | app.read | No |
| Supervisor | app.read | app.read + app.create/app.edit según operación |
| Worker/gobernador/auditor | Sin acceso a tabla de negocio | No |
El gobernador mantiene sólo su capacidad existente de denegación. Se reutilizan permisos a propósito para no modificar enum de 1J; una política de master-data-steward granular se propone para futuro ADR. SQL RLS FORCE exige scope y rol, sin UPDATE de claves de identidad, sin DELETE. Auditoría append-only en ledger existente, evento foundation.change con id, kind, revisión, operación y activo, sin nombre/código/payload. Trigger SECURITY DEFINER estrecho, sin EXECUTE público, transaccional y con search_path fijo. DBA y credencial de app son límites de confianza; GUC no es autenticación. Errores FK genéricos, sin detalles. No hay certificación ni pruebas runtime ejecutadas aquí.

## Localización
Ecuador EC (USD/es-EC) y US (USD/en-US) son perfiles piloto referenciales v1. localizations/*.json documenta las definiciones; la migración instala las filas de referencia, no hay cargador de plugins externo ni ejecución de reglas de país. Un nuevo país exige OpenSpec, migración aditiva revisada, pruebas, revisión de datos oficiales y versión. El país de la ficha no cambia la moneda de transacciones anteriores. No calcula IVA, RUC, retenciones, facturación electrónica, SRI/IRS, traducciones ni formatos legales. Ecuador es primera futura localización funcional; requiere especificaciones y verificación normativa vigentes. No se incluyen datos reales ni listados exhaustivos.

## Gobierno y transición
TOGAF B: organización, terceros y catálogo; C: modelo y calidad de datos; D: Rust/SQLx/PG/OIDC; E/F: migración aditiva y fase extendida; G/H: gate y evolución. KAIROS puertas: alcance de maestros aprobado como propuesta, diseño ADR, implementación, verificación y liberación. La puerta 4 sigue pendiente incluido gate 1K; no se autoriza 5. ADKAR: awareness y desire por maestros coherentes, knowledge vía guía y HTTP, ability mediante laboratorio, reinforcement mediante revisión de auditoría y calidad. C4 muestra límites y dependencias; OpenSpec mantiene cambio abierto.
