-- ONLY isolated synthetic integration tests; .invalid issuer cannot be discovered.
INSERT INTO arum.oidc_identity(tenant_id,issuer,subject,actor_id,active) VALUES
(1,'https://issuer.invalid','seller',1,true),
(1,'https://issuer.invalid','supervisor',2,true),
(1,'https://issuer.invalid','viewer',5,true),
(1,'https://issuer.invalid','inactive',7,false),
(2,'https://issuer.invalid','other-tenant',4,true)
ON CONFLICT DO NOTHING;
