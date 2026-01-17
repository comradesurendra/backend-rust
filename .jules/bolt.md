# Bolt's Journal - Critical Learnings

## 2024-05-22 - [Initial Setup]
**Learning:** Started Bolt optimization process.
**Action:** Always check for this file before starting.

## 2024-05-22 - [MongoDB Sync vs Async Runtime Conflict]
**Learning:** Enabling `features = ["sync"]` in `mongodb` crate alongside `actix-web` (which uses `tokio`) causes compilation errors and severe performance degradation due to blocking calls.
**Action:** Always ensure `mongodb` is configured without `sync` feature in async applications, and use `.await` on client initialization.
