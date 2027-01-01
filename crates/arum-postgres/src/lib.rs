//! PostgreSQL-only SQLx surface for Arumbral, including paths used by SQLx macros.

#![forbid(unsafe_code)]

pub use sqlx_core::{
    column::ColumnIndex,
    decode,
    error::{Error, Result},
    from_row::FromRow,
    migrate,
    query::query,
    query_as::query_as,
    query_scalar::query_scalar,
    row::Row,
    transaction::Transaction,
    types,
};
pub use sqlx_macros::{migrate, FromRow};
pub use sqlx_postgres::{self as postgres, PgPool, Postgres};
