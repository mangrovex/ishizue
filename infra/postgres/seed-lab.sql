-- LAB ONLY: privileged provisioning, never included in migrations.
INSERT INTO arum.tenant VALUES (1),(2) ON CONFLICT DO NOTHING;
INSERT INTO arum.company VALUES (1,1),(1,2),(2,1),(2,2) ON CONFLICT DO NOTHING;
INSERT INTO arum.membership (tenant_id,company_id,actor_id,role,active) VALUES
(1,1,1,'seller',true),(1,1,2,'supervisor',true),(1,2,3,'supervisor',true),
(2,1,4,'supervisor',true),(1,1,5,'viewer',true),(2,1,6,'seller',true),
(1,1,7,'supervisor',false)
ON CONFLICT DO NOTHING;
