use std::env;
use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::sql::Thing;
use surrealdb::{Connection, Surreal};
use surrealdb::opt::auth::Root;
use thiserror::Error;

/// Подключиться к СУБД
///
/// Автоматически определяет адрес подключения:
/// * Если задана переменная окружения `IS_DOCKER=true`, используется "surrealdb:8000"
/// * Иначе используется "127.0.0.1:8000"
pub async fn connect(db: &Surreal<Client>) -> surrealdb::Result<()> {
    // Проверяем наличие и значение переменной окружения
    let is_docker = env::var("IS_DOCKER")
        .map(|val| val == "true" || val == "1")
        .unwrap_or(false);

    let address = if is_docker {
        "surrealdb:8000"
    } else {
        "127.0.0.1:8000"
    };

    db.connect::<Ws>(address).await?;

    db.signin(Root {
        username: "root",
        password: "root"
    }).await?;

    Ok(())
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
