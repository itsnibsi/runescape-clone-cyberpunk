# 0018: Key bindings in one table, kept on the machine

Date: 2026-12-14. Status: accepted.

Keys were hard-coded in `world_view.gd`, `camera_rig.gd`, `context_menu.gd` and the ability bar. They are now one table
in `client/scripts/ui/keybinds.gd`: an action has up to two keys; `Keybinds.current` is read by the camera, the menu
and the bar's corner labels; `world_view.gd` asks `matches`/`slot_of`.

- **Key codes are the layout's (`event.keycode`), not physical positions.** Labels then say what is printed on the key
  (physical codes labelled `-` as "Plus" on a Finnish layout). Matching accepts either, so WASD still works by position
  where the letters differ.
- **Stored in `user://settings.cfg`, section `keys`** (`Preferences`), not in the layout text: keys belong to the
  machine and the keyboard, not the character. A bad or conflicting file is repaired on read.
- **A key does one thing.** Giving a key to an action takes it from the one that had it (the page says which).
  `Esc`, `Enter`, `F1`, `F2`, `Space` and `Tab` are fixed and refused. `Ctrl` actions (lock) do not compete with plain keys.
