# The Android demo package

A side-loaded demo, not a supported platform: nothing in CI builds it.

## Building
`python tools/android/build.py` writes `target/android/last-neon-demo-arm64.apk`, for phones. `--abi x86_64` is for the
emulator, `--skip-rust` repackages without compiling, `--debug` prints frame times and the log to `adb logcat -s godot`, `--install` puts it on the connected device.

Needs `JAVA_HOME` (JDK 17), `ANDROID_HOME` (NDK 28, build-tools 36), `GODOT` with its Android export templates, the Rust
targets `aarch64-linux-android` and `x86_64-linux-android`, and both SDK paths in Godot's editor settings (Export > Android).
The key is made on first use in `target/android/demo.keystore`; it is for side-loading only. A lost key means the old
app has to be uninstalled before a new one goes on. The export opens a Godot window off screen: without one, shaders
are not compiled into the package.

## How it differs from the desktop
- **The server is still a child process** (ADR 0031). It is packaged as `libserver.so`, because Android runs programs only from
  an app's native library folder; `GameConnection.packaged_server` finds it there.
- The game data is unpacked from `content.zip` to the app's own folder on the first start (`client/scripts/phone.gd`), before the login screen: the theme is read from it.
- The build works on a copy, `target/android/client`: compressed textures, landscape, no editor plugin. Godot draws with
  its Mobile renderer there, graphics start on Low (`quality.gd`), and small things and lamps far off are not drawn
  (`client/scripts/phone_detail.gd`).
- Touch (`client/scripts/touch_input.gd`): tap is a left click, holding is a right click, a drag turns the camera or moves
  a window, two fingers zoom, the back button is `Esc`, and a tap skips the opening.

## Known (2026-12-22)
- 2026-12-24: the server and the client extension compile for arm64 with TLS (aws-lc) in them; no package was made or run since.
- Tested on an emulator only; the frame rate there is the emulator's own graphics pipe, not the game.
- The first start takes about 10 s there. Godot rejects some of the baked shaders (`header != shader_file_header`); not looked into.
- Never seek in a packaged file that is itself compressed: Android unpacks it from the start each time. Opening `content.zip` in
  place took 44 s there and hung a real phone on "Loading..." (fixed in 0.0.2).
- Pinch zoom is untested, and there is no app icon.
