use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::sql::Thing;
use surrealdb::{Connection, Surreal};
use thiserror::Error;

/// Подключиться к СУБД
/// # Возвращаемое значение
/// Установленное подключение или ошибка, если его не удалось установить.
pub async fn connect(db: &Surreal<Client>) -> surrealdb::Result<()> {
    db.connect::<Ws>("surrealdb:8000").await
}

#[derive(Error, Debug)]
pub enum QueryError {
    #[error("{0} failed validation")]
    InvalidThing(String),

    #[error("SDK method call failed")]
    ApiError(#[from] surrealdb::Error),
}

/// Связывает две записи (запрос `RELATE`).
///
/// # Аргументы
/// * `db` - Активное подключение
/// * `in_rec` - Субъект
/// * `out_rec` - Объект
/// * `relation_table` - Таблица, где хранятся отношения
///
/// Это эквивалентно `RELATE in_rec -> relation_table -> out_rec`.
///
/// Имя таблицы валидируется. Каждый символ должен быть:
/// * буквой,
/// * цифрой,
/// * символом `_`.
pub async fn relate_records<C: Connection>(
    db: &Surreal<C>,
    in_rec: Thing,
    out_rec: Thing,
    relation_table: &str,
) -> Result<(), QueryError> {
    if !relation_table
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_')
    {
        return Err(QueryError::InvalidThing(relation_table.into()));
    }
    let sql = format!("RELATE $in -> {} -> $out", relation_table);

    db.query(sql)
        .bind(("in", in_rec))
        .bind(("out", out_rec))
        .await?;

    Ok(())
}
