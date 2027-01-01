# Evidencia 1K
Fuente original 1J copiada sin modificar repositorios externos. Se ejecutaron build TypeScript/Vite y 23 pruebas Playwright Chromium con dependencias cacheadas y fixtures/mocks; ver log. No equivalen a una instalación limpia ni un E2E backend integrado. SBOM npm CycloneDX 1.5 contiene 78 componentes del lock. Evidencia source se genera con runner y queda en docs/evidence/readiness-source-1k.json.
 
No están disponibles cargo/rustc, Docker/PostgreSQL, Syft, Trivy ni Gitleaks en la ejecución de entrega. No se ejecutaron pruebas Rust, RLS SQL, OIDC real, broker, caos, restore, scans o build de release. Cargo.lock e imágenes revisadas ausentes. RustRover no fue abierto; configuraciones verificadas sólo por XML. El release no está aprobado. Cmd de aceptación: docs/RELEASE_1K.md.

## Revisión local del gate 1K sobre la fase 2A

Ejecución del 1 de enero de 2027. Se usaron copias privadas del workspace, proyectos Compose nuevos con volúmenes independientes, credenciales sintéticas y puertos distintos en loopback. Los siete servicios se fijaron en las copias por digest de índice. El Compose existente quedó fuera de la ejecución.

- **Cargo.lock.** Formato v4, con 372 entradas (15 locales y 357 de crates.io) y sin dependencias Git. Los 357 archivos `.crate` de la caché coincidieron con los checksums del lock. Cargo resolvió los metadatos para `aarch64-apple-darwin` en modo `--locked --offline`. SHA-256 del lock revisado `d3bab1648e31d727a5317c1beb0ef6a9a68f0d20e4ac244e5e3e73af62beaf33`. La revisión de obligaciones de licencias y la aprobación del equipo siguen pendientes.
- **Digests.** El registro confirmó los siete índices usados en el diagnóstico y se identificó su manifiesto `linux/arm64`. Cosign verificó el manifiesto ARM64 de OpenTelemetry 0.135.0 con la identidad y el emisor de la política. El preflight de release rechazó los tags de diagnóstico. Todavía se requieren los cinco tags DHI, el repositorio Chainguard autorizado para Jaeger, su firmante y el lock aprobado. No se promovió ningún digest.
- **Cadena de suministro.** Pasaron SBOM Rust y npm, `cargo audit`, `npm audit`, Gitleaks sobre el snapshot y Trivy sobre las dependencias del snapshot. Trivy informó cero archivos reconocidos para la fase de misconfiguración de ese escaneo. Syft generó un SBOM para cada uno de los siete manifiestos diagnósticos. Los siete escaneos de imagen de Trivy devolvieron hallazgos HIGH o CRITICAL. Los informes de imágenes candidatas siguen pendientes. Este workspace carece de historial Git disponible para escaneo.
- **Perfil `lab`.** El segundo diagnóstico registró 15/15 etapas PASS con fuente de la copia estable. Pasaron las 23 pruebas Playwright con Chromium fijado, Rust check/test/Clippy, bootstrap, integración PostgreSQL con roles y API OIDC sintética, workflow, RabbitMQ, recuperación ante caída del broker, métricas OTLP, trazas y restauración. El primer diagnóstico conserva sus fallos de preparación de estática, Chromium y Clippy. El segundo generó el SBOM requerido por el validador, instaló el navegador correspondiente al lock y corrigió el puerto duplicado en el código de la copia de laboratorio.
- **CI.** Actionlint pasó sobre el workflow de la copia aislada. Esta comprobación fue estática.
- **RustRover.** El primer intento de `01-Cargo-Check` se bloqueó con `No Rust toolchain specified`. Se configuró el toolchain local de Homebrew en `/opt/homebrew/bin`. El IDE detectó Rust 1.92.0 e inició `cargo check --workspace --profile dev` desde la configuración importada. La consola mostró `Finished` y código de salida 0. El SHA-256 de `Cargo.lock` siguió coincidiendo con el valor revisado.

Los informes de esta revisión se conservan bajo `.readiness/`. El gate 1K sigue abierto, incluido el perfil `release`, el E2E con un IdP autorizado, la aceptación de carga y la aprobación KAIROS.

### Verificación de release por lectura de registros

Se volvió a resolver OpenTelemetry 0.135.0 y Cosign verificó el manifiesto ARM64 `sha256:330e0c7e4f4f60dc94f9657e5fb96ce9cfcf333b9aaa41a5c06b4ce4532de92d` con el firmante y emisor de la política. Las consultas de manifiesto para los cinco repositorios DHI quedaron bloqueadas por falta de acceso. Jaeger requiere el repositorio, el tag exacto y el firmante autorizados de Chainguard. Las referencias exploradas se conservan en el informe privado; las versiones candidatas siguen pendientes de selección y revisión. Continúa pendiente el lock completo. Esta comprobación consultó registros sin ejecutar Compose.

## Revisión del gate 1K tras el cierre experimental de 1J

Fecha: 1 de enero de 2027. La revisión se ejecutó en copias privadas. Se usaron proyectos Docker nuevos, volúmenes desechables, puertos de host en loopback y referencias diagnósticas fijadas por digest. Los tres Compose del workspace conservaron sus SHA-256.

| Área | Resultado observado |
| --- | --- |
| Cargo.lock y toolchain | Formato v4, 15 paquetes locales y 357 de crates.io. Coincidieron los 357 checksums de los archivos de caché. Cargo 1.92.0 resolvió el lock con `--locked --offline` para Darwin ARM64 y Linux ARM64 y x86-64. El SHA-256 del lock es `d3bab1648e31d727a5317c1beb0ef6a9a68f0d20e4ac244e5e3e73af62beaf33`. Se inventariaron las declaraciones de licencia. La revisión de obligaciones de distribución, el registro en el repositorio del producto y la aprobación formal del lock y del toolchain siguen pendientes. |
| Registros candidatos | Los cinco repositorios DHI devolvieron denegación de acceso al consultar los tags exploratorios. Jaeger sigue pendiente del repositorio de Chainguard autorizado, su tag exacto, el emisor y la identidad del firmante. Cosign verificó el manifiesto ARM64 de OpenTelemetry 0.135.0 `sha256:330e0c7e4f4f60dc94f9657e5fb96ce9cfcf333b9aaa41a5c06b4ce4532de92d`. El lock completo de siete imágenes sigue ausente. |
| Imágenes y CVE | Syft generó un SBOM para cada una de las siete imágenes diagnósticas de ARM64. Trivy encontró resultados HIGH o CRITICAL en todas. Se descargó y escaneó también el manifiesto ARM64 exacto de OpenTelemetry firmado, que devolvió 85 HIGH y 8 CRITICAL. La firma identifica al publicador y el digest. El escaneo de ese digest falló el umbral vigente. |
| Fuentes y dependencias | SBOM CycloneDX con 373 componentes Rust y 78 de npm. Cargo Audit y npm audit devolvieron cero vulnerabilidades para las bases consultadas. Gitleaks pasó sobre la instantánea y Trivy no registró hallazgos HIGH o CRITICAL en dependencias de la instantánea. La salida de Trivy reconoció dos objetivos de dependencias y ningún objetivo de configuración. El workspace carece de historial Git disponible para escanear. Actionlint pasó sobre la CI local. |
| Correcciones de integración | El primer laboratorio conservó el FAIL por ejecutar la bandeja antes de instalar el workflow. Se movió el target completo `workflow_lab` después de instalar la definición y el segundo supervisor. El segundo conservó el FAIL por la colisión con una restricción creada por la prueba de gobernanza. El fixture de bandeja ahora actualiza la restricción existente y restaura las denegaciones previas al terminar. |
| Laboratorio repetido | 15 de 15 etapas PASS sobre la copia corregida y estable. Pasaron 27 pruebas Playwright con fixtures, Cargo check/test/Clippy, CRM y fundación empresarial, pruebas de gateway con identidad sintética, RLS y workflow, RabbitMQ, recuperación, observabilidad OTLP y restauración en una base nueva. Se retiraron los recursos del proyecto desechable. |
| Perfil release | El informe de la copia previa a la corrección del orden de pruebas registró 13 PASS y 8 BLOCKED. El preflight se bloqueó por falta del lock revisado. El runner dejó bloqueados el bootstrap, las pruebas con imágenes candidatas, el escaneo de candidatas y el build de liberación. El Compose de esa copia no se ejecutó y no se generó un candidato. |

### Decisiones y evidencias pendientes para el cierre

- Aprobar el lock y el toolchain revisados para el repositorio de distribución del producto, cuyo historial y CI alojada deben estar disponibles para la verificación.
- Proveer acceso de lectura a DHI y a las atestaciones de Docker Scout, y confirmar el repositorio, tag, emisor e identidad de firma de Jaeger en Chainguard. Revisar una versión de OpenTelemetry compatible con el umbral de CVE vigente y verificarla antes de aprobar el lock ARM64 de las siete imágenes.
- Identificar el IdP y entorno objetivo autorizados, y acordar el perfil de carga y los criterios de aceptación. Ejecutar los pendientes de identidad, membresías, accesibilidad, seguridad independiente, broker, webhooks, observabilidad y recuperación documentados en OpenSpec.
- Con las evidencias requeridas y 21 PASS sobre un candidato verificable, aprobar el acta KAIROS, el alcance de la liberación, el artefacto firmado y el plan de rollback. Las aprobaciones experimentales hasta 1J constan en sus actas.

Los informes completos se conservan en `.readiness/gate1k-fresh.mRI0yjGc/.readiness/run-u01g5xzs/` (laboratorio), `.readiness/gate1k-release-check.TwFqcJjc/.readiness/run-at890f3z/` (release bloqueado), `.readiness/gate1k-current-review.zQdU9EQV/` (Cargo.lock y manifiestos) y `.readiness/gate1k-current-supply.cdyaCNiu/` (cadena de suministro).

La [revisión posterior de OpenTelemetry 0.167.0](RELEASE_1K_CANDIDATE_IMAGES.md#revisión-del-pin-de-opentelemetry--1-de-enero-de-2027) encontró un manifiesto ARM64 firmado con cero hallazgos HIGH o CRITICAL. El smoke usó una adaptación privada de la configuración Prometheus. La promoción se documenta en el [registro del pin aplicado](RELEASE_1K_CANDIDATE_IMAGES.md#pin-aplicado-y-validación-en-laboratorio-nuevo).

## Carga y recuperación sin imágenes candidatas

Fecha: 1 de enero de 2027. Se usaron dos clústeres PostgreSQL nativos efímeros, un contenedor local RabbitMQ 4.1.8 de un nodo y una copia privada de la API que confiaba en el certificado efímero de un IdP HTTPS local. Chromium obtuvo las sesiones sintéticas de vendedor y supervisor con Authorization Code y PKCE. El generador HTTP llamó a la API en loopback y midió hasta consumir la respuesta. La API usó un pool de ocho conexiones y el worker corrió con telemetría y webhooks deshabilitados. Los escenarios no usaron DHI, Jaeger ni Compose.

| Escenario | Concurrencia | Operaciones | p95 | Rendimiento observado |
| --- | ---: | ---: | ---: | ---: |
| Página de 25 cotizaciones, 4 s | 1 | 2.290 | 2,09 ms | 572,3 lecturas/s |
| Página de 25 cotizaciones, 4 s | 4 | 8.675 | 2,23 ms | 2.167,6 lecturas/s |
| Página de 25 cotizaciones, 4 s | 12 | 10.488 | 7,27 ms | 2.618,1 lecturas/s |
| Crear, enviar y aprobar | 1 | 30 | 26,96 ms | 80,4 ciclos/s |
| Crear, enviar y aprobar | 4 | 60 | 23,01 ms | 395,1 ciclos/s |
| Crear, enviar y aprobar | 12 | 120 | 19,38 ms | 840,0 ciclos/s |
| Crear, enviar y aprobar con RabbitMQ detenido | 12 | 60 | 106,42 ms | 257,0 ciclos/s |

Las 21.453 lecturas y los 270 ciclos completaron sus estados HTTP esperados. Los ciclos incluyeron repeticiones de algunas aprobaciones con la misma clave de idempotencia. Los resultados representan ráfagas y ventanas breves con datos sintéticos en un solo host. Falta acordar el perfil representativo y los criterios de aceptación del entorno objetivo.

- **RabbitMQ.** Se drenaron los eventos de la fase inicial antes de detener el broker. Durante el corte se confirmaron 60 ventas y quedaron 60 pendientes de entrega. Desde el inicio del broker hasta la reconciliación del Inbox transcurrieron 4,406 s, incluido el arranque del worker. Quedaron 270 pedidos, 270 entradas de outbox confirmadas y 270 entradas de inbox, sin filas terminales ni trabajos de webhook.
- **PostgreSQL.** Durante el corte, la API devolvió readiness 503 y liveness 200. Desde el inicio del reinicio hasta readiness 200 transcurrieron 221 ms. La última cotización aprobada seguía disponible.
- **Restauración.** La copia tomó 0,101 s. Crear un segundo clúster, aprovisionar sus roles, restaurar la copia y verificarla tomó 1,231 s. Coincidieron los recuentos de 11 tablas, todos los IDs de inbox y los indicadores RLS. Los tiempos son observaciones de laboratorio. Faltan los objetivos de RPO/RTO del entorno objetivo y el ejercicio de alta disponibilidad.

La evidencia privada y el controlador se conservan en .readiness/gate1k-load-recovery.krR50sSG/. Los dos clústeres se detuvieron, se retiró el contenedor del broker y los Compose conservaron sus hashes. Las verificaciones de liberación siguen abiertas en la lista de tareas de 1K.

## Revisión local de seguridad, licencias y SBOM

Fecha: 1 de enero de 2027. La revisión se ejecutó sobre una copia privada de la fuente y el manifiesto ARM64 exacto de OpenTelemetry 0.167.0, que se descargó y verificó con Cosign para este recorrido. No se consultaron DHI ni el Jaeger candidato. Los Compose se leyeron para los controles estáticos y conservaron sus hashes.

| Área | Resultado |
| --- | --- |
| Fuente y dependencias | RustSec devolvió cero vulnerabilidades y cero advertencias. npm audit devolvió cero avisos. Gitleaks no detectó secretos en la instantánea, aplicando la excepción existente por hash de la llave sintética. Trivy no detectó HIGH ni CRITICAL en los dos objetivos de dependencias reconocidos. Trivy no reconoció objetivos de configuración. |
| Configuración y controles | Pasaron Actionlint, los validadores del Collector, Prometheus y Alertmanager, y la revisión estática de puertos loopback, ausencia de montajes del socket Docker y privilegios de CI. Pasaron cuatro pruebas Rust de seguridad y, en un PostgreSQL desechable, el rechazo de mutación del ledger para cuatro logins, la reversión de una política y la rotación de una credencial sintética. |
| Inventarios CycloneDX | Se generaron SBOM de 373 componentes Rust, 78 npm y 1.107 del manifiesto ARM64 de OpenTelemetry. El escaneo de la imagen devolvió 0 HIGH y 0 CRITICAL sobre el binario. El SBOM de la imagen contiene datos de licencia de un componente. La etiqueta OCI declara Apache-2.0 para la distribución y la consulta de SBOM del registro no devolvió un inventario complementario. |
| Rust | Se verificaron los checksums y las declaraciones de los 357 crates del lock. El grafo de dependencias normales de los cinco binarios previstos abarcó 283 crates en Linux ARM64 y 284 en Linux x86-64. Son alcances de resolución Cargo. Se recopilaron textos de 273 crates del grafo en sus archivos de paquete y de siete más en los commits upstream declarados. No se localizaron avisos autónomos en el paquete o árbol exacto de cms 0.2.3, cookie-factory 0.3.3, crc-catalog 2.5.0 y p12-keystore 0.2.1. |
| Frontend | Los 28 paquetes instalados declararon licencia. Las otras 50 entradas del lock son opcionales que no se instalaron en esta plataforma. Un build de análisis con sourcemaps produjo JavaScript con los mismos hashes que el build ordinario e identificó cinco paquetes incluidos: jwt-decode, oidc-client-ts, React, React DOM y scheduler. Sus archivos LICENSE se recopilaron en el borrador privado. |
| Avisos de distribución | La revisión detectó que el empaquetador incluía SBOM y locks y omitía el LICENSE del proyecto y los avisos de terceros. Se preparó un borrador privado con los textos recuperados. En el filesystem de la imagen de OpenTelemetry no se localizaron archivos de licencia o avisos por nombre. La cobertura transitiva requiere cotejo con la distribución final. |

Para la revisión de distribución se identificaron las atribuciones MIT, los textos y avisos aplicables de Apache-2.0, los textos Unicode de los paquetes de ICU y la declaración CDLA-Permissive-2.0 de los datos de certificados de webpki-roots. El borrador conserva los textos originales y registra el commit de cada recuperación upstream. La aceptación final requiere revisar las condiciones sobre el contenido efectivamente distribuido. [MIT](https://opensource.org/license/mit) · [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0) · [Unicode](https://www.unicode.org/license.txt) · [CDLA-Permissive-2.0](https://spdx.org/licenses/CDLA-Permissive-2.0.html) · [Licencia upstream de OpenTelemetry 0.167.0](https://github.com/open-telemetry/opentelemetry-collector-releases/blob/v0.167.0/LICENSE)

La evidencia privada se conserva en .readiness/gate1k-security-review.U3XE6YVe/. Quedan pendientes el empaquetado y la validación de avisos contra el artefacto final, el historial del repositorio de distribución, la revisión de seguridad independiente y del entorno objetivo, el acceso y los escaneos de DHI y del Jaeger candidato, y el perfil integral de release con su aprobación. El gate 1K sigue abierto.

## Validación del empaquetado de licencias

El 1 de enero de 2027 se verificó en un laboratorio nuevo el escritor de licencias del empaquetador. El ZIP de diagnóstico conservó el LICENSE de Ishizue en la raíz y el árbol de avisos en licenses/third-party/. Las 531 entradas coincidieron byte por byte con sus fuentes y la comprobación CRC del ZIP pasó. Los casos negativos rechazaron una carpeta de avisos vacía, un enlace simbólico, un aviso alterado y un aviso eliminado después de validar los hashes.

La prueba invocó el mismo escritor que utiliza el empaquetador. El comando de empaquetado rechazó el informe de diagnóstico, por lo que no generó un candidato de liberación. Pasaron 18 pruebas operativas y la validación estática y de OpenSpec. El laboratorio quedó en .readiness/license-package-final.ORn9Wb8x/. Se usó el borrador de textos de la revisión local para verificar la inclusión en el ZIP.

La generación del candidato completo sigue pendiente del conjunto de avisos revisado para distribución, incluidos los cuatro crates sin textos localizados, y del lock firmado de imágenes. DHI y el Jaeger candidato no participaron. El gate 1K permanece abierto.


## Avisos de distribución de la aplicación

Se resolvió la búsqueda de los cuatro crates que tenían textos pendientes. En los commits exactos registrados por Cargo, se localizaron los textos MIT y la atribución REUSE de cookie-factory 0.3.3, y los textos MIT y Apache 2.0 de crc-catalog 2.5.0. Los README de cms 0.2.3 y p12-keystore 0.2.1 declaran Apache 2.0 como opción. Se incorporó el [texto canónico de la ASF](https://www.apache.org/licenses/LICENSE-2.0.txt) para ambos crates y se registraron las referencias a sus declaraciones, sin atribuirles el texto de otro crate.

El [inventario de distribución](../release-policy/third-party-notices/NOTICE.md) contiene 535 archivos de licencia y atribución para 284 crates y cinco paquetes npm. El manifiesto de procedencia registra los hashes de los locks, los commits o archivos de origen y el SHA-256 de cada texto. Se verificaron los checksums de los archivos .crate antes de recuperar sus avisos.

En un nuevo laboratorio privado, npm instaló el lock sin scripts y el build de análisis reprodujo los hashes del JavaScript ordinario e identificó los mismos cinco paquetes del inventario. El escritor del empaquetador produjo un ZIP de diagnóstico con 538 entradas, incluido LICENSE. Pasaron la comprobación CRC, la comparación de rutas y el cotejo byte por byte con los hashes del manifiesto. Las 18 pruebas pasaron, Gitleaks no detectó secretos en los avisos y el comando de release rechazó el informe diagnóstico. Evidencia privada en .readiness/gate1k-notices-final.m4yfYymO/.

El conjunto corresponde al alcance de distribución de la aplicación analizado. El cotejo de los avisos con el artefacto final, la revisión de las imágenes OCI, DHI y el Jaeger candidato permanecen pendientes en 1K.

## Preflight del repositorio de distribución y CI alojada

Fecha: 1 de enero de 2027. El workspace de Core carece de metadatos Git y remoto. La consulta de solo lectura a GitHub confirmó que mangrovex/ishizue es público, su rama principal contiene el sitio y su único workflow registrado es el de GitHub Pages. Esa rama no contiene Cargo.toml, Cargo.lock ni .github/workflows/ci.yml. En los repositorios accesibles consultados no se identificó un destino de distribución del código. [Repositorio consultado](https://github.com/mangrovex/ishizue)

En un repositorio local desechable, sin remoto, se comprobó que Cargo.lock entra al índice sin excepciones a .gitignore y conserva byte por byte el SHA-256 d3bab1648e31d727a5317c1beb0ef6a9a68f0d20e4ac244e5e3e73af62beaf33. Los metadatos Cargo se resolvieron offline con el lock para Linux x86-64 y ARM64. El lock debe registrarse en el mismo commit que los manifiestos del workspace, el código y los insumos de CI. Su aprobación formal y la del toolchain de distribución siguen pendientes.

| Paso | Qué falta |
| --- | --- |
| Destino de distribución | Confirmar el repositorio y rama del producto, acceso de escritura y permisos de Actions. El sitio público no se ha designado como distribución del código. La instantánea, avisos y evidencias públicas requeridas deben revisarse antes del primer PR. |
| Bloqueo por fixture | El checkout reproducido falló en la validación estática porque .gitignore excluye TEST_ONLY_private.pem. El verificador y las pruebas Rust lo requieren. Definir una forma reproducible de provisionar exclusivamente el fixture sintético, manteniendo excluidas las credenciales reales y revisando los controles de fuente asociados. |
| Integridad de avisos | Con la configuración Git local, un checkout normalizó tres textos CRLF y cambió sus hashes. La prueba aislada con el atributo -text para el árbol de avisos preservó los 537 archivos byte por byte. Aplicar y verificar una regla de preservación de bytes en el repositorio de distribución. |
| Reproducibilidad del workflow | El job backend puede generar Cargo.lock cuando falta, mientras integración exige el archivo presente. Configurar backend para fallar si falta el lock versionado. Alinear las versiones de Rust y Node del runner con el toolchain aprobado y comprobar en un checkout limpio. |
| Plataforma de integración | El workflow usa ubuntu-24.04 x64 y el laboratorio selecciona un manifiesto ARM64 exacto de OpenTelemetry. Definir un runner ARM64 compatible o una estrategia de ejecución multiplataforma revisada, y probar Docker y Playwright en ese runner. [Runners alojados de GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) |
| Primera CI alojada | Con el código y el workflow registrados, push o PR ejecuta static, backend, web e integration. El job manual release-gate requiere también herramientas aprobadas y verificables en el runner, además del lock de las siete imágenes. Un despacho manual de este workflow activa ese job de release. [Desencadenadores y despacho manual](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/manually-run-a-workflow) |

El repositorio de prueba y los logs se conservan en .readiness/gate1k-ci-preflight.wqaVLxwp/. La regla Git de diagnóstico se aplicó solo allí. No se registró Cargo.lock en un repositorio remoto ni se disparó una ejecución alojada. DHI y el Jaeger candidato siguen pendientes. El gate 1K permanece abierto y los tres Compose conservaron sus hashes.
