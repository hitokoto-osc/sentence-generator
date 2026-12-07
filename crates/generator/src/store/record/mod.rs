pub mod legacy;

use sea_orm::{
    DbBackend, FromQueryResult,
    sea_query::{Alias, Expr, Query, SelectStatement},
};

/// A database row and the projection necessary to decode it across supported engines.
pub trait Record: FromQueryResult + Send + Sync {
    fn select(backend: DbBackend, table: &str) -> SelectStatement;
}

/// Use database-independent signed integers for the transformer, including MySQL
/// UNSIGNED identifiers and smaller PostgreSQL integer columns.
pub(super) fn select_columns(
    backend: DbBackend,
    table: &str,
    columns: &[&str],
    integers: &[&str],
    strings: &[&str],
) -> SelectStatement {
    let mut query = Query::select();
    query.from(Alias::new(table));
    for column in columns {
        let quoted = match backend {
            DbBackend::MySql => format!("`{column}`"),
            _ => format!("\"{column}\""),
        };
        let cast = if integers.contains(column) {
            Some(match backend {
                DbBackend::MySql => "SIGNED",
                DbBackend::Postgres => "BIGINT",
                DbBackend::Sqlite => "INTEGER",
                _ => "BIGINT",
            })
        } else if strings.contains(column) {
            Some(match backend {
                DbBackend::MySql => "CHAR",
                _ => "TEXT",
            })
        } else {
            None
        };
        if let Some(ty) = cast {
            query.expr_as(
                Expr::cust(format!("CAST({quoted} AS {ty})")),
                Alias::new(*column),
            );
        } else {
            query.column(Alias::new(*column));
        }
    }
    query.order_by(Alias::new("id"), sea_orm::sea_query::Order::Asc);
    query.to_owned()
}
