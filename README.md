## Project Structure

### Rust Backend Framework

````bash
my_backend/
├── Cargo.toml
├── config/
│   ├── settings.rs
│   └── database.rs
├── src/
│   ├── main.rs
│   ├── models/
│   │   ├── mysql_models.rs
│   │   └── mongo_models.rs
│   ├── handlers/
│   │   ├── mysql_handlers.rs
│   │   └── mongo_handlers.rs
│   ├── services/
│   │   ├── mysql_service.rs
│   │   └── mongo_service.rs
│   └── errors.rs
├── migrations/ (for Diesel)
└── .env
````

### To run:

##### Install Diesel CLI:
````
 cargo install diesel_cli --no-default-features --features mysql
````

##### Set up MySQL migrations:
````
 diesel setup --database-url mysql://user:pass@localhost/mydb
````
##### Run migrations:

````
 diesel migration run
````