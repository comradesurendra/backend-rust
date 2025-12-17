# Bolt's Journal

## 2024-05-22 - [Conflicting Async Runtimes in Dependencies]
**Learning:** Enabling the `sync` feature in `mongodb` crate alongside `tokio` (used by `actix-web`) caused runtime conflicts and compile errors because `mongodb`'s `sync` feature uses `async-std` by default or clashes with `tokio` if not carefully configured. It also unnecessarily bloats the binary if the async API is used.
**Action:** Always check `Cargo.toml` for conflicting features in dependencies, especially when mixing async runtimes like `tokio` and `async-std` or when using `sync` wrappers around async crates. Ensure `mongodb` is configured with `default-features = false` or without `sync` when using it in an async `tokio` application.
