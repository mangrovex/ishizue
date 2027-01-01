# Evidencia de Fase 1B
Validado realmente:
- estructura Cargo y rutas de dependencias locales; TOML parseado;
- declaraciones de ENABLE/FORCE y políticas en seis tablas (control textual, no parser SQL);
- YAML de Compose interpretado y binding loopback;
- bash -n en scripts;
- generador de .env ejecutado en carpeta temporal: modo 0600, segunda ejecución rechazada sin sobrescritura; no se expusieron valores;
- archivos F0 y fuentes Rust de F1A comparados byte a byte con entrega anterior, idénticos;
- validador documental de F0: 18 requisitos y dependencias consistentes;
- cinco funciones de pruebas PostgreSQL declaradas (no ejecutadas).
Bloqueo: no hay Cargo, rustc, Docker o psql en esta máquina. verify-1b.sh devolvió código 2 por falta de Cargo. No se ejecutaron migraciones, RLS, transacciones, concurrencia, CLI OpenSpec ni análisis de vulnerabilidades de dependencias. Sin Cargo.lock porque no se resolvieron dependencias. No declarar que la implementación compila o que la seguridad está comprobada. El ZIP se verificará antes de entregar.

## Revalidación para cierre · 1 de enero de 2027

En PostgreSQL 18.4 desechable se aplicaron las migraciones acumuladas 0001–0010 y se volvió a ejecutar el migrador. Coincidieron las políticas y los grants de tablas y columnas antes y después de la segunda ejecución. Se inspeccionaron los roles y las seis tablas de 1B, con FORCE RLS y propietaria `arum_migrator`. La cuenta `arum_app` no tenía SUPERUSER, BYPASSRLS, CREATEROLE ni CREATEDB.

Pasaron las cinco pruebas de 1B con logins reales. Cubrieron acceso entre tenants y empresas, denegación de escritura cruzada, limpieza del contexto al reutilizar una conexión, replay concurrente, rechazo del migrador como login de aplicación y reversión después de insertar el pedido. El respaldo se restauró en una base nueva. Coincidieron los recuentos comprobados y la lista de tablas con FORCE RLS. El clúster se detuvo al finalizar.

El workspace compiló y pasó las pruebas Rust y Clippy con `--offline --locked`. La [ejecución desde RustRover](VALIDACION_1K.md) quedó registrada durante la revisión anterior del IDE. El control de formato devolvió 1 por diferencias de formato. Se generó el SBOM Rust y `cargo audit` devolvió cero avisos y advertencias. La revisión de seguridad formal, las obligaciones de licencias y los gates de promoción siguen pendientes. Evidencia privada en `.readiness/close-policy-drift.JvXH4Y08/` y `.readiness/close-postgres.zJYlGYL3/`.

La revisión posterior del clúster restaurado y el inventario de licencias se registraron en el [expediente de cierre 1B y 1C](CIERRE_1B_1C.md).
