-- Disposable lab only: same company, separate principals.
INSERT INTO arum.governance_scope VALUES ('arum_governor',1,1),('arum_auditor',1,1) ON CONFLICT DO NOTHING;
-- Additional seller exclusively for negative ownership tests.
INSERT INTO arum.membership(tenant_id,company_id,actor_id,role,active) VALUES(1,1,9,'seller',true) ON CONFLICT DO NOTHING;
INSERT INTO arum.membership(tenant_id,company_id,actor_id,role,active) VALUES(1,1,10,'supervisor',true) ON CONFLICT DO NOTHING;
