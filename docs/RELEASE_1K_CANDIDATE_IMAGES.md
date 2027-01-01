# Revisión de imágenes candidatas para el gate 1K

El overlay `compose.release-candidates.yaml` se aplica después de `compose.yaml` y `compose.observability.yaml` en una copia nueva. Requiere Docker Compose 2.24.4 o posterior para reemplazar listas de puertos y volúmenes. Las imágenes deben resolverse a referencias revisadas `repositorio:tag@sha256:digest` antes de iniciar el laboratorio. El overlay exige las siete referencias, incluido OpenTelemetry.

## Acceso de lectura requerido

| Registro | Alcance requerido | Verificación |
|---|---|---|
| `dhi.io` | Pull y lectura de manifiestos, blobs y referencias OCI de `postgres`, `rabbitmq`, `prometheus`, `alertmanager` y `grafana`. Confirmar PostgreSQL 17, RabbitMQ 4.1 o el cambio de versión propuesto, Prometheus 3, Alertmanager 0.x y Grafana 12. | Resolver el índice y el manifiesto `linux/arm64`. Verificar la firma o la procedencia firmada que vincule el digest exacto con el publicador. |
| `registry.scout.docker.com` | Lectura de las atestaciones de DHI cuando Docker Scout o Cosign las resuelvan en este registro. | Usar la clave pública publicada por Docker y comprobar el sujeto de la atestación. Si falta una entrada de transparencia, registrar el resultado y aplicar la política acordada antes de aprobar. |
| `cgr.dev` | Pull y lectura de firmas y atestaciones de `<organización>/jaeger` v2. Se necesita el nombre del repositorio habilitado y la identidad del firmante de catálogo de esa organización. | Verificar por digest con Cosign, el emisor OIDC y la identidad exacta que documente Chainguard para ese repositorio. |

Usar un perfil temporal de Docker y una identidad con permisos de lectura. Si se usa un `DOCKER_CONFIG` separado en macOS, ese perfil también debe tener un contexto `orbstack` que apunte al socket Unix local. Entregar el acceso por el gestor de credenciales del equipo. No incorporar credenciales al lock, a Compose ni a la evidencia.

[Acceso al registro DHI](https://docs.docker.com/dhi/how-to/use/) · [Verificación de Docker](https://docs.docker.com/dhi/how-to/verify/) · [Verificación de Chainguard](https://www.chainguard.dev/docs/chainguard/containers/security-and-compliance/verifying-chainguard-images-and-metadata-signatures-with-cosign)

### Autenticación local y firmante de Jaeger

Seleccionar el perfil aislado con `DOCKER_CONFIG`. Iniciar sesión en `dhi.io` y `registry.scout.docker.com` con `docker login <registro> --username <usuario-o-namespace>`. Introducir un PAT de lectura o un token de organización con permiso de pull en el prompt, según el tipo de cuenta. Para `cgr.dev` usar `docker login cgr.dev --username <ID-de-identidad>` y un token temporal `registry.pull` con acceso al repositorio autorizado de Jaeger.

Para una imagen de catálogo en el registro privado de Chainguard, el administrador confirma el UIDP de `image-syncer` en **Settings → Users** o consulta `service_bindings.CATALOG_SYNCER` con `chainctl iam account-associations describe <organización>`. Registrar el emisor `https://issuer.enforce.dev` y la identidad exacta `https://issuer.enforce.dev/<UIDP>` en el archivo de firmantes. El UIDP del firmante se obtiene de la organización propietaria de la imagen. El ID del token pull corresponde a la cuenta que descarga la imagen.

[Autenticación en Chainguard](https://www.chainguard.dev/docs/chainguard/containers/registry/authenticating) · [Identidades de firma de Chainguard](https://www.chainguard.dev/docs/chainguard/containers/security-and-compliance/verifying-chainguard-images-and-metadata-signatures-with-cosign)

## Contratos que se deben probar con los digests elegidos

| Servicio | Adaptación de Compose | Comprobación en el proyecto nuevo |
|---|---|---|
| PostgreSQL | Volumen nuevo montado en el padre de `PGDATA`, autenticación SCRAM y readiness TCP. Los scripts de roles se montan fuera de los hooks del entrypoint. | Tras readiness, ejecutar los cuatro scripts de `/arum/bootstrap` en orden como parte del bootstrap del lab, usando el entorno privado del contenedor. Confirmar sus permisos y ejecutar migración, seeds, RLS y respaldo/restauración. |
| RabbitMQ | Configuración explícita con usuario y vhost de laboratorio. El broker lee la contraseña desde el entorno. Volumen nuevo y healthcheck mediante CLI. | Confirmar `rabbitmq-diagnostics`, `rabbitmqctl`, permisos del volumen con el UID de la imagen, política de quorum, autenticación del worker y recuperación de broker. |
| Jaeger | Configuración v2 independiente con OTLP gRPC interno, almacenamiento en memoria acotado y la interfaz de consulta en loopback del host. | Confirmar que el binario acepta el YAML y que el colector entrega a `jaeger:4317`. Probar la consulta de trazas del smoke test con la API que ofrezca la versión seleccionada. |
| Prometheus | Volumen nuevo en `/var/prometheus` con ruta TSDB explícita y las reglas montadas en solo lectura. | Ejecutar `promtool` directamente, comprobar escritura de TSDB, scraping de OTLP y evaluación de reglas. |
| Alertmanager | Volumen nuevo en `/alertmanager` y el receptor local existente. | Comprobar readiness HTTP, escritura de estado y recepción de alertas locales. |
| Grafana | Volumen nuevo en `/var/lib/grafana` y provisioning de solo lectura. | Comprobar readiness HTTP, escritura con el UID de la variante, login de laboratorio y carga de data sources y dashboards. |

[PostgreSQL](https://hub.docker.com/hardened-images/catalog/dhi/postgres/guides) · [RabbitMQ](https://hub.docker.com/hardened-images/catalog/dhi/rabbitmq/guides) · [Configuración de Jaeger 2](https://www.jaegertracing.io/docs/2.23/deployment/configuration/) · [Prometheus](https://hub.docker.com/hardened-images/catalog/dhi/prometheus/guides) · [Alertmanager](https://hub.docker.com/hardened-images/catalog/dhi/alertmanager/guides) · [Grafana](https://hub.docker.com/hardened-images/catalog/dhi/grafana/guides)

## Preparación del lock y ejecución del gate

Validar la composición con `docker --context orbstack compose`, un nombre de proyecto explícito y nuevo, un archivo de entorno privado y estos archivos en orden:

1. `compose.yaml`
2. `compose.observability.yaml`
3. `compose.release-candidates.yaml`

Usar `config --quiet` para validar sin imprimir los valores del entorno. Los puertos de host propuestos son PostgreSQL 55445, RabbitMQ 5685, OTLP 24318, Jaeger 36686, Prometheus 29090, Alertmanager 29093 y Grafana 23000, todos en loopback. El arranque requiere repetir la comprobación de puertos y de recursos del proyecto.

El perfil `release` aplica el overlay a las etapas de bootstrap, integración, recuperación del broker, observabilidad y restauración. En macOS usa el contexto local `orbstack` y el proyecto `ishizue-release-lab`. El bootstrap reutiliza los scripts de roles montados en `/arum/bootstrap` después del readiness PostgreSQL y antes de `migrate`. El perfil `lab` sigue usando la composición base.

1. En un perfil Docker temporal con los accesos de lectura, preparar un JSON de tags con las siete claves de `release-policy/image-tags.json` y las referencias evaluadas. Preparar el fichero de firmantes con el esquema de `release-policy/image-signers.example.json` y la identidad exacta de Jaeger indicada por la organización. Se requiere Docker Buildx, Docker Scout y Cosign.
2. Ejecutar `python3 ops/release_images.py --tags /ruta/tags.json --signers /ruta/firmantes.json`. El preflight resuelve el manifiesto ARM64 de cada tag. Para DHI usa Docker Scout con la clave pública de Docker y exige que la procedencia SLSA firmada identifique el digest seleccionado. Para Jaeger y OpenTelemetry exige que Cosign verifique la firma del manifiesto con el emisor y la identidad esperados. Un fallo de autenticación, ausencia de firma o falta de entrada de transparencia bloquea el borrador.
3. Revisar `images.lock.draft.json` y `image-signatures.json` en el directorio privado indicado por el comando. Antes de promover el borrador a `release-policy/images.lock.json`, revisar los cambios de `release-policy/image-tags.json` y el firmante de `release-policy/image-signers.json`. El verificador solo escribe el borrador privado.
4. Desde una copia fresca, ejecutar `python3 ops/readiness.py --profile release --confirm-disposable-lab`. El runner comprueba que el proyecto y los puertos estén libres y vuelve a verificar en línea los siete digests del lock antes de crear las credenciales o iniciar servicios. Las comprobaciones en Compose de la tabla son parte de la revisión de esta ejecución.

## Revisión del pin de OpenTelemetry · 1 de enero de 2027

El manifiesto `linux/arm64` de OpenTelemetry Collector Contrib 0.167.0 pasó la verificación de firma y el umbral de vulnerabilidades. La referencia evaluada fue:

```text
otel/opentelemetry-collector-contrib:0.167.0@sha256:75321e1db056a04dcd01d966d1c9bfb617bf54fe61e22c006eca3bebc022b00e
```

- Cosign verificó el digest exacto. La identidad corresponde al workflow `base-release.yaml` en `refs/tags/v0.167.0` del repositorio oficial de distribuciones y el emisor es `https://token.actions.githubusercontent.com`. [Release 0.167.0](https://github.com/open-telemetry/opentelemetry-collector-releases/releases/tag/v0.167.0)
- Trivy escaneó el binario de la imagen ARM64 exacta y devolvió **0 HIGH y 0 CRITICAL**, con código de salida 0 y sin excepciones de hallazgos. Se repitió el escaneo con una descarga nueva de la base del registro. Syft inventarió 1107 componentes.
- El binario rechazó la configuración actual de Prometheus porque `resource_to_telemetry_conversion` está deshabilitado por defecto. Con una copia privada que usa `resource_constant_labels` e incluye solo `service.name`, pasó la validación. El smoke confirmó el contador OTLP con `service_name="arum-api"` en Prometheus y la entrega de trazas a un Jaeger de laboratorio. [Configuración oficial de Prometheus para 0.167.0](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/v0.167.0/exporter/prometheusexporter/README.md)

La revisión inicial dejó el pin vigente en 0.135.0 hasta obtener autorización para aplicar el cambio coordinado. DHI y el Jaeger candidato siguieron pendientes de acceso.

Evidencia privada en `.readiness/otel-0167.593CKoFs/`.

### Pin aplicado y validación en laboratorio nuevo

La política fija OpenTelemetry Collector Contrib 0.167.0 por tag y manifiesto ARM64. El verificador exige que el tag resuelva al digest aprobado y verifica la firma del workflow de esa versión sobre el mismo manifiesto. El entorno generado para un laboratorio nuevo suministra la referencia por `ARUM_IMAGE_OTEL`, y el perfil release sigue requiriendo el lock revisado de las siete imágenes.

En un laboratorio nuevo, la configuración renderizada seleccionó el digest aprobado. Pasaron la verificación de firma, la validación del archivo de configuración aplicado, el escaneo Trivy con cero HIGH y cero CRITICAL, y las pruebas OTLP hacia Prometheus y un Jaeger de diagnóstico. Prometheus recibió el contador con la etiqueta `service_name="arum-api"`. Se retiraron los contenedores y la red del laboratorio. [Release 0.167.0](https://github.com/open-telemetry/opentelemetry-collector-releases/releases/tag/v0.167.0)

Evidencia privada en `.readiness/otel-pin-lab.ndOWmp6D/`. Las 14 pruebas operativas y la validación OpenSpec estricta pasaron. DHI y el Jaeger candidato conservan su estado pendiente. El gate 1K sigue abierto y los Compose existentes conservaron sus hashes.
