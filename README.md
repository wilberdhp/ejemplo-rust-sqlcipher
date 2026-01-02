# Rust SQLCipher Example

Este proyecto es un ejemplo de cómo conectar y trabajar con una **base de datos SQLite cifrada con SQLCipher** en Rust. El objetivo es mostrar cómo inicializar la base de datos, aplicar seguridad mediante una contraseña maestra y ejecutar operaciones básicas como crear tablas, insertar y leer registros.

---

## Características

* Uso de **SQLCipher** para cifrado de base de datos.
* Derivación de clave con `argon2` y `secrecy::SecretString`.
* Inicialización de base de datos en `%APPDATA%/PasswordManager/`.
* PRAGMAs de seguridad configurados automáticamente.
* Compatible con proyectos Tauri o aplicaciones de escritorio Rust.

---

## Requisitos

* Rust (estable)
* Cargo
* SQLCipher instalado o compilado en el sistema.
* Windows: `libsqlcipher-sys` y OpenSSL correctamente configurados.
* Dependencias en `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1.37", features = ["macros", "rt-multi-thread"] }
sqlx = { version = "0.7", features = ["sqlite", "runtime-tokio-native-tls"] }
libsqlite3-sys = { version = "0.27", features = ["bundled-sqlcipher"] }
argon2 = "0.5"
rand = "0.8"
hex = "0.4"
secrecy = "0.8"
zeroize = "1.7"
dotenvy = "0.15.7" # opcional, si quieres cargar la contraseña desde .env
```

---

## Configuración

1. Crear un archivo `.env` en `src-tauri/` o en la raíz del proyecto:

```
MASTER_PASSWORD=mi_super_secreta
```

2. Añadir `.env` a `.gitignore`:

```
src-tauri/.env
```

---

## Uso

### Inicializar y abrir la base de datos

```rust
use secrecy::{SecretString, ExposeSecret};
use dotenvy::dotenv;
use std::env;

fn get_master_password() -> SecretString {
    dotenv().ok(); // carga src-tauri/.env
    let pw = env::var("MASTER_PASSWORD").expect("MASTER_PASSWORD no definida");
    SecretString::new(pw)
}
```

### Función de ejemplo para inicializar la DB

```rust
#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let master_password = get_master_password();
    let pool = init_db(&master_password).await;

    // Insertar y leer registros
    // ...
}
```

* La base de datos se crea automáticamente en `%APPDATA%/PasswordManager/passwords.db`.
* Si la DB no existe, se crea y se aplican los PRAGMAs de seguridad.
* La contraseña maestra nunca se almacena en texto plano.

---

## Estructura de la base de datos

Tabla `passwords`:

| Campo    | Tipo    | Descripción                |
| -------- | ------- | -------------------------- |
| id       | INTEGER | Primary key autoincrement  |
| account  | TEXT    | Nombre del servicio/cuenta |
| username | TEXT    | Usuario asociado           |
| password | TEXT    | Contraseña cifrada         |

---

## Consideraciones de seguridad

* Se usa `SecretString` para manejar la contraseña en memoria.
* Se aplican los PRAGMAs:

  * `cipher_memory_security = ON`
  * `journal_mode = WAL`
  * `foreign_keys = ON`
  * `secure_delete = ON`
* La contraseña se deriva con Argon2 usando un salt persistente.