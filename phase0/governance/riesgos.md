# Registro de amenazas y riesgos
Escala cualitativa provisional: alto = puede impedir aislamiento, integridad, licitud o viabilidad; medio = impacto manejable con controles. Probabilidad no medida, riesgo residual pendiente de prueba y aceptación.
| ID | Amenaza / impacto | Control propuesto | Prueba / evidencia esperada | Dueño | Prioridad |
|---|---|---|---|---|---|
| R-01 | Dependencia/copias/licencia incompatible | procedencia, SBOM, política legal | revisión licencia, expediente de componentes | legal/sponsor | Alta |
| R-02 | Acoplamiento dominios, sobrecoste | puertos, arquitectura modular y tests | test dependencias, revisión ADR | arquitectura | Alta |
| R-03 | IDOR, escalada, fuga tenant/empresa | membership, policy, RLS, field checks | T-03/04/05; suite API/DB negativa | seguridad/DBA | Alta |
| R-04 | Pérdida precisión/datos, inyección | decimal exacto, FK, bind, filters allowlist | T-06/07; negativos e integridad | backend/DBA | Alta |
| R-05 | Colisión/ciclo referencia, caché obsoleta | registry DAG, hash, fail fast | T-08/09 | arquitectura | Alta |
| R-06 | XSS/UI filtra datos | AST allowlist, CSP, permisos campos | T-05/10 | frontend | Alta |
| R-07 | Migración parcial, paquete no confiable | staging, hash/firma, expansión y backup | T-11/12 | DBA | Alta |
| R-08 | Pedido duplicado, audit/outbox perdido | idempotencia, CAS, Tx, unique | T-13/14/15 | backend | Alta |
| R-09 | Agente/plugin exfiltra datos | diferir; sandbox y aprobación futura | no habilitar runtime, revisión exposición | seguridad | Alta |
| R-10 | Caída/backup no recuperable/secretos | restore, observabilidad, secrets externos | T-16/17 | DevSecOps | Alta |
| R-11 | Baja adopción / Rust skills | piloto, formación, pares, ADKAR | T-18 | PO | Media |
| R-12 | Alcance irreal / sin capacidad | gates MoSCoW y estimates revisables | G1 acta y revisión capacidad | sponsor | Alta |
Ningún riesgo está cerrado. Pruebas de seguridad solo ambiente propio autorizado.
