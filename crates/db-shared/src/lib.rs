use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::Surreal;

/// Подключиться к СУБД
/// # Возвращаемое значение
/// Установленное подключение или ошибка, если его не удалось установить.
pub async fn connect() -> surrealdb::Result<Surreal<Client>> {
    Surreal::new::<Ws>("surrealdb:8000").await
}
