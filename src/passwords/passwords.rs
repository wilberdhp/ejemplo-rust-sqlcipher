use sqlx::{SqlitePool, Row};

pub async fn insert(pool: &SqlitePool, account: &str, username: &str, password: &str) {
    sqlx::query(
        "INSERT INTO passwords (account, username, password) VALUES (?, ?, ?)",
    )
    .bind(account)
    .bind(username)
    .bind(password)
    .execute(pool)
    .await
    .expect("Error al insertar contraseña");
}

pub async fn get(pool: &SqlitePool) {
    let rows: Vec<sqlx::sqlite::SqliteRow> = sqlx::query("SELECT id, account, username, password FROM passwords")
        .fetch_all(pool)
        .await
        .expect("Error al leer contraseñas");

    for row in rows {
        let id: i64 = row.get("id");
        let account: String = row.get("account");
        let username: String = row.get("username");
        let password: String = row.get("password");
        println!("ID: {id}, Account: {account}, User: {username}, Password: {password}");
    }
}