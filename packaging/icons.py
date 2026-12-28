#!/usr/bin/env python3
"""Makes the icon files from assets/icon.png. macOS only: it needs sips and iconutil.

The picture itself is drawn by the program:
PICTURES=/tmp/k cargo test -p kubatlas icon -- --ignored
"""
import pathlib
import shutil
import struct
import subprocess
import tempfile

assets = pathlib.Path(__file__).resolve().parent.parent / "assets"


def sized(size: int, to: pathlib.Path) -> bytes:
    command = ["sips", "-z", str(size), str(size), str(assets / "icon.png"), "--out", str(to)]
    subprocess.run(command, check=True, capture_output=True)
    return to.read_bytes()


with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    icons = folder / "kubatlas.iconset"
    icons.mkdir()
    for size in (16, 32, 128, 256, 512):
        sized(size, icons / f"icon_{size}x{size}.png")
        sized(size * 2, icons / f"icon_{size}x{size}@2x.png")
    target = assets / "kubatlas.icns"
    subprocess.run(["iconutil", "-c", "icns", str(icons), "-o", str(target)], check=True)

    # Windows: a list of PNG pictures behind a small table.
    sizes = (16, 24, 32, 48, 64, 128, 256)
    pictures = [sized(size, folder / f"{size}.png") for size in sizes]
    table, start = struct.pack("<HHH", 0, 1, len(sizes)), 6 + 16 * len(sizes)
    for size, picture in zip(sizes, pictures):
        edge = size % 256
        table += struct.pack("<BBBBHHII", edge, edge, 0, 0, 1, 32, len(picture), start)
        start += len(picture)
    (assets / "kubatlas.ico").write_bytes(table + b"".join(pictures))
    shutil.copy(folder / "256.png", assets / "icon-256.png")
