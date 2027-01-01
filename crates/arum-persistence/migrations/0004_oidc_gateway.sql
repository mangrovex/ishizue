-- Only an authorized provisioning operator may bind external subjects.
CREATE TABLE arum.oidc_identity (
    tenant_id bigint NOT NULL REFERENCES arum.tenant(id),
    issuer text NOT NULL CHECK (octet_length(issuer) BETWEEN 1 AND 512),
    subject text NOT NULL CHECK (octet_length(subject) BETWEEN 1 AND 255),
    actor_id bigint NOT NULL CHECK (actor_id>0),
    active boolean NOT NULL DEFAULT true,
    PRIMARY KEY (tenant_id,issuer,subject),
    UNIQUE (tenant_id,actor_id)
);
REVOKE ALL ON arum.oidc_identity FROM PUBLIC;
GRANT SELECT ON arum.oidc_identity TO arum_app;
ALTER TABLE arum.oidc_identity ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.oidc_identity FORCE ROW LEVEL SECURITY;
CREATE POLICY identity_self ON arum.oidc_identity FOR SELECT TO arum_app
USING (active AND tenant_id::text=NULLIF(current_setting('arum.tenant',true),'')
 AND issuer=NULLIF(current_setting('arum.oidc_issuer',true),'')
 AND subject=NULLIF(current_setting('arum.oidc_subject',true),''));
-- App may read only the active generation for a tenant with matching company membership.
GRANT SELECT (tenant_id,generation,revision) ON arum.registry_active TO arum_app;
GRANT SELECT (tenant_id,generation,digest,snapshot) ON arum.registry_generation TO arum_app;
CREATE POLICY active_member_read ON arum.registry_active FOR SELECT TO arum_app
USING (EXISTS (SELECT 1 FROM arum.membership m WHERE m.tenant_id=registry_active.tenant_id AND m.active));
CREATE POLICY generation_member_read ON arum.registry_generation FOR SELECT TO arum_app
USING (EXISTS (SELECT 1 FROM arum.registry_active a WHERE a.tenant_id=registry_generation.tenant_id
 AND a.generation=registry_generation.generation));
