CREATE TABLE schema_info (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);
INSERT INTO schema_info (key, value) VALUES ('created_by', 'migration 0001');
