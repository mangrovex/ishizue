use arum_persistence::{
    crm::{ConvertOpportunity, CreateOpportunity},
    Error, LabActor, PgStore, Scope,
};

const LOCAL: Scope = Scope {
    tenant: 1,
    company: 1,
};
const COMPANY: Scope = Scope {
    tenant: 1,
    company: 2,
};
const TENANT: Scope = Scope {
    tenant: 2,
    company: 1,
};

fn opportunity(id: i64, customer_id: i64, product_id: i64) -> CreateOpportunity {
    CreateOpportunity {
        id,
        title: "Oportunidad sintética".into(),
        customer_id,
        product_id,
        quantity: 2,
        unit_price_minor: 1025,
    }
}

fn convert(quotation_id: i64) -> ConvertOpportunity {
    ConvertOpportunity {
        quotation_id,
        expected_revision: 0,
    }
}

#[tokio::test]
#[ignore = "requires new PostgreSQL laboratory and synthetic CRM fixtures"]
async fn opportunity_isolation_and_atomic_conversion() {
    let store = PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(), 2)
        .await
        .unwrap();
    let seller = || LabActor::Seller.into();
    let other_seller = || LabActor::GovernanceSeller.into();
    let governor = sqlx::PgPool::connect(&std::env::var("ARUM_GOVERNOR_URL").unwrap())
        .await
        .unwrap();
    let auditor = sqlx::PgPool::connect(&std::env::var("ARUM_AUDITOR_URL").unwrap())
        .await
        .unwrap();

    assert_eq!(
        store
            .crm_create(seller(), LOCAL, opportunity(1, 21, 13))
            .await,
        Err(Error::InvalidInput)
    );
    assert_eq!(
        store
            .crm_create(seller(), LOCAL, opportunity(1, 11, 23))
            .await,
        Err(Error::InvalidInput)
    );
    assert_eq!(
        store
            .crm_create(seller(), LOCAL, opportunity(1, 15, 13))
            .await,
        Err(Error::InvalidInput)
    );
    assert_eq!(
        store
            .crm_create(LabActor::Supervisor.into(), LOCAL, opportunity(1, 11, 13))
            .await,
        Err(Error::Denied)
    );
    let created = store
        .crm_create(seller(), LOCAL, opportunity(1, 11, 13))
        .await
        .unwrap();
    assert_eq!(created.revision, 0);
    assert_eq!(created.quotation_id, None);

    assert!(store
        .crm_opportunities(other_seller(), LOCAL, 0, 10)
        .await
        .unwrap()
        .items
        .is_empty());
    assert_eq!(
        store
            .crm_convert(other_seller(), LOCAL, 1, convert(101))
            .await,
        Err(Error::NotFound)
    );
    assert!(store
        .crm_opportunities(LabActor::OtherCompany.into(), COMPANY, 0, 10)
        .await
        .unwrap()
        .items
        .is_empty());
    assert!(store
        .crm_opportunities(LabActor::OtherTenant.into(), TENANT, 0, 10)
        .await
        .unwrap()
        .items
        .is_empty());
    for foreign in [COMPANY, TENANT] {
        assert_eq!(
            store.crm_convert(seller(), foreign, 1, convert(101)).await,
            Err(Error::Denied)
        );
    }

    store
        .create(LabActor::Seller, LOCAL, 100, 1, 100)
        .await
        .unwrap();
    assert_eq!(
        store.crm_convert(seller(), LOCAL, 1, convert(100)).await,
        Err(Error::Conflict)
    );
    assert_eq!(
        store
            .crm_opportunities(seller(), LOCAL, 0, 10)
            .await
            .unwrap()
            .items[0]
            .revision,
        0
    );
    assert_eq!(
        store
            .read(LabActor::Seller, LOCAL, 100)
            .await
            .unwrap()
            .total_minor,
        100
    );

    let (a, b) = tokio::join!(
        store.crm_convert(seller(), LOCAL, 1, convert(101)),
        store.crm_convert(seller(), LOCAL, 1, convert(101)),
    );
    let converted = a.unwrap();
    assert_eq!(converted, b.unwrap());
    assert_eq!(converted.quotation_id, Some(101));
    assert_eq!(converted.revision, 1);
    assert_eq!(
        store.crm_convert(seller(), LOCAL, 1, convert(102)).await,
        Err(Error::Conflict)
    );
    assert_eq!(
        store.read(LabActor::Seller, LOCAL, 102).await,
        Err(Error::NotFound)
    );

    let quote = store.read(LabActor::Seller, LOCAL, 101).await.unwrap();
    assert_eq!(quote.total_minor, 2050);
    assert_eq!(quote.status, "draft");
    let pending = store
        .submit(LabActor::Seller, LOCAL, quote.id, quote.revision)
        .await
        .unwrap();
    let order = store
        .approve(
            LabActor::Supervisor,
            LOCAL,
            pending.id,
            pending.revision,
            "crm-fixture",
        )
        .await
        .unwrap();
    assert_eq!(
        store
            .approve(
                LabActor::Supervisor,
                LOCAL,
                pending.id,
                pending.revision,
                "crm-fixture"
            )
            .await
            .unwrap(),
        order
    );
    assert_eq!(
        store
            .counts(LabActor::Supervisor, LOCAL, order.id)
            .await
            .unwrap(),
        (1, 1, 1)
    );
    assert_eq!(
        store
            .crm_convert(seller(), LOCAL, 1, convert(101))
            .await
            .unwrap(),
        converted
    );

    sqlx::query("INSERT INTO arum.security_restriction(tenant_id,company_id,actor_id,denied) VALUES (1,1,1,ARRAY['app.edit'])")
        .execute(&governor).await.unwrap();
    assert_eq!(
        store.crm_convert(seller(), LOCAL, 1, convert(101)).await,
        Err(Error::Denied)
    );

    let crm_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM arum.governance_event WHERE tenant_id=1 AND company_id=1
         AND event_kind='crm.opportunity' AND object_id=1 AND revision=1
         AND details->>'quotation_id'='101'",
    )
    .fetch_one(&auditor)
    .await
    .unwrap();
    assert_eq!(crm_events, 1);
    let quote_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM arum.governance_event WHERE tenant_id=1 AND company_id=1
         AND event_kind='quotation.create' AND object_id=101",
    )
    .fetch_one(&auditor)
    .await
    .unwrap();
    assert_eq!(quote_events, 1);

    sqlx::query("UPDATE arum.security_restriction SET denied=ARRAY[]::text[] WHERE tenant_id=1 AND company_id=1 AND actor_id=1")
        .execute(&governor).await.unwrap();

    let app = sqlx::PgPool::connect(&std::env::var("ARUM_APP_URL").unwrap())
        .await
        .unwrap();
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM arum.crm_opportunity")
        .fetch_one(&app)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
