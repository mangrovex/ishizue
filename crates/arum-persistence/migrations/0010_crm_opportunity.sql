CREATE TABLE arum.crm_opportunity (
    tenant_id bigint NOT NULL,
    company_id bigint NOT NULL,
    id bigint NOT NULL CHECK (id BETWEEN 1 AND 9007199254740991),
    title text NOT NULL CHECK (char_length(btrim(title)) BETWEEN 1 AND 160 AND char_length(title) <= 160 AND title !~ '[[:cntrl:]]'),
    customer_id bigint NOT NULL,
    product_id bigint NOT NULL,
    customer_kind text GENERATED ALWAYS AS ('party'::text) STORED,
    product_kind text GENERATED ALWAYS AS ('product'::text) STORED,
    quantity bigint NOT NULL CHECK (quantity > 0),
    unit_price_minor bigint NOT NULL CHECK (unit_price_minor > 0),
    created_by bigint NOT NULL,
    revision bigint NOT NULL DEFAULT 0,
    quotation_id bigint CHECK (quotation_id BETWEEN 1 AND 9007199254740991),
    PRIMARY KEY (tenant_id, company_id, id),
    UNIQUE (tenant_id, company_id, quotation_id),
    FOREIGN KEY (tenant_id, company_id, created_by) REFERENCES arum.membership(tenant_id, company_id, actor_id),
    FOREIGN KEY (tenant_id, company_id, customer_kind, customer_id) REFERENCES arum.business_master(tenant_id, company_id, kind, id),
    FOREIGN KEY (tenant_id, company_id, product_kind, product_id) REFERENCES arum.business_master(tenant_id, company_id, kind, id),
    FOREIGN KEY (tenant_id, company_id, quotation_id) REFERENCES arum.quotation(tenant_id, company_id, id),
    CHECK (quantity::numeric * unit_price_minor <= 9007199254740991),
    CHECK ((quotation_id IS NULL AND revision = 0) OR (quotation_id IS NOT NULL AND revision = 1))
);

ALTER TABLE arum.crm_opportunity ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.crm_opportunity FORCE ROW LEVEL SECURITY;
REVOKE ALL ON arum.crm_opportunity FROM PUBLIC;
GRANT SELECT ON arum.crm_opportunity TO arum_app;
GRANT INSERT (tenant_id, company_id, id, title, customer_id, product_id, quantity, unit_price_minor, created_by)
    ON arum.crm_opportunity TO arum_app;
GRANT UPDATE (quotation_id, revision) ON arum.crm_opportunity TO arum_app;

CREATE POLICY crm_opportunity_read ON arum.crm_opportunity FOR SELECT TO arum_app
    USING (arum.permission_not_denied(tenant_id, company_id, 'app.read')
           AND (arum.member_role(tenant_id, company_id) <> 'seller' OR arum.is_actor(created_by)));

CREATE POLICY crm_opportunity_insert ON arum.crm_opportunity FOR INSERT TO arum_app
    WITH CHECK (arum.member_role(tenant_id, company_id) = 'seller'
                AND arum.is_actor(created_by)
                AND arum.permission_not_denied(tenant_id, company_id, 'app.read')
                AND arum.permission_not_denied(tenant_id, company_id, 'app.create'));

CREATE POLICY crm_opportunity_convert ON arum.crm_opportunity FOR UPDATE TO arum_app
    USING (arum.member_role(tenant_id, company_id) = 'seller'
           AND arum.is_actor(created_by)
           AND arum.permission_not_denied(tenant_id, company_id, 'app.read')
           AND arum.permission_not_denied(tenant_id, company_id, 'app.edit')
           AND arum.permission_not_denied(tenant_id, company_id, 'quote.create')
           AND arum.permission_not_denied(tenant_id, company_id, 'quote.read'))
    WITH CHECK (quotation_id IS NOT NULL AND revision = 1 AND EXISTS (
        SELECT 1 FROM arum.quotation q
        WHERE q.tenant_id = crm_opportunity.tenant_id AND q.company_id = crm_opportunity.company_id
          AND q.id = crm_opportunity.quotation_id AND q.created_by = crm_opportunity.created_by
          AND q.status = 'draft' AND q.total_minor = crm_opportunity.quantity::numeric * crm_opportunity.unit_price_minor
    ));

CREATE FUNCTION arum.crm_opportunity_conversion_guard() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER SET search_path = pg_catalog AS $$
BEGIN
    IF OLD.quotation_id IS NOT NULL OR NEW.revision <> OLD.revision + 1 THEN
        RAISE EXCEPTION 'invalid conversion' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END $$;
REVOKE ALL ON FUNCTION arum.crm_opportunity_conversion_guard() FROM PUBLIC;
CREATE TRIGGER crm_opportunity_conversion_guard BEFORE UPDATE ON arum.crm_opportunity
FOR EACH ROW EXECUTE FUNCTION arum.crm_opportunity_conversion_guard();

ALTER TABLE arum.governance_event DROP CONSTRAINT governance_event_event_kind_check;
ALTER TABLE arum.governance_event ADD CONSTRAINT governance_event_event_kind_check CHECK (event_kind IN (
    'quotation.create', 'quotation.transition', 'dynamic.change', 'workflow.event',
    'membership.change', 'restriction.change', 'foundation.change', 'crm.opportunity'
));

CREATE FUNCTION arum.capture_crm_opportunity() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_TABLE_SCHEMA <> 'arum' OR TG_TABLE_NAME <> 'crm_opportunity' THEN
        RAISE EXCEPTION 'invalid audit source';
    END IF;
    INSERT INTO arum.governance_event
        (tenant_id, company_id, actor_id, db_login, event_kind, object_id, model_id, revision, details)
    VALUES
        (NEW.tenant_id, NEW.company_id, NEW.created_by, session_user, 'crm.opportunity',
         NEW.id, 'opportunity', NEW.revision,
         jsonb_build_object('operation', TG_OP, 'quotation_id', NEW.quotation_id));
    RETURN NULL;
END $$;
REVOKE ALL ON FUNCTION arum.capture_crm_opportunity() FROM PUBLIC;
CREATE TRIGGER crm_opportunity_audit AFTER INSERT OR UPDATE ON arum.crm_opportunity
FOR EACH ROW EXECUTE FUNCTION arum.capture_crm_opportunity();
