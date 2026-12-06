# 0003 sqlx runtime-checked queries
Builds must not need a live database, so we use the runtime query API. The `macros` feature is enabled only for the
`migrate!` embedding macro. Same migrations target SQLite now and Postgres later where possible.
