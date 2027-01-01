#!/usr/bin/env python3
"""Package the release binaries into asd-<version>-<target>.tar.gz.

    scripts/package-release.py <version> <target> <bin-dir> <out-dir>

The archive has one top-level directory, asd-<version>-<target>/, holding asd, asd-server, LICENSE, NOTICE and
README.md. Entries are sorted, owned by 0:0 and stamped with SOURCE_DATE_EPOCH (default 0), and the
gzip header carries no name or timestamp, so the same binaries always give the same archive. Prints
the archive path.
"""

import gzip
import io
import os
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BINARIES = ["asd", "asd-server"]
DOCS = ["LICENSE", "NOTICE", "README.md"]


def main() -> int:
    if len(sys.argv) != 5:
        print("usage: package-release.py <version> <target> <bin-dir> <out-dir>", file=sys.stderr)
        return 2
    version, target, bin_dir, out_dir = sys.argv[1:]
    name = f"asd-{version}-{target}"
    mtime = int(os.environ.get("SOURCE_DATE_EPOCH", "0"))

    # (archive path, source path, mode)
    entries = [(b, Path(bin_dir) / b, 0o755) for b in BINARIES]
    entries += [(d, ROOT / d, 0o644) for d in DOCS]
    entries.sort()
    missing = [str(src) for _, src, _ in entries if not src.is_file()]
    if missing:
        print(f"missing {', '.join(missing)}", file=sys.stderr)
        return 1

    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tf:

        def add(info: tarfile.TarInfo, data: bytes | None = None) -> None:
            info.mtime, info.uid, info.gid, info.uname, info.gname = mtime, 0, 0, "", ""
            tf.addfile(info, io.BytesIO(data) if data is not None else None)

        top = tarfile.TarInfo(name)
        top.type, top.mode = tarfile.DIRTYPE, 0o755
        add(top)
        for arc, src, mode in entries:
            data = src.read_bytes()
            info = tarfile.TarInfo(f"{name}/{arc}")
            info.size, info.mode = len(data), mode
            add(info, data)

    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"{name}.tar.gz"
    with open(path, "wb") as fh:
        with gzip.GzipFile(filename="", mode="wb", fileobj=fh, mtime=0, compresslevel=9) as gz:
            gz.write(buf.getvalue())
    print(path)
    return 0


if __name__ == "__main__":
    sys.exit(main())
