-- Independent immutable application catalog, one installed v1 per tenant.
CREATE TABLE arum.application_catalog (
 tenant_id bigint PRIMARY KEY REFERENCES arum.tenant(id),
 version integer NOT NULL CHECK(version=1),
 definition jsonb NOT NULL CHECK(jsonb_typeof(definition)='object' AND octet_length(definition::text)<=262144),
 created_by bigint NOT NULL,
 created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
 FOREIGN KEY(tenant_id,created_by) REFERENCES arum.metadata_admin(tenant_id,actor_id)
);
CREATE TABLE arum.dynamic_record (
 tenant_id bigint NOT NULL REFERENCES arum.application_catalog(tenant_id),
 company_id bigint NOT NULL,
 model_id text NOT NULL CHECK(length(model_id) BETWEEN 1 AND 64),
 id bigint NOT NULL CHECK(id BETWEEN 1 AND 9007199254740991),
 revision bigint NOT NULL CHECK(revision BETWEEN 0 AND 9007199254740991),
 data jsonb NOT NULL CHECK(jsonb_typeof(data)='object' AND octet_length(data::text)<=32768),
 PRIMARY KEY(tenant_id,company_id,model_id,id),
 FOREIGN KEY(tenant_id,company_id) REFERENCES arum.company(tenant_id,id)
);
CREATE TABLE arum.dynamic_audit (
 tenant_id bigint NOT NULL, company_id bigint NOT NULL, model_id text NOT NULL, id bigint NOT NULL,
 revision bigint NOT NULL, actor_id bigint NOT NULL,
 event text NOT NULL CHECK(event IN ('create','edit') OR event ~ '^action:[a-z][a-z0-9_.]{0,63}$'),
 occurred_at timestamptz NOT NULL DEFAULT clock_timestamp(),
 PRIMARY KEY(tenant_id,company_id,model_id,id,revision),
 FOREIGN KEY(tenant_id,company_id,model_id,id) REFERENCES arum.dynamic_record(tenant_id,company_id,model_id,id),
 FOREIGN KEY(tenant_id,company_id,actor_id) REFERENCES arum.membership(tenant_id,company_id,actor_id)
);
REVOKE ALL ON arum.application_catalog,arum.dynamic_record,arum.dynamic_audit FROM PUBLIC;
GRANT SELECT,INSERT ON arum.application_catalog TO arum_meta;
GRANT SELECT (tenant_id,version,definition) ON arum.application_catalog TO arum_app;
GRANT SELECT,INSERT ON arum.dynamic_record TO arum_app;
GRANT UPDATE (data,revision) ON arum.dynamic_record TO arum_app;
GRANT INSERT ON arum.dynamic_audit TO arum_app;
ALTER TABLE arum.application_catalog ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.application_catalog FORCE ROW LEVEL SECURITY;
ALTER TABLE arum.dynamic_record ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.dynamic_record FORCE ROW LEVEL SECURITY;
ALTER TABLE arum.dynamic_audit ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.dynamic_audit FORCE ROW LEVEL SECURITY;
CREATE POLICY catalog_meta_read ON arum.application_catalog FOR SELECT TO arum_meta USING(arum.meta_authorized(tenant_id));
CREATE POLICY catalog_meta_install ON arum.application_catalog FOR INSERT TO arum_meta WITH CHECK(arum.meta_authorized(tenant_id) AND arum.meta_actor(created_by));
CREATE POLICY catalog_member_read ON arum.application_catalog FOR SELECT TO arum_app
 USING(EXISTS(SELECT 1 FROM arum.membership m WHERE m.tenant_id=application_catalog.tenant_id AND m.active));
CREATE POLICY dynamic_read ON arum.dynamic_record FOR SELECT TO arum_app
 USING(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IS NOT NULL);
CREATE POLICY dynamic_insert ON arum.dynamic_record FOR INSERT TO arum_app
 WITH CHECK(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor') AND revision=0);
CREATE POLICY dynamic_update ON arum.dynamic_record FOR UPDATE TO arum_app
 USING(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor'))
 WITH CHECK(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor'));
CREATE POLICY dynamic_audit_insert ON arum.dynamic_audit FOR INSERT TO arum_app
 WITH CHECK(arum.in_scope(tenant_id,company_id) AND arum.is_actor(actor_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor'));
