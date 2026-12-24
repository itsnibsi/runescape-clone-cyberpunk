-- One row per character with something at the Exchange: offers, what they hold and running buying limits. It is apart
-- from the character snapshot because offers fill while their owner is away.
CREATE TABLE exchange_offers (
    character_id INTEGER PRIMARY KEY NOT NULL REFERENCES characters (id),
    schema_version INTEGER NOT NULL,
    data TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Every trade the Exchange has made, for the price of things.
CREATE TABLE exchange_trades (
    id INTEGER PRIMARY KEY NOT NULL,
    at INTEGER NOT NULL,
    tick INTEGER NOT NULL,
    item INTEGER NOT NULL,
    count INTEGER NOT NULL,
    price INTEGER NOT NULL,
    buyer_id INTEGER NOT NULL,
    seller_id INTEGER NOT NULL
);
CREATE INDEX exchange_trades_item ON exchange_trades (item, id);
