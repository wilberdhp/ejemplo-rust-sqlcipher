use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString},
};
use hex;
use rand::rngs::OsRng;
use secrecy::{ExposeSecret, SecretString};
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use std::{env, fs, path::PathBuf};
use zeroize::Zeroize;

fn derive_key(master_password: &SecretString, salt: &SaltString) -> Vec<u8> {
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(master_password.expose_secret().as_bytes(), salt)
        .expect("Error derivando clave");

    hash.hash.unwrap().as_bytes().to_vec()
}

pub async fn init_db(master_password: &SecretString) -> SqlitePool {
    // 1. Resolver %APPDATA%
    let appdata = env::var("APPDATA").expect("No se pudo obtener APPDATA");
    let db_dir = PathBuf::from(appdata).join("PasswordManager");
    fs::create_dir_all(&db_dir).expect("No se pudo crear el directorio");

    // 2. Rutas de base de datos y salt
    let db_path = db_dir.join("passwords.db");
    let salt_path = db_dir.join("salt.bin");

    // 2. Crear DB si no existe
    if !db_path.exists() {
        fs::File::create(&db_path).expect("No se pudo crear el archivo de base de datos");
    }

    // 4 Crear/leer salt para derivar clave
    let salt: SaltString = if salt_path.exists() {
        let b64 = fs::read_to_string(&salt_path).expect("No se pudo leer el salt");
        SaltString::from_b64(&b64).expect("Salt inválido")
    } else {
        let salt = SaltString::generate(&mut OsRng);
        fs::write(&salt_path, salt.as_str()).expect("No se pudo guardar el salt");
        salt
    };

    let mut key_bytes = derive_key(master_password, &salt);
    let key_hex = hex::encode(&key_bytes);

    #[cfg(debug_assertions)]
    println!("SQLCipher key (DEBUG): {}", key_hex);

    let database_url = format!("sqlite://{}", db_path.display());

    // 4. Conectar
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .expect("No se pudo conectar a la base de datos");

    // 5. Aplicar clave SQLCipher (SIEMPRE)
    sqlx::query(&format!("PRAGMA key = \"x'{}'\";", key_hex))
        .execute(&pool)
        .await
        .expect("Clave incorrecta");

    // 6. PRAGMAs por conexión
    sqlx::query("PRAGMA cipher_memory_security = ON;")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await
        .unwrap();

    // 7. Validar clave
    if sqlx::query("SELECT count(*) FROM sqlite_master")
        .fetch_one(&pool)
        .await
        .is_err()
    {
        panic!("Contraseña incorrecta");
    }

    // 8. ¿DB inicializada?
    let user_version: i64 = sqlx::query_scalar("PRAGMA user_version;")
        .fetch_one(&pool)
        .await
        .unwrap();

    if user_version == 0 {
        // 🔐 PRAGMAs persistentes (solo una vez)
        sqlx::query("PRAGMA journal_mode = WAL;").execute(&pool).await.unwrap();
        sqlx::query("PRAGMA secure_delete = ON;").execute(&pool).await.unwrap();

        // 📦 Esquema inicial
        sqlx::query(
            r#"
            CREATE TABLE passwords (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                account TEXT NOT NULL,
                username TEXT NOT NULL,
                password TEXT NOT NULL
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        println!("Tablas creadas");

        // 🔖 Marcar DB como inicializada
        sqlx::query("PRAGMA user_version = 1;")
            .execute(&pool)
            .await
            .unwrap();
    }

    key_bytes.zeroize();

    pool
}
