-- Additive security overlay. Role bindings are provisioned by trusted DB operator.
GRANT USAGE ON SCHEMA arum TO arum_governor,arum_auditor;
CREATE TABLE arum.governance_scope(
 login_role name PRIMARY KEY CHECK(login_role IN ('arum_governor','arum_auditor')),
 tenant_id bigint NOT NULL,company_id bigint NOT NULL,
 FOREIGN KEY(tenant_id,company_id) REFERENCES arum.company(tenant_id,id)
);
ALTER TABLE arum.governance_scope ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.governance_scope FORCE ROW LEVEL SECURITY;
REVOKE ALL ON arum.governance_scope FROM PUBLIC;
GRANT SELECT ON arum.governance_scope TO arum_governor,arum_auditor;
CREATE POLICY gov_scope_self ON arum.governance_scope FOR SELECT TO arum_governor,arum_auditor USING(login_role=session_user AND login_role=current_user);
CREATE FUNCTION arum.governance_in_scope(t bigint,c bigint) RETURNS boolean
LANGUAGE sql STABLE SECURITY INVOKER SET search_path=pg_catalog,arum AS $$
 SELECT EXISTS(SELECT 1 FROM arum.governance_scope s WHERE s.login_role=session_user AND s.tenant_id=t AND s.company_id=c)
$$;
REVOKE ALL ON FUNCTION arum.governance_in_scope(bigint,bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION arum.governance_in_scope(bigint,bigint) TO arum_governor,arum_auditor;

CREATE TABLE arum.security_restriction(
 tenant_id bigint NOT NULL,company_id bigint NOT NULL,actor_id bigint NOT NULL,
 denied text[] NOT NULL DEFAULT ARRAY[]::text[],
 approval_limit_minor bigint CHECK(approval_limit_minor>0),
 PRIMARY KEY(tenant_id,company_id,actor_id),
 FOREIGN KEY(tenant_id,company_id,actor_id) REFERENCES arum.membership(tenant_id,company_id,actor_id),
 CHECK(cardinality(denied)<=12 AND array_position(denied,NULL) IS NULL AND denied <@ ARRAY['quote.read','quote.create','quote.submit','quote.approve','metadata.read','app.read','app.create','app.edit','app.action','flow.read','flow.start','flow.step']::text[])
);
ALTER TABLE arum.security_restriction ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.security_restriction FORCE ROW LEVEL SECURITY;
REVOKE ALL ON arum.security_restriction FROM PUBLIC;
GRANT SELECT ON arum.security_restriction TO arum_app,arum_governor;
GRANT INSERT ON arum.security_restriction TO arum_governor;
GRANT UPDATE(denied,approval_limit_minor) ON arum.security_restriction TO arum_governor;
CREATE POLICY restriction_self_read ON arum.security_restriction FOR SELECT TO arum_app
 USING(arum.in_scope(tenant_id,company_id) AND arum.is_actor(actor_id) AND arum.member_role(tenant_id,company_id) IS NOT NULL);
CREATE POLICY restriction_governor_read ON arum.security_restriction FOR SELECT TO arum_governor USING(arum.governance_in_scope(tenant_id,company_id));
CREATE POLICY restriction_governor_insert ON arum.security_restriction FOR INSERT TO arum_governor WITH CHECK(arum.governance_in_scope(tenant_id,company_id));
CREATE POLICY restriction_governor_update ON arum.security_restriction FOR UPDATE TO arum_governor USING(arum.governance_in_scope(tenant_id,company_id)) WITH CHECK(arum.governance_in_scope(tenant_id,company_id));

-- Coordinate policy updates with UoW decisions. Governor must not write via app connection.
CREATE FUNCTION arum.lock_restriction() RETURNS trigger LANGUAGE plpgsql SECURITY INVOKER SET search_path=pg_catalog AS $$
BEGIN
 PERFORM pg_advisory_xact_lock(hashtextextended(format('arum:governance:%s:%s',NEW.tenant_id,NEW.company_id),0));
 RETURN NEW;
END $$;
REVOKE ALL ON FUNCTION arum.lock_restriction() FROM PUBLIC;
CREATE TRIGGER security_restriction_lock BEFORE INSERT OR UPDATE ON arum.security_restriction FOR EACH ROW EXECUTE FUNCTION arum.lock_restriction();

CREATE FUNCTION arum.permission_not_denied(t bigint,c bigint,p text) RETURNS boolean
LANGUAGE sql STABLE SECURITY INVOKER SET search_path=pg_catalog,arum AS $$
 SELECT arum.in_scope(t,c) AND arum.member_role(t,c) IS NOT NULL
 AND NOT EXISTS(SELECT 1 FROM arum.security_restriction r WHERE r.tenant_id=t AND r.company_id=c AND arum.is_actor(r.actor_id) AND p=ANY(r.denied))
$$;
CREATE FUNCTION arum.approval_attributes(t bigint,c bigint,owner bigint,amount bigint) RETURNS boolean
LANGUAGE sql STABLE SECURITY INVOKER SET search_path=pg_catalog,arum AS $$
 SELECT arum.permission_not_denied(t,c,'quote.approve') AND arum.member_role(t,c)='supervisor' AND NOT arum.is_actor(owner) AND amount>0
 AND NOT EXISTS (SELECT 1 FROM arum.security_restriction r WHERE r.tenant_id=t AND r.company_id=c AND arum.is_actor(r.actor_id) AND r.approval_limit_minor<amount)
$$;
REVOKE ALL ON FUNCTION arum.permission_not_denied(bigint,bigint,text),arum.approval_attributes(bigint,bigint,bigint,bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION arum.permission_not_denied(bigint,bigint,text),arum.approval_attributes(bigint,bigint,bigint,bigint) TO arum_app;
-- Existing permissive policies still required. Restrictive predicates never grant extra access.
CREATE POLICY quote_harden_insert ON arum.quotation AS RESTRICTIVE FOR INSERT TO arum_app
 WITH CHECK (arum.permission_not_denied(tenant_id,company_id,'quote.create'));
CREATE POLICY quote_harden_update ON arum.quotation AS RESTRICTIVE FOR UPDATE TO arum_app
 USING (CASE WHEN arum.member_role(tenant_id,company_id)='seller' THEN arum.is_actor(created_by) AND arum.permission_not_denied(tenant_id,company_id,'quote.submit')
 ELSE arum.approval_attributes(tenant_id,company_id,created_by,total_minor) END)
 WITH CHECK (CASE WHEN arum.member_role(tenant_id,company_id)='seller' THEN arum.is_actor(created_by) AND arum.permission_not_denied(tenant_id,company_id,'quote.submit')
 ELSE arum.approval_attributes(tenant_id,company_id,created_by,total_minor) END);
CREATE POLICY order_harden_insert ON arum.sales_order AS RESTRICTIVE FOR INSERT TO arum_app
 WITH CHECK (EXISTS(SELECT 1 FROM arum.quotation q WHERE q.tenant_id=sales_order.tenant_id AND q.company_id=sales_order.company_id AND q.id=sales_order.quotation_id AND arum.approval_attributes(q.tenant_id,q.company_id,q.created_by,q.total_minor)));

-- Dedicated append-only ledger. No application, governor or worker direct INSERT/UPDATE/DELETE.
CREATE TABLE arum.governance_event(
 id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
 tenant_id bigint NOT NULL,company_id bigint NOT NULL,
 actor_id bigint,subject_id bigint,db_login name NOT NULL,
 event_kind text NOT NULL CHECK(event_kind IN ('quotation.create','quotation.transition','dynamic.change','workflow.event','membership.change','restriction.change')),
 object_id bigint, model_id text, revision bigint,
 details jsonb NOT NULL CHECK(jsonb_typeof(details)='object' AND octet_length(details::text)<=8192),
 occurred_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX governance_scope_page ON arum.governance_event(tenant_id,company_id,id);
ALTER TABLE arum.governance_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.governance_event FORCE ROW LEVEL SECURITY;
REVOKE ALL ON arum.governance_event FROM PUBLIC;
GRANT SELECT ON arum.governance_event TO arum_auditor;
CREATE POLICY audit_bound_read ON arum.governance_event FOR SELECT TO arum_auditor USING(arum.governance_in_scope(tenant_id,company_id));
CREATE POLICY audit_trigger_insert ON arum.governance_event FOR INSERT TO arum_migrator WITH CHECK(true);
-- Narrow definer: trigger only, no dynamic SQL, no caller-supplied query, no public EXECUTE.
-- Table owner arum_migrator is trusted DDL operator; FORCE RLS still applies.
CREATE FUNCTION arum.capture_governance() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $$
DECLARE t bigint; c bigint; a bigint; sub bigint; obj bigint; m text; rev bigint; kind text; d jsonb;
BEGIN
 IF TG_TABLE_SCHEMA <> 'arum' THEN RAISE EXCEPTION 'invalid audit source'; END IF;
 IF TG_TABLE_NAME='quotation' THEN
  t:=NEW.tenant_id;c:=NEW.company_id;obj:=NEW.id;rev:=NEW.revision;
  IF session_user='arum_app' THEN a:=NULLIF(current_setting('arum.actor',true),'')::bigint;END IF;
  IF TG_OP='INSERT' THEN kind:='quotation.create';d:=jsonb_build_object('status',NEW.status);
  ELSE kind:='quotation.transition';d:=jsonb_build_object('from',OLD.status,'to',NEW.status);END IF;
 ELSIF TG_TABLE_NAME='dynamic_audit' THEN
  t:=NEW.tenant_id;c:=NEW.company_id;a:=NEW.actor_id;obj:=NEW.id;m:=NEW.model_id;rev:=NEW.revision;kind:='dynamic.change';d:=jsonb_build_object('event',NEW.event);
 ELSIF TG_TABLE_NAME='workflow_event' THEN
  t:=NEW.tenant_id;c:=NEW.company_id;a:=NEW.actor_id;obj:=NEW.id;m:=NEW.model_id;rev:=NEW.revision;kind:='workflow.event';d:=jsonb_build_object('actor_kind',NEW.actor_kind,'transition',NEW.transition_id,'state',NEW.to_state);
 ELSIF TG_TABLE_NAME='membership' THEN
  kind:='membership.change';
  IF TG_OP='DELETE' THEN t:=OLD.tenant_id;c:=OLD.company_id;sub:=OLD.actor_id;d:=jsonb_build_object('operation','DELETE','old_role',OLD.role,'old_active',OLD.active);
  ELSIF TG_OP='INSERT' THEN t:=NEW.tenant_id;c:=NEW.company_id;sub:=NEW.actor_id;d:=jsonb_build_object('operation','INSERT','role',NEW.role,'active',NEW.active);
  ELSE t:=NEW.tenant_id;c:=NEW.company_id;sub:=NEW.actor_id;d:=jsonb_build_object('operation','UPDATE','old_role',OLD.role,'old_active',OLD.active,'role',NEW.role,'active',NEW.active);END IF;
 ELSIF TG_TABLE_NAME='security_restriction' THEN
  t:=NEW.tenant_id;c:=NEW.company_id;sub:=NEW.actor_id;kind:='restriction.change';
  d:=jsonb_build_object('operation',TG_OP,'denied',NEW.denied,'approval_limit_minor',NEW.approval_limit_minor);
  IF TG_OP='UPDATE' THEN d:=d||jsonb_build_object('old_denied',OLD.denied,'old_approval_limit_minor',OLD.approval_limit_minor);END IF;
 ELSE RAISE EXCEPTION 'invalid audit source';END IF;
 INSERT INTO arum.governance_event(tenant_id,company_id,actor_id,subject_id,db_login,event_kind,object_id,model_id,revision,details)
 VALUES(t,c,a,sub,session_user,kind,obj,m,rev,d);
 RETURN NULL;
END $$;
REVOKE ALL ON FUNCTION arum.capture_governance() FROM PUBLIC;
CREATE TRIGGER gov_quotation AFTER INSERT OR UPDATE ON arum.quotation FOR EACH ROW EXECUTE FUNCTION arum.capture_governance();
CREATE TRIGGER gov_dynamic AFTER INSERT ON arum.dynamic_audit FOR EACH ROW EXECUTE FUNCTION arum.capture_governance();
CREATE TRIGGER gov_workflow AFTER INSERT ON arum.workflow_event FOR EACH ROW EXECUTE FUNCTION arum.capture_governance();
CREATE TRIGGER gov_membership AFTER INSERT OR UPDATE OR DELETE ON arum.membership FOR EACH ROW EXECUTE FUNCTION arum.capture_governance();
CREATE TRIGGER gov_restriction AFTER INSERT OR UPDATE ON arum.security_restriction FOR EACH ROW EXECUTE FUNCTION arum.capture_governance();
CREATE POLICY quote_harden_read ON arum.quotation AS RESTRICTIVE FOR SELECT TO arum_app
 USING(arum.permission_not_denied(tenant_id,company_id,'quote.read'));
