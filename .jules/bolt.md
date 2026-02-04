## 2025-05-15 - Repo Integrity & Async Conflicts
**Learning:** Found a repository with significant structure issues (missing `models`, `config` in wrong place, typos in `Cargo.toml`). Trusting `main.rs` module declarations led to discovering missing files.
**Action:** Always verify that `mod x;` in `main.rs` corresponds to an actual file `src/x.rs` or `src/x/mod.rs` using `list_files` early in the process.

## 2025-05-15 - MongoDB Async vs Sync
**Learning:** `mongodb` crate with `features = ["sync"]` causes build failures when combined with `actix-web` (which uses `tokio`). The error "`tokio-runtime` and `sync` can't both be enabled" is a clear indicator to switch to async driver.
**Action:** Use `default-features = false, features = ["tokio-runtime"]` for `mongodb` in Actix applications to enable non-blocking IO and fix build conflicts.

## 2025-05-15 - Pagination by Default
**Learning:** `get_all_users` was loading the entire table. This is a classic denial-of-service vector and performance bottleneck.
**Action:** Always implement pagination (`limit`, `offset`) for list endpoints. Use `web::block` for blocking Diesel operations to avoid stalling the async runtime.
