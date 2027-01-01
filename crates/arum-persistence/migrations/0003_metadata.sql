-- Requires pre-created non-owner role arum_meta (lab bootstrap).
GRANT USAGE ON SCHEMA arum TO arum_meta;
CREATE TABLE arum.metadata_admin (
    tenant_id bigint NOT NULL REFERENCES arum.tenant(id),
    actor_id bigint NOT NULL CHECK (actor_id>0),
    active boolean NOT NULL DEFAULT true,
    PRIMARY KEY (tenant_id,actor_id)
);
CREATE TABLE arum.module_artifact (
    tenant_id bigint NOT NULL REFERENCES arum.tenant(id),
    module_id text NOT NULL CHECK (length(module_id) BETWEEN 1 AND 128),
    version text NOT NULL CHECK (length(version) BETWEEN 1 AND 128),
    digest text NOT NULL CHECK (digest ~ '^[0-9a-f]{64}$'),
    PRIMARY KEY (tenant_id,module_id,version)
);
CREATE TABLE arum.registry_generation (
    tenant_id bigint NOT NULL REFERENCES arum.tenant(id),
    generation bigint NOT NULL CHECK (generation>0),
    digest text NOT NULL CHECK (digest ~ '^[0-9a-f]{64}$'),
    snapshot jsonb NOT NULL CHECK (jsonb_typeof(snapshot)='object'),
    created_by bigint NOT NULL,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (tenant_id,generation),
    FOREIGN KEY (tenant_id,created_by) REFERENCES arum.metadata_admin(tenant_id,actor_id)
);
CREATE TABLE arum.registry_active (
    tenant_id bigint PRIMARY KEY REFERENCES arum.tenant(id),
    generation bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision>0),
    FOREIGN KEY (tenant_id,generation) REFERENCES arum.registry_generation(tenant_id,generation),
    CHECK (revision>=generation)
);
CREATE TABLE arum.registry_audit (
    tenant_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision>0),
    generation bigint NOT NULL,
    actor_id bigint NOT NULL,
    action text NOT NULL CHECK (action IN ('publish','rollback')),
    occurred_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (tenant_id,revision),
    FOREIGN KEY (tenant_id,generation) REFERENCES arum.registry_generation(tenant_id,generation),
    FOREIGN KEY (tenant_id,actor_id) REFERENCES arum.metadata_admin(tenant_id,actor_id)
);
REVOKE ALL ON arum.metadata_admin,arum.module_artifact,arum.registry_generation,arum.registry_active,arum.registry_audit FROM PUBLIC;
GRANT SELECT ON arum.metadata_admin TO arum_meta;
GRANT SELECT,INSERT ON arum.module_artifact,arum.registry_generation,arum.registry_active,arum.registry_audit TO arum_meta;
GRANT UPDATE (generation,revision) ON arum.registry_active TO arum_meta;
CREATE FUNCTION arum.meta_scope(t bigint) RETURNS boolean LANGUAGE sql STABLE SECURITY INVOKER SET search_path=pg_catalog
AS $$ SELECT COALESCE(t::text=NULLIF(current_setting('arum.meta_tenant',true),''),false) $$;
CREATE FUNCTION arum.meta_actor(a bigint) RETURNS boolean LANGUAGE sql STABLE SECURITY INVOKER SET search_path=pg_catalog
AS $$ SELECT COALESCE(a::text=NULLIF(current_setting('arum.meta_actor',true),''),false) $$;
ALTER TABLE arum.metadata_admin ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.metadata_admin FORCE ROW LEVEL SECURITY;
CREATE POLICY meta_admin_self ON arum.metadata_admin FOR SELECT TO arum_meta
USING (arum.meta_scope(tenant_id) AND arum.meta_actor(actor_id) AND active);
CREATE FUNCTION arum.meta_authorized(t bigint) RETURNS boolean LANGUAGE sql STABLE SECURITY INVOKER SET search_path=pg_catalog,arum
AS $$ SELECT arum.meta_scope(t) AND EXISTS (SELECT 1 FROM arum.metadata_admin a WHERE a.tenant_id=t AND a.active AND arum.meta_actor(a.actor_id)) $$;
REVOKE ALL ON FUNCTION arum.meta_scope(bigint),arum.meta_actor(bigint),arum.meta_authorized(bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION arum.meta_scope(bigint),arum.meta_actor(bigint),arum.meta_authorized(bigint) TO arum_meta;

ALTER TABLE arum.module_artifact ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.module_artifact FORCE ROW LEVEL SECURITY;
CREATE POLICY artifact_read ON arum.module_artifact FOR SELECT TO arum_meta USING (arum.meta_authorized(tenant_id));
CREATE POLICY artifact_insert ON arum.module_artifact FOR INSERT TO arum_meta WITH CHECK (arum.meta_authorized(tenant_id));

ALTER TABLE arum.registry_generation ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.registry_generation FORCE ROW LEVEL SECURITY;
CREATE POLICY generation_read ON arum.registry_generation FOR SELECT TO arum_meta USING (arum.meta_authorized(tenant_id));
CREATE POLICY generation_insert ON arum.registry_generation FOR INSERT TO arum_meta
WITH CHECK (arum.meta_authorized(tenant_id) AND arum.meta_actor(created_by));

ALTER TABLE arum.registry_active ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.registry_active FORCE ROW LEVEL SECURITY;
CREATE POLICY active_read ON arum.registry_active FOR SELECT TO arum_meta USING (arum.meta_authorized(tenant_id));
CREATE POLICY active_insert ON arum.registry_active FOR INSERT TO arum_meta WITH CHECK (arum.meta_authorized(tenant_id));
CREATE POLICY active_update ON arum.registry_active FOR UPDATE TO arum_meta
USING (arum.meta_authorized(tenant_id)) WITH CHECK (arum.meta_authorized(tenant_id));

ALTER TABLE arum.registry_audit ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.registry_audit FORCE ROW LEVEL SECURITY;
CREATE POLICY registry_audit_read ON arum.registry_audit FOR SELECT TO arum_meta USING (arum.meta_authorized(tenant_id));
CREATE POLICY registry_audit_insert ON arum.registry_audit FOR INSERT TO arum_meta
WITH CHECK (arum.meta_authorized(tenant_id) AND arum.meta_actor(actor_id));
