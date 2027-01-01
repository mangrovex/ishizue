use arum_persistence::{PgStore,Principal,LabActor,Scope,Error};
use serde_json::json;
#[tokio::test]
#[ignore="run only after workflow installed; scripts/verify-1g.sh --backend"]
async fn workflow_atomic_approval_and_bypass(){
 let s=PgStore::connect(&std::env::var("ARUM_APP_URL").unwrap(),2).await.unwrap();
 let scope=Scope{tenant:1,company:1};let other=Scope{tenant:2,company:1};let model="operations.request";
 let seller=||Principal::Lab(LabActor::Seller);let reviewer=||Principal::Lab(LabActor::Supervisor);let approver=||Principal::Lab(LabActor::WorkflowSupervisor);
 let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
 s.dynamic_create(seller(),scope,model,id,serde_json::from_value(json!({"title":"Workflow","units":2,"cost_minor":100})).unwrap()).await.unwrap();
 assert_eq!(s.dynamic_action(reviewer(),scope,model,id,0,"confirm").await,Err(Error::Denied));
 let start=s.workflow_start(seller(),scope,model,id,0).await.unwrap();assert_eq!(start["state"],"review");assert_eq!(start["revision"],0);
 assert_eq!(s.workflow_read(seller(),other,model,id).await,Err(Error::Denied));
 assert_eq!(s.dynamic_edit(seller(),scope,model,id,1,serde_json::from_value(json!({"units":3})).unwrap()).await,Err(Error::Denied));
 let r=s.workflow_step(reviewer(),scope,model,id,0,"review_ok").await.unwrap();assert_eq!(r["state"],"approval");
 assert_eq!(s.workflow_step(reviewer(),scope,model,id,1,"approve").await,Err(Error::Denied));
 assert_eq!(s.workflow_step(approver(),scope,model,id,1,"escalate").await,Err(Error::Conflict));
 let (a,b)=tokio::join!(s.workflow_step(approver(),scope,model,id,1,"approve"),s.workflow_step(approver(),scope,model,id,1,"approve"));
 assert!(a.is_ok()^b.is_ok());let finished=a.or(b).unwrap();assert_eq!(finished["state"],"approved");
 let record=s.dynamic_read(seller(),scope,model,id).await.unwrap();assert_eq!(record["data"]["confirmed"],true);assert_eq!(record["revision"],3);
 assert!(s.workflow_step(approver(),scope,model,id,1,"approve").await.is_err());
 let pool=sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&std::env::var("ARUM_APP_URL").unwrap()).await.unwrap();
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.workflow_event").fetch_one(&pool).await.unwrap();assert_eq!(n,0);
 let mut tx=pool.begin().await.unwrap();
 sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','2',true)").execute(&mut *tx).await.unwrap();
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM arum.workflow_event WHERE model_id=$1 AND id=$2").bind(model).bind(id).fetch_one(&mut *tx).await.unwrap();assert_eq!(n,3);
 tx.rollback().await.unwrap();
}

#[tokio::test]
#[ignore = "requires fresh PostgreSQL lab with application, workflow and governance fixtures"]
async fn inbox_filters_before_paging_and_enforces_current_scope() {
    let app_url = std::env::var("ARUM_APP_URL").unwrap();
    let store = PgStore::connect(&app_url, 2).await.unwrap();
    let pool = sqlx::postgres::PgPoolOptions::new().connect(&app_url).await.unwrap();
    let governor = sqlx::postgres::PgPoolOptions::new()
        .connect(&std::env::var("ARUM_GOVERNOR_URL").unwrap())
        .await
        .unwrap();
    let scope = Scope { tenant: 1, company: 1 };
    let other_company = Scope { tenant: 1, company: 2 };
    let other_tenant = Scope { tenant: 2, company: 1 };
    let model = "operations.request";
    let actor = |role| Principal::Lab(role);
    let supervisor = || actor(LabActor::Supervisor);
    let restricted = || actor(LabActor::GovernanceSupervisor);
    let id = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros() as i64;
    for record in id..=id + 1 {
        let input = serde_json::from_value(json!({"title":"Inbox fixture","units":2,"cost_minor":100})).unwrap();
        store.dynamic_create(actor(LabActor::Seller), scope, model, record, input).await.unwrap();
        store.workflow_start(actor(LabActor::Seller), scope, model, record, 0).await.unwrap();
    }
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('arum.tenant','1',true),set_config('arum.company','1',true),set_config('arum.actor','2',true)")
        .execute(&mut *tx).await.unwrap();
    let changed = sqlx::query(
        "UPDATE arum.workflow_instance SET due_epoch=1 WHERE tenant_id=1 AND company_id=1 AND model_id=$1 AND id=$2",
    )
    .bind(model).bind(id + 1).execute(&mut *tx).await.unwrap();
    assert_eq!(changed.rows_affected(), 1);
    tx.commit().await.unwrap();

    let first = store.workflow_inbox(supervisor(), scope, model, id - 1, 1, false).await.unwrap();
    assert_eq!(first["items"][0]["id"], id);
    assert_eq!(first["next_after"], id);
    let overdue = store.workflow_inbox(supervisor(), scope, model, id - 1, 1, true).await.unwrap();
    assert_eq!(overdue["items"][0]["id"], id + 1);
    assert_eq!(overdue["items"][0]["overdue"], true);
    assert!(overdue["next_after"].is_null());
    assert_eq!(store.workflow_inbox(actor(LabActor::Viewer), scope, model, id - 1, 2, false).await.unwrap()["items"], json!([]));
    for foreign in [other_company, other_tenant] {
        assert_eq!(store.workflow_inbox(supervisor(), foreign, model, 0, 1, true).await, Err(Error::Denied));
        assert_eq!(store.workflow_read(supervisor(), foreign, model, id).await, Err(Error::Denied));
    }
    let local = store.workflow_inbox(actor(LabActor::OtherCompany), other_company, model, 0, 1, false).await.unwrap();
    assert_eq!(local["items"], json!([]));

    let visible = store.workflow_inbox(restricted(), scope, model, id - 1, 2, true).await.unwrap();
    assert_eq!(visible["items"][0]["id"], id + 1);
    let previous_denials: Option<Vec<String>> = sqlx::query_scalar(
        "SELECT denied FROM arum.security_restriction WHERE tenant_id=1 AND company_id=1 AND actor_id=10",
    )
    .fetch_optional(&governor)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO arum.security_restriction(tenant_id,company_id,actor_id,denied)
         VALUES(1,1,10,ARRAY['flow.read','flow.step','app.read'])
         ON CONFLICT (tenant_id,company_id,actor_id) DO UPDATE SET denied=EXCLUDED.denied",
    )
    .execute(&governor)
    .await
    .unwrap();
    assert_eq!(store.workflow_inbox(restricted(), scope, model, 0, 1, true).await, Err(Error::Denied));
    assert_eq!(store.workflow_read(restricted(), scope, model, id + 1).await, Err(Error::Denied));
    assert_eq!(store.dynamic_read(restricted(), scope, model, id + 1).await, Err(Error::Denied));
    assert_eq!(store.workflow_step(restricted(), scope, model, id + 1, 0, "review_ok").await, Err(Error::Denied));
    assert_eq!(store.workflow_read(supervisor(), scope, model, id + 1).await.unwrap()["revision"], 0);
    sqlx::query("UPDATE arum.security_restriction SET denied=$1 WHERE tenant_id=1 AND company_id=1 AND actor_id=10")
        .bind(previous_denials.unwrap_or_default())
        .execute(&governor)
        .await
        .unwrap();
}
