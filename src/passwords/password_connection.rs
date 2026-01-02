use sqlx::{SqlitePool};

pub struct PasswordConnection {
    pool: sqlx::Pool<sqlx::Sqlite>
}

impl PasswordConnection {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}


impl PasswordConnection {
    /// Inserta una contraseña en la base de datos
    pub async fn insert_password(&self, account: &str, username: &str, password: &str) {
        use crate::passwords::passwords::insert;
        insert(&self.pool, account, username, password).await;
    }

    pub async fn list_passwords(&self) {
        use crate::passwords::passwords::get;
        get(&self.pool).await;
    }
}


