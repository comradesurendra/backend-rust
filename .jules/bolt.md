## 2024-05-22 - Async MongoDB
**Learning:** `mongodb` crate with `features = ["sync"]` blocks Actix-web async runtime if used, or bloats binary. Using proper async implementation (default features or `tokio-runtime`) is crucial for performance.
**Action:** Always check `Cargo.toml` for blocking features in async apps.
