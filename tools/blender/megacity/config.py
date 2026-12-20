"""The build's arguments and the district layout."""

import json
import sys
import tempfile
from pathlib import Path


OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
ONLY = sys.argv[sys.argv.index("--") + 2:]
LAYOUT = json.loads((OUT / "layout.json").read_text(encoding="utf8"))
CAT = LAYOUT["catalog"]
# Its own folder: the workbench may rebuild while a build by hand is still running.
TEX_DIR = Path(tempfile.mkdtemp(prefix="megacity_tex_"))
S = 256
