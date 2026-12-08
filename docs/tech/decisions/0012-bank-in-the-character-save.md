# 0012: the bank is part of the character save

Status: accepted, 2026-12-08.

## Decision
The bank is a second slot container in `CharacterSnapshot` (schema 6), not a table with its own `BankRepo`.

## Why
A deposit or withdrawal changes the bank and the inventory together. In one snapshot that is one write, so it cannot half
happen, with no transaction spanning two repositories. 240 slots add a few kilobytes to a save.

## When to revisit
When something has to change a bank while its owner is away, such as the Exchange (`docs/design/persistence.md`). Moving it to its own
table then is a save migration.
