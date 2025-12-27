## 2024-05-23 - MongoDB Unbounded Fetch
**Learning:** MongoDB `find()` without a limit returns a cursor that will iterate over the entire collection. In an async context with `try_collect`, this can pull millions of records into memory, causing OOM or high latency.
**Action:** Always apply a default limit (e.g., 100) to MongoDB queries exposed via API, and allow clients to override it within a reasonable maximum.
