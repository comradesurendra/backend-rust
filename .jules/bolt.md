## 2024-05-22 - Pagination Implementation & Dependency Fixes
**Learning:**
- Diesel 2.0+ requires `diesel::table!` macro generated schema to be imported properly (often `dsl::*`).
- `mongodb` crate with `tokio-runtime` and `sync` features conflict. Use `default-features = false` and explicitly enable `tokio-runtime` for async Actix apps.
- `PaginationParams` should handle edge cases like `page=0` to prevent database errors (negative offset).
- Always check `cargo check` after structural changes (renaming files, moving dirs).
- `web::block` is essential for Diesel operations in Actix async handlers.
