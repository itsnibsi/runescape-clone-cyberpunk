-- Running a realm: who may remove people, what has been done to whom, and what players have reported.

-- 0 a player, 1 a moderator, 2 an operator. Given only on the server's command line.
ALTER TABLE accounts ADD COLUMN rank INTEGER NOT NULL DEFAULT 0;

-- Never deleted and never changed: lifting a mute or a ban is a line of its own, and the newest line of a sort decides.
CREATE TABLE sanctions (
    id INTEGER PRIMARY KEY NOT NULL,
    account_id INTEGER NOT NULL REFERENCES accounts (id),
    kind TEXT NOT NULL CHECK (kind IN ('kick', 'mute', 'unmute', 'ban', 'unban')),
    by_name TEXT NOT NULL,
    at INTEGER NOT NULL,
    until INTEGER NULL, -- unix seconds; NULL with a mute or a ban is for ever
    why TEXT NOT NULL
);
CREATE INDEX sanctions_account ON sanctions (account_id, id);

CREATE TABLE reports (
    id INTEGER PRIMARY KEY NOT NULL,
    at INTEGER NOT NULL,
    reporter_id INTEGER NOT NULL REFERENCES accounts (id),
    reported_id INTEGER NOT NULL REFERENCES accounts (id),
    words TEXT NOT NULL,
    said TEXT NOT NULL, -- JSON list of lines
    closed_by TEXT NULL,
    closed_at INTEGER NULL
);
CREATE INDEX reports_open ON reports (closed_at, id);

-- Every act of a moderator or an operator, reading included.
CREATE TABLE operator_log (
    id INTEGER PRIMARY KEY NOT NULL,
    at INTEGER NOT NULL,
    by_name TEXT NOT NULL,
    act TEXT NOT NULL,
    target TEXT NOT NULL,
    detail TEXT NOT NULL
);
