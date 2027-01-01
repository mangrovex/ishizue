# Expediente de cierre 1B y 1C

La revisión técnica del 1 de enero de 2027 cubre la persistencia PostgreSQL experimental de 1B y el registro de metadatos experimental de 1C, en ese orden de cierre. El gate 1K de liberación continúa abierto.

## 1B · Revisión de seguridad de persistencia

| Control revisado | Resultado del laboratorio y alcance |
| --- | --- |
| Roles y privilegios | `arum_app` y `arum_meta` carecían de membresías heredadas. Las tablas de negocio revisadas tienen `FORCE ROW LEVEL SECURITY` y pertenecen a `arum_migrator`. El esquema de aplicación carecía de grants de tabla a `PUBLIC`. Se compararon políticas y grants tras repetir las migraciones. |
| Identidad y aislamiento | La UoW deriva la membresía activa dentro de la transacción y aplica permisos antes de las operaciones. Las pruebas con el login de aplicación verificaron denegaciones, ausencia de datos sin scope y limpieza del contexto al reutilizar una conexión. |
| Integridad | Pasaron la aprobación concurrente, el replay idempotente y la reversión tras un fallo después de insertar el pedido. |
| Recuperación | Se restauró el respaldo en una base nueva. Al conectar los logins reales de aplicación y metadatos, las lecturas sin scope devolvieron cero filas y las vistas con scope autorizado coincidieron con el origen. Para el experimento se aplicó `CONNECT` a esos dos roles en la base restaurada. |

### Riesgos residuales aceptados para el alcance experimental

- Los GUC fijan el ámbito de una transacción. La credencial de backend puede fijarlos y el DBA controla el esquema, los permisos y los respaldos. Los clientes deben operar a través de la API. [PostgreSQL 18 · políticas de filas](https://www.postgresql.org/docs/18/ddl-rowsecurity.html)
- La concurrencia verificada usa los comandos transaccionales y roles de la aplicación. El cierre de 1B deja la revocación coordinada con cambios administrativos externos y las condiciones de operación productiva sujetas a los gates posteriores.
- La restauración se verificó en un clúster desechable. Los objetivos de recuperación, la continuidad operativa y el entorno productivo siguen en el alcance de liberación.

[Evidencia de persistencia](VALIDACION_1B.md)

## 1C · Revisión de metadatos y dependencias

Las pruebas con `arum_meta` confirmaron publicación por tenant, separación de roles, conflicto CAS, reversión del puntero y persistencia del historial. Tras la restauración, la lectura con el rol de metadatos devolvió la misma generación y revisión que el origen. El cargador lee los nombres fijos del directorio local que selecciona el operador. El directorio debe ser confiable. El digest verifica la coherencia del snapshot leído. El rollback cambia el puntero y conserva el historial. La reversión de datos o DDL sigue un procedimiento independiente.

Para el lock actual, se revisaron las dependencias directas y transitivas resolubles de las rutas de compilación de `arum-persistence` (137 paquetes externos por plataforma), `arum-metadata` y `arum-meta-cli` (144 cada uno por plataforma). Plataformas examinadas: macOS ARM64 y Linux ARM64. El conjunto conserva dependencias de compilación y excluye las de pruebas. Los manifiestos declararon una licencia en los tres conjuntos. El inventario registra alternativa de licencia, archivo declarado y rutas de avisos encontradas en cada paquete. El inventario del producto que se distribuya deberá cotejarse con el artefacto final.

| Grupo | Punto de revisión para distribución |
| --- | --- |
| MIT, Apache-2.0 y expresiones combinadas | Registrar la opción aplicada a cada expresión disyuntiva. Para expresiones conjuntas, conservar los avisos aplicables de todos sus términos. Conservar textos y avisos de los componentes incluidos. [MIT](https://spdx.org/licenses/MIT.html) · [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) |
| Unicode 3.0 | Rastrear los avisos de los componentes Unicode/ICU y tratar aparte los componentes que combinan una licencia de código con Unicode 3.0. [Unicode 3.0](https://spdx.org/licenses/Unicode-3.0.html) |
| CDLA-Permissive-2.0 | Revisar los datos de raíces de confianza `webpki-roots` 0.26.11 y 1.0.12 que se incluyan en el artefacto. La licencia pide acompañar los datos compartidos con su texto. [CDLA-Permissive-2.0](https://spdx.org/licenses/CDLA-Permissive-2.0.html) |
| `crc-catalog` 2.5.0 | El paquete de Cargo declara `MIT OR Apache-2.0` y su README enlaza los textos. Ambos se localizaron en el commit identificado por el paquete. Registrar esta procedencia al preparar los avisos. [MIT del commit](https://github.com/akhilles/crc-catalog/blob/ed4ad631f22b05055c21a3a4127eb7cf6d75bb62/LICENSES/MIT.txt) · [Apache-2.0 del commit](https://github.com/akhilles/crc-catalog/blob/ed4ad631f22b05055c21a3a4127eb7cf6d75bb62/LICENSES/Apache-2.0.txt) |

Se conservaron los inventarios por paquete y plataforma en el directorio privado `.readiness/review-1b-1c.8O5Dy2Tx/`. El SBOM y el informe RustSec del lock actual complementan el inventario. La decisión de licencia se registra en el acta. Los avisos de terceros se cotejarán con el artefacto final antes de su distribución. [Evidencia de metadatos](VALIDACION_1C.md)

## Acta de cierre experimental · 1 de enero de 2027

La persona solicitante aprobó el cierre técnico de 1B y 1C y aceptó los riesgos residuales documentados en la conversación de Codex. La aprobación se registra para el alcance experimental de ambos cambios.

| Cambio | Decisión | Alcance |
| --- | --- | --- |
| `postgres-persistence` (1B) | Cierre técnico aprobado | Persistencia PostgreSQL de laboratorio, separación de roles y aislamiento, transacciones, idempotencia y restauración experimental. |
| `metadata-runtime` (1C) | Cierre técnico aprobado después de 1B | Compilación local de descriptores, publicación y reversión del registro, separación por tenant y uso de directorios controlados por el operador. |

**Licencia del código propio de ishizue.** MIT, identificador SPDX `MIT`. Se registra en [LICENSE](../LICENSE) y en los manifiestos Cargo. La revisión de avisos del artefacto que se llegue a distribuir sigue en el gate de liberación.

**Límite de la decisión.** Esta acta acepta los riesgos para laboratorio y autoriza el archivo de 1B y 1C. El gate 1K, las autorizaciones productivas y los controles de distribución de terceros siguen abiertos. [Gobierno KAIROS](../phase0/governance/gates.md)

### Archivo de los cambios

1. [1B archivado](../openspec/changes/archive/2027-01-01-postgres-persistence/tasks.md). Especificaciones principales de [persistencia](../openspec/specs/persistence/spec.md) y [aislamiento](../openspec/specs/isolation/spec.md).
2. [1C archivado](../openspec/changes/archive/2027-01-01-metadata-runtime/tasks.md). Especificaciones principales del [registro de metadatos](../openspec/specs/metadata-registry/spec.md), [gestor de módulos](../openspec/specs/module-manager/spec.md) y [registro persistente](../openspec/specs/persistent-registry/spec.md).
