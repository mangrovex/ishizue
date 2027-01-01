CREATE SCHEMA arum;
REVOKE ALL ON SCHEMA arum FROM PUBLIC;
GRANT USAGE ON SCHEMA arum TO arum_app;

CREATE TABLE arum.tenant (
    id bigint PRIMARY KEY CHECK (id > 0)
);
CREATE TABLE arum.company (
    tenant_id bigint NOT NULL REFERENCES arum.tenant(id),
    id bigint NOT NULL CHECK (id > 0),
    PRIMARY KEY (tenant_id, id)
);
CREATE TABLE arum.membership (
    tenant_id bigint NOT NULL,
    company_id bigint NOT NULL,
    actor_id bigint NOT NULL CHECK (actor_id > 0),
    role text NOT NULL CHECK (role IN ('seller','supervisor','viewer')),
    active boolean NOT NULL DEFAULT true,
    PRIMARY KEY (tenant_id, company_id, actor_id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES arum.company(tenant_id,id)
);
CREATE TABLE arum.quotation (
    tenant_id bigint NOT NULL,
    company_id bigint NOT NULL,
    id bigint NOT NULL CHECK (id > 0),
    status text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','pending','approved')),
    total_minor bigint NOT NULL CHECK (total_minor > 0),
    currency text NOT NULL DEFAULT 'USD' CHECK (currency = 'USD'),
    revision bigint NOT NULL DEFAULT 0 CHECK (revision >= 0),
    created_by bigint NOT NULL,
    PRIMARY KEY (tenant_id,company_id,id),
    FOREIGN KEY (tenant_id,company_id,created_by) REFERENCES arum.membership(tenant_id,company_id,actor_id)
);
CREATE TABLE arum.sales_order (
    tenant_id bigint NOT NULL,
    company_id bigint NOT NULL,
    id bigint NOT NULL CHECK (id > 0),
    quotation_id bigint NOT NULL,
    total_minor bigint NOT NULL CHECK (total_minor > 0),
    currency text NOT NULL DEFAULT 'USD' CHECK (currency = 'USD'),
    PRIMARY KEY (tenant_id,company_id,id),
    UNIQUE (tenant_id,company_id,quotation_id),
    FOREIGN KEY (tenant_id,company_id,quotation_id) REFERENCES arum.quotation(tenant_id,company_id,id)
);
CREATE TABLE arum.audit_event (
    tenant_id bigint NOT NULL,
    company_id bigint NOT NULL,
    order_id bigint NOT NULL,
    actor_id bigint NOT NULL,
    action text NOT NULL CHECK (action = 'quotation.approve'),
    occurred_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (tenant_id,company_id,order_id,action),
    FOREIGN KEY (tenant_id,company_id,order_id) REFERENCES arum.sales_order(tenant_id,company_id,id),
    FOREIGN KEY (tenant_id,company_id,actor_id) REFERENCES arum.membership(tenant_id,company_id,actor_id)
);
CREATE TABLE arum.outbox_event (
    tenant_id bigint NOT NULL,
    company_id bigint NOT NULL,
    order_id bigint NOT NULL,
    event_type text NOT NULL CHECK (event_type = 'sales.order.created.v1'),
    occurred_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (tenant_id,company_id,order_id,event_type),
    FOREIGN KEY (tenant_id,company_id,order_id) REFERENCES arum.sales_order(tenant_id,company_id,id)
);
CREATE TABLE arum.idempotency (
    tenant_id bigint NOT NULL,
    company_id bigint NOT NULL,
    actor_id bigint NOT NULL,
    request_key text NOT NULL CHECK (length(request_key) BETWEEN 1 AND 128),
    quotation_id bigint NOT NULL,
    expected_revision bigint NOT NULL CHECK (expected_revision >= 0),
    order_id bigint NOT NULL,
    PRIMARY KEY (tenant_id,company_id,actor_id,request_key),
    FOREIGN KEY (tenant_id,company_id,actor_id) REFERENCES arum.membership(tenant_id,company_id,actor_id),
    FOREIGN KEY (tenant_id,company_id,quotation_id) REFERENCES arum.quotation(tenant_id,company_id,id),
    FOREIGN KEY (tenant_id,company_id,order_id) REFERENCES arum.sales_order(tenant_id,company_id,id)
);
-- Tenant/company catalog only used by privileged provisioning, no runtime grant.
REVOKE ALL ON ALL TABLES IN SCHEMA arum FROM PUBLIC;
GRANT SELECT ON arum.membership TO arum_app;
GRANT SELECT, INSERT ON arum.quotation TO arum_app;
GRANT UPDATE (status,revision) ON arum.quotation TO arum_app;
GRANT SELECT, INSERT ON arum.sales_order, arum.audit_event, arum.outbox_event, arum.idempotency TO arum_app;
