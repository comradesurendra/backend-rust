## 2024-05-23 - MongoDB Sync vs Async Feature Conflict
**Learning:** The `mongodb` crate throws explicit compile errors when both `sync` and `tokio-runtime` (implicit or explicit) features are enabled. This confirms that `sync` is mutually exclusive with async runtimes in certain configurations or at least heavily conflicted. The error `tokio-runtime` and `sync` can't both be enabled` is a hard stop.
**Action:** When working with Actix-web (which uses Tokio), always ensure `mongodb` dependency does NOT have `sync` feature enabled.
