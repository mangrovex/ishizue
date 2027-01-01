# Identity, Governance & Audit Hardening (1J)
Necesidad: consolidar controles antes de construir negocio. OIDC y ACL previos son base.
MUST: permiso tipado obligatorio UoW; RBAC explícito tres roles; overlay persistente por ámbito/actor; ABAC propietario y techo de aprobación de cotización; RLS restrictiva; roles operador/auditor separados, auditoría atómica; secretos env/archivo excluyentes; pruebas negativas y RustRover.
SHOULD: ciclo de rotación, SBOM y cierre CVE. Fuera: editor roles generales, grants dinámicos, ABAC arbitrario, MFA/SCIM/IdP propio, log todas denegaciones, WORM, Vault real, HA y cumplimiento certificado.
