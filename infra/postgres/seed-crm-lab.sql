-- Synthetic records for a freshly provisioned disposable laboratory.
INSERT INTO arum.business_master (tenant_id,company_id,kind,id,code,name,country,customer) VALUES
  (1,1,'party',11,'P11','Synthetic customer','EC',true),
  (1,2,'party',21,'P21','Synthetic customer','EC',true);
INSERT INTO arum.business_master (tenant_id,company_id,kind,id,code,name,country,customer,active) VALUES
  (1,1,'party',15,'P15','Archived synthetic customer','EC',true,false);
INSERT INTO arum.business_master (tenant_id,company_id,kind,id,code,name) VALUES
  (1,1,'category',12,'C12','Synthetic category'), (1,1,'unit',14,'U14','Synthetic unit'),
  (1,2,'category',22,'C22','Synthetic category'), (1,2,'unit',24,'U24','Synthetic unit');
INSERT INTO arum.business_master (tenant_id,company_id,kind,id,code,name,category_id,unit_id) VALUES
  (1,1,'product',13,'PR13','Synthetic product',12,14),
  (1,2,'product',23,'PR23','Synthetic product',22,24);
