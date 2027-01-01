-- Explicit administrative lab operation. Use psql -v variables; no auto-provision.
-- The operator must verify subject in the IdP independently before binding.
INSERT INTO arum.oidc_identity (tenant_id,issuer,subject,actor_id)
VALUES (:'tenant'::bigint,:'issuer',:'subject',:'actor'::bigint);
