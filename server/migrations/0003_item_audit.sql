-- Every item created, destroyed or moved. `count` is positive into a character's hands and negative out of them.
CREATE TABLE item_audit (
    id INTEGER PRIMARY KEY NOT NULL,
    at INTEGER NOT NULL,
    tick INTEGER NOT NULL,
    character_id INTEGER NULL,
    item INTEGER NOT NULL,
    count INTEGER NOT NULL,
    reason TEXT NOT NULL
);
CREATE INDEX item_audit_character ON item_audit (character_id);
