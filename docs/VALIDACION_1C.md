# Evidencias F1C
- Python 3: TOML parse, rutas Cargo, dos paquetes declarativos validados con JSON Schema Draft 2020-12 y schema validado; comprobación textual de ENABLE/FORCE y policies en cinco tablas de metadata; scripts bash -n; Compose YAML con puerto loopback/proyecto separado.
- Generador local de secretos ejecutado en directorio temporal: permisos 0600 y rechazo de sobrescritura. No se entregan secretos.
- F0 y fuentes/migraciones de 1B comparadas byte a byte excepto ajuste específico en test postgres_lab.rs (el conteo ahora filtra las seis tablas comerciales).
- Validador documental F0 pasa, 18 requisitos. 
- Escritas 11 pruebas del compilador y dos pruebas PostgreSQL, incluidas rollback y CAS concurrente, negativa RLS y separación de roles; no ejecutadas.
- verify-1c.sh devolvió exit 2 por falta de Cargo. El entorno no cuenta con rustc/Cargo/Docker/psql. No se ejecutó ningún servidor, migración, SQL, CLI OpenSpec ni pruebas Rust. Tampoco se generó Cargo.lock (resolución real pendiente).
- No se evaluó desempeño, dependencias reales o seguridad productiva. Las decisiones de alcance, arquitectura, licenciamiento y promoción siguen pendientes de G1/G2.

## Revalidación para cierre · 1 de enero de 2027

Pasaron las 11 pruebas del compilador y las dos pruebas PostgreSQL del registro en un clúster local desechable, migrado con la secuencia acumulada 0001–0010. Se verificaron la publicación y lectura durable, el replay, el rollback del puntero, la reversión de una publicación fallida, el CAS concurrente, el aislamiento por tenant y la separación de roles. Las políticas y los grants coincidieron tras repetir el migrador. OpenSpec pasó en modo estricto.

Se inventariaron las expresiones de licencia informadas por Cargo para macOS ARM64. El SBOM Rust y `cargo audit` se regeneraron para el lock actual y el auditor no reportó avisos ni advertencias. Quedan pendientes la revisión de obligaciones de licencias y la aprobación de los gates. Evidencia privada en `.readiness/close-policy-drift.JvXH4Y08/` y `.readiness/close-postgres.zJYlGYL3/`.

La revisión posterior del clúster restaurado y el inventario de licencias se registraron en el [expediente de cierre 1B y 1C](CIERRE_1B_1C.md).
