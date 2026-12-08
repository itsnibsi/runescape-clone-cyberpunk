# 0011 The interface layout is opaque to the server

## Decision
The client serialises its window layout to text. The server stores it in the character snapshot (schema 3) and sends it
back after `Welcome`, without parsing it. It is limited to 8 KiB (`MAX_LAYOUT_BYTES`); a longer one is ignored.

## Why
Layouts follow the account (`docs/design/interface.md`), but nothing in the game depends on them. Parsing them on the server would tie
every new window or field to a protocol and save change. The size limit is all the validation the server needs.

## Costs
- The client must treat the text as untrusted: broken, unknown or out-of-range values fall back to defaults
  (`client/scripts/ui/layout.gd`).
- One layout per character. Named presets would need a new shape inside the same text.
- It is written with every save of the character, at most 8 KiB each time.
