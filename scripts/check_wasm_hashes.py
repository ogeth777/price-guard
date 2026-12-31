#!/usr/bin/env python3
"""Verify that local release Wasm files match the public evidence manifest."""

import hashlib
import json
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
WASM_DIR = ROOT / "contracts/price_guard/target/wasm32v1-none/release"


def main() -> int:
    manifest = json.loads((ROOT / "demo/onchain-current.json").read_text(encoding="utf-8"))
    contracts = (
        ("price_guard", "price_guard"),
        ("lending_guard", "lending_guard"),
    )

    for wasm_name, manifest_key in contracts:
        wasm_path = WASM_DIR / f"{wasm_name}.wasm"
        if not wasm_path.is_file():
            print(f"Missing Wasm artifact: {wasm_path}", file=sys.stderr)
            return 1

        actual = hashlib.sha256(wasm_path.read_bytes()).hexdigest()
        expected = manifest[manifest_key]["wasm_hash"]
        if actual != expected:
            print(
                f"Wasm hash mismatch for {wasm_name}: expected {expected}, got {actual}",
                file=sys.stderr,
            )
            return 1
        print(f"{wasm_name}: {actual} matches demo/onchain-current.json")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
