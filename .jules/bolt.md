## 2024-05-23 - Async MongoDB Migration
**Learning:** The `mongodb` crate with `sync` feature blocks Actix-web's async runtime. Migrating to async requires removing `sync` feature, awaiting `Client::with_uri_str`, and ensuring `futures::TryStreamExt` is imported for cursor operations.
**Action:** Always check `Cargo.toml` for `sync` features in async dependencies.
