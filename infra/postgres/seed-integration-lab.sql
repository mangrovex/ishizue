-- LAB ONLY, postgres operator. A worker login is bound to exactly one scope.
INSERT INTO arum.integration_scope(login_role,tenant_id,company_id) VALUES ('arum_worker',1,1)
ON CONFLICT DO NOTHING;
