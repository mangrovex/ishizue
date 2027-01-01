-- Explicit synthetic membership for a distinct second supervisor. No IdP credentials.
INSERT INTO arum.membership(tenant_id,company_id,actor_id,role,active) VALUES(1,1,8,'supervisor',true) ON CONFLICT DO NOTHING;
