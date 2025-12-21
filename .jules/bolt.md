## 2024-05-23 - MongoDB Unbounded Query
**Learning:** MongoDB `find()` queries without limits can default to fetching the entire collection, causing memory exhaustion in the application layer.
**Action:** Always apply a default `.limit()` (e.g., 100) in service layers unless explicitly requested otherwise. Use `Option<i64>` for flexibility.
