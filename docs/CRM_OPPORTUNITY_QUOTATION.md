# CRM · Oportunidad a cotización

En **CRM**, el vendedor registra una oportunidad con el ID de un cliente y de un producto activos de la empresa seleccionada. El piloto admite una línea, cantidad entera y precio unitario USD con dos decimales. Para convertir, abre la oportunidad e indica un ID de cotización disponible en la empresa. **Abrir cotización** lleva al detalle de Ventas, desde donde el vendedor puede enviarla a revisión y un supervisor autorizado puede aprobarla.

Las tres operaciones OIDC están bajo `/api/v1/tenants/{tenant_id}/companies/{company_id}/crm/opportunities`.

| Operación | Permisos y resultado |
| --- | --- |
| `GET` de la colección | `app.read`, paginación `after` y `limit`. Vendedor propietario, supervisor y consulta en su empresa. |
| `POST` a la colección | Vendedor con `app.read` y `app.create`. Recibe `id`, `title`, `customer_id`, `product_id`, `quantity` y `unit_price_minor`. |
| `POST /{id}/quotation` | Vendedor propietario con `app.read`, `app.edit`, `quote.create` y `quote.read`. Recibe `quotation_id` y `expected_revision`. |

La revisión inicial es 0 y pasa a 1 cuando se vincula la cotización. Repetir la conversión con la revisión original y el mismo ID devuelve el enlace vigente. Una colisión o un cambio de ID o revisión devuelve conflicto. La migración 0010 añade RLS FORCE y claves foráneas por empresa y tenant. El ledger conserva el ID de la oportunidad y el de la cotización, junto con la revisión, sin almacenar el título ni los datos completos del cliente.

El gate 1K sigue abierto. El incremento requiere datos maestros previamente aprovisionados. El laboratorio usa exclusivamente datos sintéticos.

## Verificación local

En PostgreSQL 18.4 desechable se aplicaron las migraciones 0001–0010 con los roles del proyecto. Pasaron `crm_lab` con aislamiento por empresa, tenant y propietario, referencias inválidas, denegación posterior a la conversión, colisión de ID, concurrencia y auditoría única. La prueba recorrió también el envío a revisión y la aprobación idempotente hasta el pedido. Pasó `crm_gateway` con el router real y un fixture OIDC sintético.

También pasaron Cargo check, 39 pruebas Rust del workspace, Clippy con warnings como errores, la validación estática de la fuente, 13 pruebas Python y 27 pruebas Playwright. Se verificaron los checksums 0001–0009. Los logs quedan en la evidencia privada de esta sesión. El clúster temporal se detuvo al finalizar.


## Verificación con un IdP HTTPS local

En un laboratorio nuevo, Chromium autenticó un vendedor mediante Authorization Code y PKCE, creó una oportunidad con maestros activos de su empresa y abrió la cotización generada en Ventas. Al consultar una empresa no autorizada, el servidor devolvió HTTP 403 y la interfaz limpió el contexto visible. PostgreSQL conservó un único vínculo entre la oportunidad y la cotización. El gateway se compiló en una copia privada que confiaba en el certificado efímero del IdP y escuchaba en un puerto elegido por el laboratorio.

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre experimental de `crm-opportunity-quotation` y aceptó los riesgos documentados. La aprobación autoriza sincronizar su especificación y archivarla después de 2A. La aceptación con el IdP objetivo y las verificaciones de liberación permanecen en el [gate 1K](../openspec/changes/verification-release-readiness/tasks.md).

## Módulo comunitario de izu

El módulo MIT [crm.opportunity](../modules/community/crm.opportunity/module.toml) describe el modelo del piloto y vincula `quotation_id` con `sales.quotation`. Declara `sales.core` como dependencia abierta. El gateway ofrece el descriptor mediante el endpoint de metadatos cuando el módulo está en la generación activa del tenant. El descriptor habilita descubrimiento de metadatos. Las operaciones de creación y conversión siguen usando el servicio CRM tipado, con su autorización y transacciones existentes.

```sh
cargo run --locked -p arum-meta-cli -- plan modules/sales.core modules/community/crm.opportunity
```

El verificador del MVP empaqueta la composición en un directorio desechable. Añade LICENSE y NOTICE a una copia local de `sales.core` para el empaquetado, conservando el fixture original. La activación usada para la prueba es la del laboratorio sintético del CLI.
