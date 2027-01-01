# Procedimiento de candidato
1. En entorno aislado, abrir proyecto en RustRover, revisar dependencias y generar Cargo.lock. Revisar y registrar versión de Rust, Node, herramientas y sus procedencias. No usar locks de terceros. Ejecutar cargo fmt --all -- --check como diagnóstico (no reformatear el legado indiscriminadamente).
2. Aprobar cada imagen (repo, tag, arquitectura y sha256) usando manifest del registro oficial y revisión humana. Copiar release-policy/images.lock.example.json a images.lock.json y reemplazar null con repo:tag@sha256:<64 hex> exactamente para las siete imágenes. Los tags de referencia son configurables sólo por cambio revisado. Confirmar que cada digest corresponde a plataforma real y está firmado/verificado según política.
3. Instalar herramientas aprobadas cargo-audit, Syft, Trivy, Gitleaks, Docker, Node/npm, Python con dependencias y Chromium. No descargar ejecutables sin verificar. Actualizar base de vulnerabilidades. Revisar licencias y Git history (no cubiertos por scanner snapshot).
4. En copia nueva sin .env/.secrets ni recursos del proyecto Compose, usar:
 
       python3 ops/readiness.py --profile release --confirm-disposable-lab
 
   El runner no instala herramientas ni limpia volúmenes automáticamente. Asegurar Docker local, recursos descartables, puertos 55441/5681 libres, sin webhook externo. Tras cada intento usar copia limpia y, sólo comprobando nombre arumbral-phase1k-lab y que es descartable, limpiar manualmente los recursos en Docker Desktop o compose down -v desde esa copia. No ejecutar contra datos reales.
5. Revisar summary.json, logs privados, SBOM CycloneDX y reports, retener evidencia en repositorio seguro separado. Todos los 21 pasos deben estar PASS y la fuente sin cambios. Luego, con ruta exacta del reporte del paso anterior:
 
       python3 ops/package_candidate.py .readiness/run-XXX/summary.json
 
   Genera ZIP candidato NO firmado y su SHA256. Evidencia local no es atestación criptográfica; confiar sólo en operador/runner controlado y verificar integridad. No distribuye ni instala nada. Acta de aprobación independiente exige dual control, prueba real de IdP y E2E, licencias, seguridad, rendimiento y restauración, procedimiento de rollback y firma/provenance. Versionar/etiquetar únicamente después de aprobación.
## Licencia y avisos del ZIP

Antes de ejecutar el perfil release, colocar en `release-policy/third-party-notices/` los textos y las atribuciones revisadas para los componentes del candidato. Conservar los textos y sus rutas relativas en ese directorio. El empaquetador copia el `LICENSE` del proyecto en la raíz del ZIP y todo el directorio de avisos bajo `licenses/third-party/`. El reporte de release incorpora los SHA-256 de estos archivos y el empaquetador los verifica antes de incluirlos. Los avisos faltantes, vacíos o enlazados simbólicamente impiden generar el candidato.

El [borrador de avisos y la revisión de licencias](VALIDACION_1K.md#revisión-local-de-seguridad-licencias-y-sbom) documentan los componentes revisados y los textos que aún requieren verificación. El borrador privado sirve como insumo para preparar la evidencia de distribución.

El [conjunto de avisos de la aplicación](../release-policy/third-party-notices/NOTICE.md) y su inventario de procedencia ya están en el repositorio de trabajo. Al preparar el candidato, cotejar ese alcance con los binarios y el bundle finales. La revisión de avisos de las imágenes OCI sigue un alcance separado.
