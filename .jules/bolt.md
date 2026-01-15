## 2024-05-23 - Async MongoDB in Actix Web
**Learning:** Using the `sync` feature of the `mongodb` crate in an async framework like Actix Web is a critical performance bottleneck as it blocks the executor. It also conflicts with `tokio-runtime` if both are enabled.
**Action:** Always verify `mongodb` features in `Cargo.toml`. Ensure `tokio-runtime` (or `async-std-runtime`) is used and `sync` is disabled for async applications.
