"""./formsculpt packs [bodies] [groom] [anatomy] [vision]: fetches a form3d data pack against its record in native/ into the data folder's packs
folder (FSC_PACKS, or packs/ in FSC_DATA_DIR or ~/Formsculpt), the same place the engine reads it from. The window and
agents fetch it on request through character_pack; this is the same step from the command line."""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "backend"))

from app.services import packs  # noqa: E402

RECORDS = {name: ROOT / "native" / f"form3d-{name}.json" for name in ("bodies", "groom", "anatomy", "vision")}


def main(argv: list[str]) -> int:
    names = argv or list(RECORDS)
    for name in names:
        if name not in RECORDS:
            print(f"[formsculpt] error: no data pack named {name}; known: {', '.join(RECORDS)}")
            return 1
        record = json.loads(RECORDS[name].read_text(encoding="utf-8"))
        try:
            packs.fetch(record, say=lambda text: print(f"[formsculpt] {text}", flush=True))
        except packs.PackError as error:
            print(f"[formsculpt] error: {error}")
            print(f"[formsculpt] set {packs.archive_env(record['library'])} to a local copy of {record['asset']} to install without the download")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
