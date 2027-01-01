use crate::foundation::{valid_id, MAX_SAFE_ID};
use crate::{db, Error, PgStore, Principal, Scope, UnitOfWork};
use arum_security::{allows, Permission, Role};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateOpportunity {
    pub id: i64,
    pub title: String,
    pub customer_id: i64,
    pub product_id: i64,
    pub quantity: i64,
    pub unit_price_minor: i64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConvertOpportunity {
    pub expected_revision: i64,
    pub quotation_id: i64,
}

#[derive(Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct Opportunity {
    pub id: i64,
    pub title: String,
    pub customer_id: i64,
    pub product_id: i64,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub revision: i64,
    pub quotation_id: Option<i64>,
}

#[derive(Serialize)]
pub struct OpportunityPage {
    pub items: Vec<Opportunity>,
    pub next_after: Option<i64>,
}

fn total_minor(quantity: i64, unit_price_minor: i64) -> Result<i64, Error> {
    if quantity <= 0 || unit_price_minor <= 0 {
        return Err(Error::InvalidInput);
    }
    quantity
        .checked_mul(unit_price_minor)
        .filter(|total| *total <= MAX_SAFE_ID)
        .ok_or(Error::Overflow)
}

impl UnitOfWork {
    async fn require_crm_masters(&mut self, customer: i64, product: i64) -> Result<(), Error> {
        let available: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM arum.business_master
                 WHERE tenant_id=$1 AND company_id=$2 AND kind='party' AND id=$3 AND active AND customer
             ) AND EXISTS (
                 SELECT 1 FROM arum.business_master
                 WHERE tenant_id=$1 AND company_id=$2 AND kind='product' AND id=$4 AND active
             )",
        )
        .bind(self.scope.tenant)
        .bind(self.scope.company)
        .bind(customer)
        .bind(product)
        .fetch_one(&mut *self.tx)
        .await
        .map_err(db)?;
        if available {
            Ok(())
        } else {
            Err(Error::InvalidInput)
        }
    }
}

impl PgStore {
    pub async fn crm_opportunities(
        &self,
        principal: Principal,
        scope: Scope,
        after: i64,
        limit: i64,
    ) -> Result<OpportunityPage, Error> {
        if !(0..=MAX_SAFE_ID).contains(&after) || !(1..=100).contains(&limit) {
            return Err(Error::InvalidInput);
        }
        let mut unit = UnitOfWork::begin(&self.pool, principal, scope, Permission::AppRead).await?;
        let mut items: Vec<Opportunity> = sqlx::query_as(
            "SELECT id,title,customer_id,product_id,quantity,unit_price_minor,revision,quotation_id
             FROM arum.crm_opportunity WHERE tenant_id=$1 AND company_id=$2 AND id>$3
             ORDER BY id LIMIT $4",
        )
        .bind(scope.tenant)
        .bind(scope.company)
        .bind(after)
        .bind(limit + 1)
        .fetch_all(&mut *unit.tx)
        .await
        .map_err(db)?;
        let more = items.len() > limit as usize;
        items.truncate(limit as usize);
        let next_after = if more {
            items.last().map(|item| item.id)
        } else {
            None
        };
        unit.commit().await?;
        Ok(OpportunityPage { items, next_after })
    }

    pub async fn crm_create(
        &self,
        principal: Principal,
        scope: Scope,
        input: CreateOpportunity,
    ) -> Result<Opportunity, Error> {
        let title = input.title.trim();
        if ![input.id, input.customer_id, input.product_id]
            .into_iter()
            .all(valid_id)
            || title.is_empty()
            || title.chars().count() > 160
            || title.chars().any(char::is_control)
        {
            return Err(Error::InvalidInput);
        }
        total_minor(input.quantity, input.unit_price_minor)?;
        let mut unit =
            UnitOfWork::begin(&self.pool, principal, scope, Permission::AppCreate).await?;
        if unit.role != Role::Seller || !allows(unit.role, Permission::AppRead, &unit.denied) {
            return Err(Error::Denied);
        }
        unit.require_crm_masters(input.customer_id, input.product_id)
            .await?;
        let opportunity = sqlx::query_as(
            "INSERT INTO arum.crm_opportunity
             (tenant_id,company_id,id,title,customer_id,product_id,quantity,unit_price_minor,created_by)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
             RETURNING id,title,customer_id,product_id,quantity,unit_price_minor,revision,quotation_id",
        )
        .bind(scope.tenant)
        .bind(scope.company)
        .bind(input.id)
        .bind(title)
        .bind(input.customer_id)
        .bind(input.product_id)
        .bind(input.quantity)
        .bind(input.unit_price_minor)
        .bind(unit.actor)
        .fetch_one(&mut *unit.tx)
        .await
        .map_err(db)?;
        unit.commit().await?;
        Ok(opportunity)
    }

    pub async fn crm_convert(
        &self,
        principal: Principal,
        scope: Scope,
        id: i64,
        input: ConvertOpportunity,
    ) -> Result<Opportunity, Error> {
        if !valid_id(id)
            || !valid_id(input.quotation_id)
            || !(0..=MAX_SAFE_ID).contains(&input.expected_revision)
        {
            return Err(Error::InvalidInput);
        }
        let mut unit =
            UnitOfWork::begin(&self.pool, principal, scope, Permission::QuoteCreate).await?;
        for permission in [
            Permission::AppRead,
            Permission::AppEdit,
            Permission::QuoteRead,
        ] {
            if !allows(unit.role, permission, &unit.denied) {
                return Err(Error::Denied);
            }
        }
        let mut opportunity: Opportunity = sqlx::query_as(
            "SELECT id,title,customer_id,product_id,quantity,unit_price_minor,revision,quotation_id
             FROM arum.crm_opportunity WHERE tenant_id=$1 AND company_id=$2 AND id=$3
             AND created_by=$4 FOR UPDATE",
        )
        .bind(scope.tenant)
        .bind(scope.company)
        .bind(id)
        .bind(unit.actor)
        .fetch_optional(&mut *unit.tx)
        .await
        .map_err(db)?
        .ok_or(Error::NotFound)?;
        if let Some(quotation_id) = opportunity.quotation_id {
            if quotation_id != input.quotation_id
                || input.expected_revision != opportunity.revision - 1
            {
                return Err(Error::Conflict);
            }
        } else {
            if input.expected_revision != opportunity.revision {
                return Err(Error::Conflict);
            }
            unit.require_crm_masters(opportunity.customer_id, opportunity.product_id)
                .await?;
            let total = total_minor(opportunity.quantity, opportunity.unit_price_minor)?;
            let quote = unit.insert_quotation(input.quotation_id, total).await?;
            opportunity.revision = sqlx::query_scalar(
                "UPDATE arum.crm_opportunity SET quotation_id=$4, revision=revision+1
                 WHERE tenant_id=$1 AND company_id=$2 AND id=$3 AND revision=$5 AND quotation_id IS NULL
                 RETURNING revision",
            )
            .bind(scope.tenant)
            .bind(scope.company)
            .bind(id)
            .bind(quote.id)
            .bind(input.expected_revision)
            .fetch_optional(&mut *unit.tx)
            .await
            .map_err(db)?
            .ok_or(Error::Conflict)?;
            opportunity.quotation_id = Some(quote.id);
        }
        unit.commit().await?;
        Ok(opportunity)
    }
}
