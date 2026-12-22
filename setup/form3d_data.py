"""./formsculpt packs [NAME...]: fetches form3d data packs against their records in native/ into the data folder's packs
folder (FSC_PACKS, or packs/ in FSC_DATA_DIR or ~/Formsculpt), the same place the engine reads them from. The window and
agents fetch one on request through character_pack; this is the same step from the command line. With no name it lists
them with their sizes and fetches nothing; `remove NAME...` deletes them."""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "backend"))

from app.services import packs  # noqa: E402

RECORDS = {name: ROOT / "native" / f"form3d-{name}.json" for name in ("basemeshes", "groom", "poses", "bodies", "gnm", "ellie", "anatomy", "vision")}


def main(argv: list[str]) -> int:
    for name in packs.drop_withdrawn():
        print(f"[formsculpt] {name} was withdrawn and is deleted")
    if not argv:
        for name, path in RECORDS.items():
            record = json.loads(path.read_text(encoding="utf-8"))
            print(f"[formsculpt] {name:11} {record['bytes'] / 1e6:7.1f} MB  {'installed' if packs.installed(record) else 'not installed'}")
        return 0
    removing = argv[0] == "remove"
    names = argv[1:] if removing else argv
    for name in names:
        if name not in RECORDS:
            print(f"[formsculpt] error: no data pack named {name}; known: {', '.join(RECORDS)}")
            return 1
        record = json.loads(RECORDS[name].read_text(encoding="utf-8"))
        if removing:
            print(f"[formsculpt] {name}: {packs.remove(record) / 1e6:.1f} MB freed")
            continue
        try:
            packs.fetch(record, say=lambda text: print(f"[formsculpt] {text}", flush=True))
        except packs.PackError as error:
            print(f"[formsculpt] error: {error}")
            print(f"[formsculpt] set {packs.archive_env(record['library'])} to a local copy of {record['asset']} to install without the download")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
