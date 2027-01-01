-- Worker credentials are provisioned before migration. No backfill of old events.
GRANT USAGE ON SCHEMA arum TO arum_worker;
CREATE TABLE arum.integration_scope (
 login_role name PRIMARY KEY,
 tenant_id bigint NOT NULL, company_id bigint NOT NULL,
 FOREIGN KEY (tenant_id,company_id) REFERENCES arum.company(tenant_id,id)
);
ALTER TABLE arum.integration_scope ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.integration_scope FORCE ROW LEVEL SECURITY;
REVOKE ALL ON arum.integration_scope FROM PUBLIC;
GRANT SELECT ON arum.integration_scope TO arum_worker;
CREATE POLICY worker_binding ON arum.integration_scope FOR SELECT TO arum_worker USING(login_role=current_user);
CREATE FUNCTION arum.worker_in_scope(t bigint,c bigint) RETURNS boolean
LANGUAGE sql STABLE SECURITY INVOKER SET search_path=pg_catalog,arum
AS $$ SELECT EXISTS(SELECT 1 FROM arum.integration_scope s WHERE s.login_role=current_user AND s.tenant_id=t AND s.company_id=c) $$;
REVOKE ALL ON FUNCTION arum.worker_in_scope(bigint,bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION arum.worker_in_scope(bigint,bigint) TO arum_worker;

CREATE TABLE arum.integration_outbox (
 tenant_id bigint NOT NULL, company_id bigint NOT NULL, event_id text NOT NULL CHECK(length(event_id) BETWEEN 1 AND 200),
 body jsonb NOT NULL CHECK(jsonb_typeof(body)='object' AND octet_length(body::text)<=16384),
 status text NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','leased','sent','dead')),
 attempts integer NOT NULL DEFAULT 0 CHECK(attempts BETWEEN 0 AND 5),
 next_at timestamptz NOT NULL DEFAULT clock_timestamp(), lease_token text, lease_until timestamptz,
 last_error text CHECK(last_error IN ('broker_rejected','lease_expired','http_retry','http_permanent')),
 PRIMARY KEY(tenant_id,company_id,event_id),
 FOREIGN KEY(tenant_id,company_id) REFERENCES arum.company(tenant_id,id),
 CHECK((status='leased')=(lease_token IS NOT NULL AND lease_until IS NOT NULL)),
 CHECK((lease_token IS NULL)=(lease_until IS NULL))
);
CREATE INDEX integration_outbox_ready ON arum.integration_outbox(tenant_id,company_id,status,next_at);
CREATE TABLE arum.integration_inbox (
 tenant_id bigint NOT NULL, company_id bigint NOT NULL, event_id text NOT NULL,
 received_at timestamptz NOT NULL DEFAULT clock_timestamp(),
 PRIMARY KEY(tenant_id,company_id,event_id),
 FOREIGN KEY(tenant_id,company_id,event_id) REFERENCES arum.integration_outbox(tenant_id,company_id,event_id)
);
CREATE TABLE arum.webhook_delivery (
 tenant_id bigint NOT NULL, company_id bigint NOT NULL, event_id text NOT NULL,
 status text NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','leased','sent','dead')),
 attempts integer NOT NULL DEFAULT 0 CHECK(attempts BETWEEN 0 AND 5),
 next_at timestamptz NOT NULL DEFAULT clock_timestamp(), lease_token text, lease_until timestamptz,
 last_error text CHECK(last_error IN ('broker_rejected','lease_expired','http_retry','http_permanent')),
 PRIMARY KEY(tenant_id,company_id,event_id),
 FOREIGN KEY(tenant_id,company_id,event_id) REFERENCES arum.integration_inbox(tenant_id,company_id,event_id),
 CHECK((status='leased')=(lease_token IS NOT NULL AND lease_until IS NOT NULL)),
 CHECK((lease_token IS NULL)=(lease_until IS NULL))
);
CREATE INDEX webhook_ready ON arum.webhook_delivery(tenant_id,company_id,status,next_at);
DO $$
DECLARE t text;
BEGIN
 FOREACH t IN ARRAY ARRAY['integration_outbox','integration_inbox','webhook_delivery'] LOOP
  EXECUTE format('ALTER TABLE arum.%I ENABLE ROW LEVEL SECURITY',t);
  EXECUTE format('ALTER TABLE arum.%I FORCE ROW LEVEL SECURITY',t);
  EXECUTE format('REVOKE ALL ON arum.%I FROM PUBLIC',t);
  EXECUTE format('CREATE POLICY worker_read ON arum.%I FOR SELECT TO arum_worker USING(arum.worker_in_scope(tenant_id,company_id))',t);
  EXECUTE format('CREATE POLICY worker_insert ON arum.%I FOR INSERT TO arum_worker WITH CHECK(arum.worker_in_scope(tenant_id,company_id))',t);
 END LOOP;
 FOREACH t IN ARRAY ARRAY['integration_outbox','webhook_delivery'] LOOP
  EXECUTE format('CREATE POLICY worker_update ON arum.%I FOR UPDATE TO arum_worker USING(arum.worker_in_scope(tenant_id,company_id)) WITH CHECK(arum.worker_in_scope(tenant_id,company_id))',t);
  EXECUTE format('GRANT UPDATE(status,attempts,next_at,lease_token,lease_until,last_error) ON arum.%I TO arum_worker',t);
 END LOOP;
END $$;
GRANT SELECT ON arum.integration_inbox,arum.webhook_delivery TO arum_worker;
GRANT INSERT(tenant_id,company_id,event_id) ON arum.integration_inbox,arum.webhook_delivery TO arum_worker;
GRANT SELECT ON arum.integration_outbox TO arum_worker;
GRANT INSERT(tenant_id,company_id,event_id,body) ON arum.integration_outbox TO arum_app,arum_worker;
CREATE POLICY app_enqueue ON arum.integration_outbox FOR INSERT TO arum_app
 WITH CHECK(arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IN ('seller','supervisor') AND status='pending' AND attempts=0);

ALTER TABLE arum.workflow_event ALTER COLUMN actor_id DROP NOT NULL;
ALTER TABLE arum.workflow_event ADD COLUMN actor_kind text NOT NULL DEFAULT 'human'
 CHECK ((actor_kind='human' AND actor_id IS NOT NULL) OR (actor_kind='system' AND actor_id IS NULL));
CREATE POLICY workflow_human_only ON arum.workflow_event AS RESTRICTIVE FOR INSERT TO arum_app WITH CHECK(actor_kind='human');
GRANT SELECT(tenant_id,model_id,version,definition) ON arum.workflow_definition TO arum_worker;
GRANT SELECT(tenant_id,version,definition) ON arum.application_catalog TO arum_worker;
CREATE POLICY worker_definition ON arum.workflow_definition FOR SELECT TO arum_worker
 USING(EXISTS(SELECT 1 FROM arum.integration_scope s WHERE s.tenant_id=workflow_definition.tenant_id));
CREATE POLICY worker_catalog ON arum.application_catalog FOR SELECT TO arum_worker
 USING(EXISTS(SELECT 1 FROM arum.integration_scope s WHERE s.tenant_id=application_catalog.tenant_id));
GRANT SELECT ON arum.workflow_instance TO arum_worker;
GRANT UPDATE(state,revision,task_role,due_epoch) ON arum.workflow_instance TO arum_worker;
GRANT INSERT ON arum.workflow_event TO arum_worker;
CREATE POLICY worker_instance_read ON arum.workflow_instance FOR SELECT TO arum_worker USING(arum.worker_in_scope(tenant_id,company_id));
CREATE POLICY worker_instance_update ON arum.workflow_instance FOR UPDATE TO arum_worker
 USING(arum.worker_in_scope(tenant_id,company_id)) WITH CHECK(arum.worker_in_scope(tenant_id,company_id));
CREATE POLICY worker_system_event ON arum.workflow_event FOR INSERT TO arum_worker
 WITH CHECK(arum.worker_in_scope(tenant_id,company_id) AND actor_kind='system' AND actor_id IS NULL);

CREATE FUNCTION arum.enqueue_sales() RETURNS trigger LANGUAGE plpgsql SECURITY INVOKER SET search_path=pg_catalog AS $$
DECLARE eid text := format('sales:%s:%s:%s',NEW.tenant_id,NEW.company_id,NEW.order_id);
BEGIN
 INSERT INTO arum.integration_outbox(tenant_id,company_id,event_id,body)
 VALUES(NEW.tenant_id,NEW.company_id,eid,jsonb_build_object('version',1,'id',eid,'tenant_id',NEW.tenant_id,'company_id',NEW.company_id,'kind',NEW.event_type,'data',jsonb_build_object('order_id',NEW.order_id)));
 RETURN NEW;
END $$;
CREATE FUNCTION arum.enqueue_workflow() RETURNS trigger LANGUAGE plpgsql SECURITY INVOKER SET search_path=pg_catalog AS $$
DECLARE eid text := format('workflow:%s:%s:%s:%s:%s',NEW.tenant_id,NEW.company_id,NEW.model_id,NEW.id,NEW.revision);
BEGIN
 INSERT INTO arum.integration_outbox(tenant_id,company_id,event_id,body)
 VALUES(NEW.tenant_id,NEW.company_id,eid,jsonb_build_object('version',1,'id',eid,'tenant_id',NEW.tenant_id,'company_id',NEW.company_id,'kind',CASE WHEN NEW.actor_kind='system' THEN 'workflow.escalated.v1' ELSE 'workflow.transitioned.v1' END,'data',jsonb_build_object('model',NEW.model_id,'record_id',NEW.id,'revision',NEW.revision,'transition',NEW.transition_id,'state',NEW.to_state)));
 RETURN NEW;
END $$;
REVOKE ALL ON FUNCTION arum.enqueue_sales(),arum.enqueue_workflow() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION arum.enqueue_sales(),arum.enqueue_workflow() TO arum_app,arum_worker;
CREATE TRIGGER sales_integration AFTER INSERT ON arum.outbox_event FOR EACH ROW EXECUTE FUNCTION arum.enqueue_sales();
CREATE TRIGGER workflow_integration AFTER INSERT ON arum.workflow_event FOR EACH ROW EXECUTE FUNCTION arum.enqueue_workflow();
