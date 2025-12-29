## 2024-05-24 - Async Runtime Blocking
**Learning:** Using synchronous drivers (like `mongodb` with `sync` feature) in an async runtime (like `actix-web`) blocks the worker thread, severely limiting throughput.
**Action:** Always verify that drivers used in async web frameworks are configured for async operation. Use `web::block` for unavoidable sync operations or switch to async drivers.
