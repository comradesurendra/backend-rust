## 2023-10-27 - Pagination Criticality
**Learning:** Listing endpoints without pagination are major performance bottlenecks. Full table scans consume excessive memory and DB time. Input validation for pagination parameters (page >= 1) is essential to prevent runtime errors with ORMs like Diesel.
**Action:** Always implement pagination for list endpoints. Use `limit` and `offset`. Validate inputs.
