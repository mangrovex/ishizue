-- 2A: additive scoped master data. Existing tenant/company provisioning is unchanged.
-- Public reference only, immutable to runtime. Pilot profiles, not tax/legal data.
CREATE TABLE arum.country_profile (
 country text PRIMARY KEY CHECK(country ~ '^[A-Z]{2}$'),
 name text NOT NULL, currency text NOT NULL CHECK(currency ~ '^[A-Z]{3}$'),
 locale text NOT NULL, profile_version integer NOT NULL CHECK(profile_version>0)
);
INSERT INTO arum.country_profile VALUES
 ('EC','Ecuador','USD','es-EC',1),('US','United States','USD','en-US',1);
REVOKE ALL ON arum.country_profile FROM PUBLIC;
GRANT SELECT ON arum.country_profile TO arum_app;
CREATE TABLE arum.business_master (
 tenant_id bigint NOT NULL, company_id bigint NOT NULL,
 kind text NOT NULL CHECK(kind IN ('company','branch','party','category','unit','product')),
 id bigint NOT NULL CHECK(id BETWEEN 1 AND 9007199254740991),
 code text NOT NULL CHECK(code ~ '^[A-Z0-9_.-]{1,40}$'),
 name text NOT NULL CHECK(length(btrim(name)) BETWEEN 1 AND 160 AND length(name)<=160 AND name !~ '[[:cntrl:]]'),
 active boolean NOT NULL DEFAULT true,
 country text REFERENCES arum.country_profile(country),
 customer boolean NOT NULL DEFAULT false, supplier boolean NOT NULL DEFAULT false,
 category_id bigint, unit_id bigint,
 category_kind text GENERATED ALWAYS AS ('category'::text) STORED,
 unit_kind text GENERATED ALWAYS AS ('unit'::text) STORED,
 revision bigint NOT NULL DEFAULT 0 CHECK(revision BETWEEN 0 AND 9007199254740991),
 PRIMARY KEY(tenant_id,company_id,kind,id),
 UNIQUE(tenant_id,company_id,kind,code),
 FOREIGN KEY(tenant_id,company_id) REFERENCES arum.company(tenant_id,id),
 FOREIGN KEY(tenant_id,company_id,category_kind,category_id) REFERENCES arum.business_master(tenant_id,company_id,kind,id),
 FOREIGN KEY(tenant_id,company_id,unit_kind,unit_id) REFERENCES arum.business_master(tenant_id,company_id,kind,id),
 CHECK(kind<>'company' OR id=company_id),
 CHECK(
 (kind IN ('company','branch') AND country IS NOT NULL AND NOT customer AND NOT supplier AND category_id IS NULL AND unit_id IS NULL)
 OR (kind='party' AND country IS NOT NULL AND (customer OR supplier) AND category_id IS NULL AND unit_id IS NULL)
 OR (kind IN ('category','unit') AND country IS NULL AND NOT customer AND NOT supplier AND category_id IS NULL AND unit_id IS NULL)
 OR (kind='product' AND country IS NULL AND NOT customer AND NOT supplier AND category_id IS NOT NULL AND unit_id IS NOT NULL)
 )
);
ALTER TABLE arum.business_master ENABLE ROW LEVEL SECURITY;
ALTER TABLE arum.business_master FORCE ROW LEVEL SECURITY;
REVOKE ALL ON arum.business_master FROM PUBLIC;
GRANT SELECT,INSERT ON arum.business_master TO arum_app;
GRANT UPDATE(code,name,active,country,customer,supplier,category_id,unit_id,revision) ON arum.business_master TO arum_app;
CREATE POLICY foundation_read ON arum.business_master FOR SELECT TO arum_app
 USING(arum.permission_not_denied(tenant_id,company_id,'app.read'));
CREATE POLICY foundation_insert ON arum.business_master FOR INSERT TO arum_app
 WITH CHECK(arum.permission_not_denied(tenant_id,company_id,'app.read') AND arum.permission_not_denied(tenant_id,company_id,'app.create')
 AND arum.member_role(tenant_id,company_id)='supervisor' AND revision=0);
CREATE POLICY foundation_update ON arum.business_master FOR UPDATE TO arum_app
 USING(arum.permission_not_denied(tenant_id,company_id,'app.read') AND arum.permission_not_denied(tenant_id,company_id,'app.edit') AND arum.member_role(tenant_id,company_id)='supervisor')
 WITH CHECK(arum.permission_not_denied(tenant_id,company_id,'app.read') AND arum.permission_not_denied(tenant_id,company_id,'app.edit') AND arum.member_role(tenant_id,company_id)='supervisor');
-- Revision fences even for direct trusted app SQL; archived references stay valid.
CREATE FUNCTION arum.foundation_revision() RETURNS trigger LANGUAGE plpgsql SECURITY INVOKER SET search_path=pg_catalog AS $$
BEGIN
 IF NEW.revision <> OLD.revision+1 THEN RAISE EXCEPTION 'invalid revision' USING ERRCODE='23514'; END IF;
 RETURN NEW;
END $$;
REVOKE ALL ON FUNCTION arum.foundation_revision() FROM PUBLIC;
CREATE TRIGGER foundation_revision BEFORE UPDATE ON arum.business_master FOR EACH ROW EXECUTE FUNCTION arum.foundation_revision();
-- Extend the established append-only ledger; no business names or contact data recorded.
ALTER TABLE arum.governance_event DROP CONSTRAINT governance_event_event_kind_check;
ALTER TABLE arum.governance_event ADD CONSTRAINT governance_event_event_kind_check CHECK(event_kind IN
 ('quotation.create','quotation.transition','dynamic.change','workflow.event','membership.change','restriction.change','foundation.change'));
CREATE FUNCTION arum.capture_foundation() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $$
BEGIN
 IF TG_TABLE_SCHEMA<>'arum' OR TG_TABLE_NAME<>'business_master' THEN RAISE EXCEPTION 'invalid audit source'; END IF;
 INSERT INTO arum.governance_event(tenant_id,company_id,actor_id,db_login,event_kind,object_id,model_id,revision,details)
 VALUES(NEW.tenant_id,NEW.company_id,NULLIF(current_setting('arum.actor',true),'')::bigint,session_user,'foundation.change',NEW.id,NEW.kind,NEW.revision,jsonb_build_object('operation',TG_OP,'active',NEW.active));
 RETURN NULL;
END $$;
REVOKE ALL ON FUNCTION arum.capture_foundation() FROM PUBLIC;
CREATE TRIGGER foundation_audit AFTER INSERT OR UPDATE ON arum.business_master FOR EACH ROW EXECUTE FUNCTION arum.capture_foundation();
