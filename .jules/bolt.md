## 2024-05-22 - [Broken Dependencies and Missing Modules]
**Learning:** The codebase had missing files (`src/models/`, `src/schema.rs`, `src/handlers/mongo_handlers.rs`) and a broken build due to `mongodb` sync feature conflict with `tokio`. When encountering missing files that are referenced in imports, I had to reconstruct minimal versions of them to proceed with the build.
**Action:** When fixing legacy codebases, first ensure the build passes by restoring missing structure or disabling broken features before attempting optimizations.

## 2024-05-22 - [Pagination Backward Compatibility]
**Learning:** Adding pagination to an existing endpoint can be a breaking change if it enforces a limit where none existed.
**Action:** Use optional query parameters and conditionally apply pagination logic to preserve "fetch all" behavior if parameters are missing, or communicate the breaking change clearly.
