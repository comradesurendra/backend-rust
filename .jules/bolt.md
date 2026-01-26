# Bolt's Journal

## 2024-05-22 - Async MongoDB Optimization
**Learning:** The `mongodb` crate with `features = ["sync"]` enables blocking operations and conflicts with `tokio` runtime in `actix-web` projects, leading to compilation errors or silent performance regression (blocking thread).
**Action:** Always ensure `mongodb` dependency does NOT have `sync` feature enabled in `Cargo.toml` for async applications. Use `futures::TryStreamExt` for cursor iteration.
