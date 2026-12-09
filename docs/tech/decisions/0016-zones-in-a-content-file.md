# 0016 Zones live in content/zones.toml

Safe zones are tile rectangles in `content/zones.toml`, not map markers. Why: the Godot map exporter and the map schema
would both need a new node type for something the client does not need to see. A file loads in the server only, can be
edited without re-exporting, and moves into the maps when zones need names, art or a client view. Missing file means none.
