"""Compare the Makoto dispatch and diagnostic codecs with a local Iroha Rust build."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def artifacts(deps):
    """Use one build's matched Rust crate pair, including its retained source identity."""
    index = deps.parent / ".fingerprint"
    norito_builds = {p.read_text().strip(): p.parent for p in index.glob("norito-*/lib-norito")}
    for lib in sorted(deps.glob("libiroha_version-*.rlib"), key=lambda p: p.stat().st_mtime, reverse=True):
        fingerprint = index / lib.stem.removeprefix("lib") / "lib-iroha_version.json"
        if not fingerprint.is_file():
            continue
        depinfo = deps / (lib.stem.removeprefix("lib") + ".d")
        if not depinfo.is_file() or "crates/iroha_version/src/lib.rs" not in depinfo.read_text():
            continue
        for _, name, _, digest in json.loads(fingerprint.read_text())["deps"]:
            if name == "norito" and (directory := norito_builds.get(digest.to_bytes(8, "little").hex())):
                codec = deps / ("lib" + directory.name + ".rlib")
                if codec.is_file():
                    return lib, codec
    raise ValueError("build iroha_version in the Iroha workspace before running the comparison")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--deps", type=Path, required=True)
    parser.add_argument("--kamotsu", type=Path, required=True)
    args = parser.parse_args()
    deps = args.deps.resolve()
    crate, codec = artifacts(deps)
    with tempfile.TemporaryDirectory(prefix="iroha-version-parity-") as temp:
        root = Path(temp).resolve()
        subprocess.run(["rustc", "--edition=2024", HERE / "reference.rs", "--extern",
                        f"iroha_version={crate}", "--extern", f"norito={codec}", "-L",
                        f"dependency={deps}", "-o", root / "reference"], check=True)
        (root / "src").mkdir()
        (root / "src/main.mkt").write_bytes((HERE / "driver.mkt").read_bytes())
        path = json.dumps(os.path.relpath(HERE.parent, root))
        norito = json.dumps(os.path.relpath(HERE.parent.parent / "norito", root))
        (root / "Kamotsu.toml").write_text(
            '[package]\nname = "version_parity"\nversion = "0.1.0"\nedition = "2027"\n'
            '[toolchain]\nmakoto = "0.1.0"\n[capabilities]\nio = true\n[dependencies]\n'
            f'iroha_version = {{ path = {path} }}\nnorito = {{ path = {norito} }}\n'
        )
        subprocess.run([args.kamotsu.resolve(), "build"], cwd=root, check=True)
        stream = subprocess.check_output([root / "reference"])
        rows = int(subprocess.check_output([root / "target/debug/version_parity"], input=stream))
        if rows < 300:
            raise AssertionError(f"incomplete stream with {rows} cases")
        print(f"{rows} dispatch and diagnostic cases matched Iroha Rust.")


if __name__ == "__main__":
    main()
