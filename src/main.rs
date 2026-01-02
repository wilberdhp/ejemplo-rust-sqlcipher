use std::env;

use dotenvy::dotenv;
use secrecy::{SecretString, ExposeSecret};
use zeroize::Zeroize;


mod db;
mod passwords;


fn get_master_password() -> SecretString {
    dotenv().ok(); // carga src-tauri/.env
    let pw = env::var("MASTER_PASSWORD").expect("MASTER_PASSWORD no definida");
    SecretString::new(pw)
}


#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    // 0. Contraseña maestra (nunca guardar directamente)
    let master_password = get_master_password();

    let pool = db::init_db(&master_password).await;
    
    let connection = passwords::password_connection::PasswordConnection::new(pool);

    connection.insert_password("GitHub", "wilber", "my_encrypted_password").await;
    connection.list_passwords().await;

    // 14. Limpiar memoria
    let mut pw = master_password.expose_secret().to_string();
    pw.zeroize();

    Ok(())
}