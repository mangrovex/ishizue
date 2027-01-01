-- Synthetic tenant-scoped administrators; run only as local lab administrator.
INSERT INTO arum.metadata_admin (tenant_id,actor_id,active) VALUES (1,101,true),(2,102,true),(1,103,false)
ON CONFLICT DO NOTHING;
