-- Transaction-local settings are set ONLY by trusted backend after identity verification.
-- Settings are not credentials: any holder of the app DB credential can set them.
CREATE FUNCTION arum.in_scope(t bigint,c bigint) RETURNS boolean
LANGUAGE sql STABLE SECURITY INVOKER SET search_path = pg_catalog
AS $$ SELECT COALESCE(t::text = NULLIF(current_setting('arum.tenant',true),'')
 AND c::text = NULLIF(current_setting('arum.company',true),''),false) $$;
CREATE FUNCTION arum.is_actor(a bigint) RETURNS boolean
LANGUAGE sql STABLE SECURITY INVOKER SET search_path = pg_catalog
AS $$ SELECT COALESCE(a::text = NULLIF(current_setting('arum.actor',true),''),false) $$;

ALTER TABLE arum.membership ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.membership FORCE ROW LEVEL SECURITY;
CREATE POLICY membership_self ON arum.membership FOR SELECT TO arum_app
USING (arum.in_scope(tenant_id,company_id) AND arum.is_actor(actor_id) AND active);

-- No SECURITY DEFINER; membership visibility is itself restricted.
CREATE FUNCTION arum.member_role(t bigint,c bigint) RETURNS text
LANGUAGE sql STABLE SECURITY INVOKER SET search_path = pg_catalog, arum
AS $$ SELECT m.role FROM arum.membership m
WHERE m.tenant_id=t AND m.company_id=c AND arum.is_actor(m.actor_id) AND m.active $$;
REVOKE ALL ON FUNCTION arum.in_scope(bigint,bigint), arum.is_actor(bigint), arum.member_role(bigint,bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION arum.in_scope(bigint,bigint), arum.is_actor(bigint), arum.member_role(bigint,bigint) TO arum_app;

ALTER TABLE arum.quotation ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.quotation FORCE ROW LEVEL SECURITY;
CREATE POLICY quote_read ON arum.quotation FOR SELECT TO arum_app
USING (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IS NOT NULL);
CREATE POLICY quote_insert ON arum.quotation FOR INSERT TO arum_app
WITH CHECK (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id)='seller'
 AND arum.is_actor(created_by) AND status='draft' AND revision=0);
CREATE POLICY quote_update ON arum.quotation FOR UPDATE TO arum_app
USING (arum.in_scope(tenant_id,company_id) AND ((arum.member_role(tenant_id,company_id)='seller' AND status='draft')
 OR (arum.member_role(tenant_id,company_id)='supervisor' AND status='pending')))
WITH CHECK (arum.in_scope(tenant_id,company_id) AND ((arum.member_role(tenant_id,company_id)='seller' AND status='pending')
 OR (arum.member_role(tenant_id,company_id)='supervisor' AND status='approved')));

ALTER TABLE arum.sales_order ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.sales_order FORCE ROW LEVEL SECURITY;
CREATE POLICY order_read ON arum.sales_order FOR SELECT TO arum_app
USING (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id) IS NOT NULL);
CREATE POLICY order_insert ON arum.sales_order FOR INSERT TO arum_app
WITH CHECK (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id)='supervisor'
 AND EXISTS (SELECT 1 FROM arum.quotation q WHERE q.tenant_id=sales_order.tenant_id
 AND q.company_id=sales_order.company_id AND q.id=sales_order.quotation_id AND q.status='approved'
 AND q.total_minor=sales_order.total_minor AND q.currency=sales_order.currency));

ALTER TABLE arum.audit_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.audit_event FORCE ROW LEVEL SECURITY;
CREATE POLICY audit_read ON arum.audit_event FOR SELECT TO arum_app
USING (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id)='supervisor');
CREATE POLICY audit_insert ON arum.audit_event FOR INSERT TO arum_app
WITH CHECK (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id)='supervisor' AND arum.is_actor(actor_id));

ALTER TABLE arum.outbox_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.outbox_event FORCE ROW LEVEL SECURITY;
CREATE POLICY outbox_read ON arum.outbox_event FOR SELECT TO arum_app
USING (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id)='supervisor');
CREATE POLICY outbox_insert ON arum.outbox_event FOR INSERT TO arum_app
WITH CHECK (arum.in_scope(tenant_id,company_id) AND arum.member_role(tenant_id,company_id)='supervisor');

ALTER TABLE arum.idempotency ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.idempotency FORCE ROW LEVEL SECURITY;
CREATE POLICY replay_read ON arum.idempotency FOR SELECT TO arum_app
USING (arum.in_scope(tenant_id,company_id) AND arum.is_actor(actor_id) AND arum.member_role(tenant_id,company_id)='supervisor');
CREATE POLICY replay_insert ON arum.idempotency FOR INSERT TO arum_app
WITH CHECK (arum.in_scope(tenant_id,company_id) AND arum.is_actor(actor_id) AND arum.member_role(tenant_id,company_id)='supervisor');
