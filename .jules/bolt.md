## 2024-05-23 - MongoDB Sync vs Async
**Learning:** `mongodb` crate with `sync` feature enabled blocks the async runtime if used in async handlers, even if wrapped. It also conflicts with `tokio-runtime` feature if not carefully managed.
**Action:** Always use `tokio-runtime` feature and async API for MongoDB in Actix-web applications to ensure non-blocking IO. Avoid `sync` feature entirely.
