# Rust ERP Platform — Engineering Pack 0.1.0
**31 diciembre 2026 | Fase 0 | Borrador para revisión, no autorización de construcción**

Este paquete inicia una plataforma original, no un fork. Nombre de trabajo: **Arumbral** (provisional).
1. Abrir esta carpeta en PyCharm o RustRover; leer [AGENTS.md](AGENTS.md).
2. Revisar [documento maestro](DOCUMENTO_MAESTRO.md), [evidencia GitHub](research/repositorios.md) y [ADR](adr/INDEX.md).
3. Revisar alcance en [matriz](governance/requisitos.csv), [gates](governance/gates.md) y [riesgos](governance/riesgos.md).
4. Revisar [cambio OpenSpec propuesto](openspec/changes/foundation-vertical-slice/proposal.md), sus specs, diseño y tareas.
5. Ejecutar `python3 scripts/validate_pack.py` desde esta carpeta. Es validación documental, no del software.
6. Antes de implementar: sponsor aprueba G1, responsables aprueban G2 y resuelven licencia, aislamiento y capacidad. Verificar versión instalada de OpenSpec y adaptar su configuración. No se ejecutó su CLI. No crear repositorio remoto ni entorno de producción automáticamente.

## Estado de evidencia
- **Observado:** lecturas estáticas mediante GitHub, con archivos y referencias en research.
- **Propuesto:** todo el diseño Rust, identidad, contratos, pruebas y estimaciones.
- **Validado documentalmente:** consistencia de IDs, dependencias, referencias de tests, ZIP y estructura básica.
- **No probado:** compilación Rust, PostgreSQL, UI, rendimiento, seguridad, sintaxis Mermaid con renderer, comportamiento OpenSpec. No hay código productivo.
