#!/usr/bin/env python3
"""Print a filtered directory map for a Godot + Rust game project."""

from __future__ import annotations

import argparse
import fnmatch
from dataclasses import dataclass
from pathlib import Path
from typing import List, Optional


# Directories that are usually generated, editor-specific, dependency, or documentation noise.
IGNORED_DIRS = {
    ".git", ".github", ".claude", ".godot", ".vscode", ".idea",
    "docs", "doc", "documentation",
    "target", "build", "dist", "out", "bin", "obj", "coverage",
    "node_modules", "vendor", "__pycache__",
    ".venv", "venv", "env", ".tox",
    ".pytest_cache", ".mypy_cache", ".ruff_cache", ".cache",
    "tmp", "temp", "logs",
}

# Godot's .import and .uid files are sidecar/editor metadata, not source assets.
# The remaining patterns catch common temporary files and OS/editor clutter.
IGNORED_FILE_PATTERNS = {
    "*.import", "*.uid",
    "*.tmp", "*.tmp.*", "*.temp", "*.temp.*",
    "*.bak", "*.bak.*", "*.old", "*.orig",
    "*.swp", "*.swo", "*~",
    "*.log", "*.log.*", "*.cache",
    "*.pyc", "*.pyo", "*.dmp", "*.stackdump",
    ".ds_store", "thumbs.db", "desktop.ini",
    ".#*", "#*#", "~$*",
}

# Files commonly used to define a Godot or Rust project, plus game assets.
INCLUDED_NAMES = {
    "project.godot", "export_presets.cfg", ".gdignore",
    "cargo.toml", "cargo.lock", "build.rs",
    "rust-toolchain", "rust-toolchain.toml", "rustfmt.toml", "clippy.toml",
    "readme", "license", "makefile", "justfile",
    ".gitignore", ".gitattributes", ".editorconfig",
}

INCLUDED_SUFFIXES = {
    # Godot scripts, scenes, resources, shaders, and extension manifests
    ".gd", ".gdshader", ".gdshaderinc", ".gdextension",
    ".tscn", ".scn", ".tres", ".res",

    # Rust source and project/config files
    ".rs", ".toml",

    # Game data/configuration often loaded by Godot
    ".cfg", ".ini", ".json", ".csv", ".yaml", ".yml", ".xml",
    ".translation", ".po", ".pot",

    # 2D/3D assets, audio, video, and fonts
    ".png", ".jpg", ".jpeg", ".webp", ".svg", ".bmp", ".tga", ".exr", ".hdr",
    ".wav", ".ogg", ".mp3", ".flac",
    ".ogv", ".webm", ".mp4",
    ".ttf", ".otf",
    ".glb", ".gltf", ".obj", ".fbx", ".dae", ".blend", ".stl",
}


@dataclass
class Entry:
    path: Path
    children: Optional[List["Entry"]] = None  # None means file; list means directory.


def is_relevant_file(path: Path) -> bool:
    name = path.name.casefold()

    if any(fnmatch.fnmatchcase(name, pattern) for pattern in IGNORED_FILE_PATTERNS):
        return False

    if name in INCLUDED_NAMES or name.startswith("readme.") or name.startswith("license."):
        return True

    return path.suffix.casefold() in INCLUDED_SUFFIXES


def scan_directory(directory: Path) -> List[Entry]:
    """Return only directories that contain at least one relevant descendant."""
    try:
        paths = sorted(
            directory.iterdir(),
            key=lambda p: (not p.is_dir(), p.name.casefold()),
        )
    except (PermissionError, OSError):
        return []

    result: List[Entry] = []

    for path in paths:
        # Avoid following symlinks (and possible loops / huge external directories).
        if path.is_symlink():
            continue

        name = path.name.casefold()

        if path.is_dir():
            if name in IGNORED_DIRS:
                continue

            children = scan_directory(path)
            if children:
                result.append(Entry(path=path, children=children))

        elif path.is_file() and is_relevant_file(path):
            result.append(Entry(path=path))

    return result


def render_tree(root: Path, entries: List[Entry]) -> str:
    lines = [f"{root.name or root.anchor}/"]

    def add_entries(items: List[Entry], prefix: str = "") -> None:
        for index, item in enumerate(items):
            is_last = index == len(items) - 1
            branch = "└── " if is_last else "├── "
            is_directory = item.children is not None
            label = item.path.name + ("/" if is_directory else "")
            lines.append(prefix + branch + label)

            if item.children:
                next_prefix = prefix + ("    " if is_last else "│   ")
                add_entries(item.children, next_prefix)

    add_entries(entries)
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Create a filtered Godot + Rust project directory map."
    )
    parser.add_argument(
        "root", nargs="?", type=Path, default=Path("."),
        help="project directory to scan (default: current directory)",
    )
    parser.add_argument(
        "-o", "--output", type=Path,
        help="also write the map to this text file instead of printing it",
    )
    args = parser.parse_args()

    root = args.root.expanduser().resolve()
    if not root.is_dir():
        parser.error(f"not a directory: {root}")

    tree = render_tree(root, scan_directory(root))

    if args.output:
        output = args.output.expanduser()
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(tree + "\n", encoding="utf-8")
        print(f"Project map written to: {output.resolve()}")
    else:
        print(tree)

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
