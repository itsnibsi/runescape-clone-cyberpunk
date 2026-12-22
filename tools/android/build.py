"""Build the Android package of the game: `python tools/android/build.py [--abi arm64|x86_64] [--install]`.

The client is copied to `target/android/client` and changed there (phone settings, compressed textures, no editor
plugin), so the project itself stays a desktop one. The server goes in as `libserver.so`: Android lets an app run a
program only from its native library folder. Needs JDK 17 (`JAVA_HOME`), the Android SDK with NDK and build-tools
(`ANDROID_HOME`), Godot with its Android export templates (`GODOT`) and the Rust targets. See docs/tech/android.md.
"""

import argparse
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "android"
STAGE = OUT / "client"
PACKAGE = "game.lastneon.demo"
API = 24
GODOT_VERSION = "4.8.stable"
ABIS = {
    "arm64": ("aarch64-linux-android", "arm64-v8a"),
    "x86_64": ("x86_64-linux-android", "x86_64"),  # for the emulator
}
KEEP_OUT = [".godot", "jig", "tours", "repro", "drafts", "workbench_sets"]


def run(command, **more):
    print("+", " ".join(str(c) for c in command), flush=True)
    subprocess.run([str(c) for c in command], check=True, **more)


def newest(folder):
    found = [p for p in folder.iterdir() if re.fullmatch(r"\d+\.\d+\.\d+", p.name)]
    if not found:
        sys.exit(f"nothing installed in {folder}")
    return max(found, key=lambda p: [int(n) for n in p.name.split(".")])


def exe(path):
    return path.with_suffix(".exe") if os.name == "nt" else path


def built_in(triple):
    """Each kind of device has its own build folder, so that two can compile at once."""
    return OUT / "rust" / triple / triple / "release"


def build_rust(sdk, triple):
    llvm = next((newest(sdk / "ndk") / "toolchains/llvm/prebuilt").iterdir()) / "bin"
    clang, aim = exe(llvm / "clang"), f"--target={triple}{API}"
    name = triple.replace("-", "_")
    # The C++ runtime (Luau) is linked in, and pages are laid out for phones with 16 KB ones.
    flags = [f"-Clink-arg={aim}", "-Clink-arg=-Wl,-z,max-page-size=16384", "-Clink-arg=-static-libstdc++"]
    env = os.environ | {
        f"CC_{name}": str(clang),
        f"CXX_{name}": str(exe(llvm / "clang++")),
        f"AR_{name}": str(exe(llvm / "llvm-ar")),
        f"CFLAGS_{name}": aim,
        f"CXXFLAGS_{name}": aim,
        f"CXXSTDLIB_{name}": "c++_static",
        f"CARGO_TARGET_{name.upper()}_LINKER": str(exe(llvm / "clang++")),
        f"CARGO_TARGET_{name.upper()}_RUSTFLAGS": " ".join(flags),
        "CARGO_PROFILE_RELEASE_LTO": "thin",
        "CARGO_PROFILE_RELEASE_STRIP": "symbols",
    }
    release = ["--release", "--target", triple, "--target-dir", OUT / "rust" / triple]
    # The other half of the static C++ runtime, which only a program needs to be told about.
    run(["cargo", "rustc", *release, "-p", "server", "--bin", "server", "--", "-Clink-arg=-lc++abi"], cwd=ROOT, env=env)
    run(["cargo", "build", *release, "-p", "client-ext"], cwd=ROOT, env=env)


def mirror(source, target):
    """Bring `target` up to date with `source`, leaving Godot's import files and cache there alone."""
    wanted = set()
    for path in source.rglob("*"):
        inner = path.relative_to(source)
        if path.is_dir() or path.suffix == ".import" or any(part in KEEP_OUT for part in inner.parts):
            continue
        wanted.add(inner)
        to = target / inner
        if not to.exists() or to.stat().st_mtime != path.stat().st_mtime:
            to.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, to)
    for path in list(target.rglob("*")):
        inner = path.relative_to(target)
        if path.is_file() and path.suffix != ".import" and inner.parts[0] not in (".godot", "android") and inner not in wanted:
            path.unlink()


def stage(abi, built):
    mirror(ROOT / "client", STAGE)
    libs = STAGE / "native"
    libs.mkdir(exist_ok=True)
    shutil.copy2(built / "libclient_ext.so", libs / "libclient_ext.so")
    shutil.copy2(built / "server", libs / "libserver.so")
    arch = {"arm64": "arm64", "x86_64": "x86_64"}[abi]
    here = "windows" if os.name == "nt" else "linux"
    desktop = "client_ext.dll" if os.name == "nt" else "libclient_ext.so"
    editor_lib = (ROOT / "target" / "debug" / desktop).as_posix()
    (STAGE / "last_neon.gdextension").write_text(
        '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.7\n\n'
        f'[libraries]\n{here}.debug.x86_64 = "{editor_lib}"\n'
        f'android.debug.{arch} = "res://native/libclient_ext.so"\n'
        f'android.release.{arch} = "res://native/libclient_ext.so"\n\n'
        f'[dependencies]\nandroid.debug.{arch} = {{"res://native/libserver.so": ""}}\n'
        f'android.release.{arch} = {{"res://native/libserver.so": ""}}\n', encoding="utf-8")

    project = (STAGE / "project.godot").read_text(encoding="utf-8")
    for section in ("autoload", "editor_plugins"):  # the editor's own tools
        project = re.sub(rf"\[{section}\]\n.*?(?=\n\[|\Z)", "", project, flags=re.S)
    project = project.replace("[application]\n", "[application]\n\nconfig/quit_on_go_back=false\n", 1)
    project = project.replace("[display]\n", "[display]\n\nwindow/handheld/orientation=4\n", 1)
    project += "\n[rendering]\n\ntextures/vram_compression/import_etc2_astc=true\n"
    (STAGE / "project.godot").write_text(project, encoding="utf-8")

    with zipfile.ZipFile(STAGE / "content.zip", "w", zipfile.ZIP_DEFLATED) as out:
        for path in sorted((ROOT / "content").rglob("*")):
            if path.is_file():
                # A fixed date: the same data gives the same file, which is how the game knows to keep what it unpacked.
                entry = zipfile.ZipInfo(path.relative_to(ROOT / "content").as_posix())
                entry.compress_type = zipfile.ZIP_DEFLATED
                out.writestr(entry, path.read_bytes())

    abis = "".join(f"architectures/{a}={str(a == ABIS[abi][1]).lower()}\n"
                   for a in ("armeabi-v7a", "arm64-v8a", "x86", "x86_64"))
    (STAGE / "export_presets.cfg").write_text(f"""[preset.0]

name="Android"
platform="Android"
runnable=true
export_filter="all_resources"
include_filter="*.json,*.txt,content.zip"
exclude_filter="native/*,*_smoke.gd,scripts/editor/editor_drive.gd,workbench.tscn,gallery.tscn,world_overview.tscn,scripts/workbench/*,scripts/gallery/*"

[preset.0.options]

{abis}version/code=2
version/name="0.0.2-demo"
package/unique_name="{PACKAGE}"
package/name="Last Neon"
package/signed=true
gradle_build/use_gradle_build=true
gradle_build/compress_native_libraries=true
permissions/internet=true
screen/immersive_mode=true
shader_baker/enabled=true
""", encoding="utf-8")


def gradle_template(sdk):
    """Godot's Android project, which packages the libraries so that the phone unpacks them: the server has to be a file."""
    data = {"win32": Path(os.environ.get("APPDATA", "")) / "Godot",
            "darwin": Path.home() / "Library/Application Support/Godot"}.get(sys.platform, Path.home() / ".local/share/godot")
    templates = data / "export_templates" / GODOT_VERSION
    build, stamp = STAGE / "android" / "build", STAGE / "android" / ".build_version"
    if stamp.exists() and stamp.read_text().strip() == GODOT_VERSION:
        return
    build.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(templates / "android_source.zip") as source:
        source.extractall(build)
    (build / ".gdignore").touch()
    for name, was, now in (("config.gradle", r"(ndkVersion\s*:\s*)'[^']+'", rf"\g<1>'{newest(sdk / 'ndk').name}'"),
                           ("gradle.properties", r"-Xmx\d+m", "-Xmx2560m")):
        text = (build / name).read_text(encoding="utf-8")
        (build / name).write_text(re.sub(was, now, text), encoding="utf-8")
    stamp.write_text(GODOT_VERSION)


def compress_textures():
    """Model photos are imported as they are for a desktop; on a phone they are compressed for its graphics chip."""
    for path in (STAGE / "models").rglob("*.jpg.import"):
        text = path.read_text(encoding="utf-8")
        new = text.replace("compress/mode=0", "compress/mode=2").replace("mipmaps/generate=false", "mipmaps/generate=true")
        if new != text:
            path.write_text(new, encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--abi", choices=ABIS, default="arm64")
    parser.add_argument("--debug", action="store_true", help="Godot's debug template: `::` commands and frame times in logcat")
    parser.add_argument("--skip-rust", action="store_true", help="package the server and library built last time")
    parser.add_argument("--install", action="store_true", help="put it on the connected device")
    args = parser.parse_args()
    sdk, godot = Path(os.environ["ANDROID_HOME"]), os.environ["GODOT"]
    key = Path(os.environ.get("ANDROID_KEYSTORE", OUT / "demo.keystore"))
    OUT.mkdir(parents=True, exist_ok=True)
    if not key.exists():
        # A demo key for side-loading, not one to publish with.
        keytool = exe(Path(os.environ["JAVA_HOME"]) / "bin" / "keytool")
        run([keytool, "-genkeypair", "-keystore", key, "-storepass", "android", "-keypass", "android", "-alias",
             "androiddebugkey", "-keyalg", "RSA", "-keysize", "2048", "-validity", "10000", "-dname", "CN=Demo"])

    triple, _ = ABIS[args.abi]
    run(["cargo", "build", "-p", "client-ext"], cwd=ROOT)  # the editor loads the project with it while exporting
    if not args.skip_rust:
        build_rust(sdk, triple)
    stage(args.abi, built_in(triple))
    gradle_template(sdk)
    run([godot, "--headless", "--path", STAGE, "--import"])
    compress_textures()
    run([godot, "--headless", "--path", STAGE, "--import"])

    apk = OUT / f"last-neon-demo-{args.abi}{'-debug' if args.debug else ''}.apk"
    apk.unlink(missing_ok=True)
    kind = "DEBUG" if args.debug else "RELEASE"
    signing = {f"GODOT_ANDROID_KEYSTORE_{kind}_PATH": str(key), f"GODOT_ANDROID_KEYSTORE_{kind}_USER": "androiddebugkey",
               f"GODOT_ANDROID_KEYSTORE_{kind}_PASSWORD": "android"}
    # With a window, out of sight: shaders are compiled into the package by the graphics card, and without one Godot
    # skips that and says nothing. The phone would then compile them itself, for most of a minute at the first start.
    run([godot, "--rendering-method", "mobile", "--rendering-driver", "vulkan", "--windowed", "--position", "10000,10000",
         "--path", STAGE, "--export-debug" if args.debug else "--export-release", "Android", apk],
        env=os.environ | signing)
    if not apk.exists():
        sys.exit("Godot wrote no package; its output says why")
    run([exe(sdk / "platform-tools" / "adb"), "install", "-r", apk]) if args.install else None
    print(f"{apk} ({apk.stat().st_size / 1e6:.0f} MB)")


if __name__ == "__main__":
    main()
