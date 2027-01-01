-- One immutable workflow definition per tenant/model. No engine-generated DDL.
CREATE TABLE arum.workflow_definition (
 tenant_id bigint NOT NULL REFERENCES arum.application_catalog(tenant_id),
 model_id text NOT NULL CHECK(length(model_id) BETWEEN 1 AND 64),
 version integer NOT NULL CHECK(version=1),
 definition jsonb NOT NULL CHECK(jsonb_typeof(definition)='object' AND octet_length(definition::text)<=131072),
 created_by bigint NOT NULL, created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
 PRIMARY KEY(tenant_id,model_id),
 FOREIGN KEY(tenant_id,created_by) REFERENCES arum.metadata_admin(tenant_id,actor_id)
);
CREATE TABLE arum.workflow_instance (
 tenant_id bigint NOT NULL, company_id bigint NOT NULL, model_id text NOT NULL, id bigint NOT NULL,
 state text NOT NULL CHECK(length(state) BETWEEN 1 AND 64),
 revision bigint NOT NULL CHECK(revision BETWEEN 0 AND 9007199254740991),
 record_revision bigint NOT NULL CHECK(record_revision BETWEEN 1 AND 9007199254740991),
 task_role text CHECK(task_role IN ('seller','supervisor')),
 due_epoch bigint CHECK(due_epoch>0),
 CHECK((task_role IS NULL)=(due_epoch IS NULL)),
 PRIMARY KEY(tenant_id,company_id,model_id,id),
 FOREIGN KEY(tenant_id,model_id) REFERENCES arum.workflow_definition(tenant_id,model_id),
 FOREIGN KEY(tenant_id,company_id,model_id,id) REFERENCES arum.dynamic_record(tenant_id,company_id,model_id,id)
);
CREATE INDEX workflow_inbox ON arum.workflow_instance(tenant_id,company_id,model_id,task_role,id);
CREATE TABLE arum.workflow_event (
 tenant_id bigint NOT NULL, company_id bigint NOT NULL, model_id text NOT NULL, id bigint NOT NULL,
 revision bigint NOT NULL CHECK(revision>=0), transition_id text NOT NULL CHECK(length(transition_id) BETWEEN 1 AND 64),
 actor_id bigint NOT NULL, from_state text, to_state text NOT NULL,
 occurred_at timestamptz NOT NULL DEFAULT clock_timestamp(),
 PRIMARY KEY(tenant_id,company_id,model_id,id,revision),
 UNIQUE(tenant_id,company_id,model_id,id,transition_id),
 FOREIGN KEY(tenant_id,company_id,model_id,id) REFERENCES arum.workflow_instance(tenant_id,company_id,model_id,id),
 FOREIGN KEY(tenant_id,company_id,actor_id) REFERENCES arum.membership(tenant_id,company_id,actor_id)
);
REVOKE ALL ON arum.workflow_definition,arum.workflow_instance,arum.workflow_event FROM PUBLIC;
GRANT SELECT,INSERT ON arum.workflow_definition TO arum_meta;
GRANT SELECT (tenant_id,model_id,version,definition) ON arum.workflow_definition TO arum_app;
GRANT SELECT,INSERT ON arum.workflow_instance TO arum_app;
GRANT UPDATE (state,revision,record_revision,task_role,due_epoch) ON arum.workflow_instance TO arum_app;
GRANT SELECT,INSERT ON arum.workflow_event TO arum_app;
ALTER TABLE arum.workflow_definition ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.workflow_definition FORCE ROW LEVEL SECURITY;
ALTER TABLE arum.workflow_instance ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.workflow_instance FORCE ROW LEVEL SECURITY;
ALTER TABLE arum.workflow_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.workflow_event FORCE ROW LEVEL SECURITY;
CREATE POLICY workflow_meta_read ON arum.workflow_definition FOR SELECT TO arum_meta USING(arum.meta_authorized(tenant_id));
CREATE POLICY workflow_meta_install ON arum.workflow_definition FOR INSERT TO arum_meta WITH CHECK(arum.meta_authorized(tenant_id) AND arum.meta_actor(created_by));
CREATE POLICY workflow_member_read ON arum.workflow_definition FOR SELECT TO arum_app
 USING(EXISTS(SELECT 1 FROM arum.membership m WHERE m.tenant_id=workflow_definition.tenant_id AND m.active));
CREATE POLICY workflow_instance_read ON arum.workflow_instance FOR SELECT TO arum_app
 USING(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IS NOT NULL);
CREATE POLICY workflow_instance_insert ON arum.workflow_instance FOR INSERT TO arum_app
 WITH CHECK(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor') AND revision=0);
CREATE POLICY workflow_instance_update ON arum.workflow_instance FOR UPDATE TO arum_app
 USING(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor'))
 WITH CHECK(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor'));
CREATE POLICY workflow_event_read ON arum.workflow_event FOR SELECT TO arum_app
 USING(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IS NOT NULL);
CREATE POLICY workflow_event_insert ON arum.workflow_event FOR INSERT TO arum_app
 WITH CHECK(arum.in_scope(tenant_id,company_id) AND arum.is_actor(actor_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor'));
