## 2024-05-23 - MongoDB Pagination and Sync/Async Feature Flags
**Learning:** The `mongodb` crate's `sync` feature can conflict with async runtimes like `tokio` if not carefully managed or if accidentally enabled alongside async features. In Actix-web applications, it's crucial to use the async API (`tokio-runtime` feature) to avoid blocking the reactor. Also, fetching large datasets without pagination is a major bottleneck.
**Action:** Always verify `Cargo.toml` feature flags for database drivers. When fetching lists, always implement pagination (limit/skip) at the database level using `FindOptions` to prevent OOM and slow responses.

## 2024-05-23 - Diesel 2.0+ Table Macros
**Learning:** Diesel 2.0+'s `table!` macro generates a module structure that can be confusing. It creates a module named after the table, and inside it, a `table` unit struct and a `dsl` module. The correct import path for the DSL is often `crate::schema::<table_name>::<table_name>::dsl::*` if the `table!` macro is inside a file named `<table_name>.rs` which is already a module.
**Action:** When using Diesel, verify the module hierarchy. If `src/schema/users.rs` contains `table! { users ... }`, the path is `crate::schema::users::users::dsl`. Use `cargo check` frequently to catch resolution errors.
