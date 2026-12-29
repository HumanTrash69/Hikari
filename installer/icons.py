"""Run from the repository root to regenerate the embedded icons and README logo."""
import argparse
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import zlib

def chunk(name, data):
    return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))

def png(dib, n):
    # Convert bottom-up BGRA to top-down RGBA without changing alpha.
    pixels = bytearray(dib[40:40 + n * n * 4])
    pixels[0::4], pixels[2::4] = pixels[2::4], pixels[0::4]
    stride = 4 * n
    rows = b"".join(b"\0" + pixels[y:y + stride] for y in reversed(range(0, len(pixels), stride)))
    header = struct.pack(">IIBBBBB", n, n, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))

parser = argparse.ArgumentParser()
parser.add_argument("--store-assets", type=Path)
assets = parser.parse_args().store_assets

with tempfile.TemporaryDirectory() as temp:
    exe = Path(temp) / ("icon.exe" if os.name == "nt" else "icon")
    subprocess.run(["rustc", "-O", "installer/icon.rs", "-o", exe], check=True)
    raw = subprocess.check_output([exe, "--store"] if assets else [exe])

images = []
while raw:
    n = struct.unpack_from("<I", raw, 4)[0]
    size = 40 + 4 * n * (n + (n + 31) // 32)
    dib, raw = raw[:size], raw[size:]
    if assets:
        assets.mkdir(parents=True, exist_ok=True)
        name = {44: "Square44x44Logo", 50: "StoreLogo", 150: "Square150x150Logo", 300: "ListingLogo"}[n]
        (assets / (name + ".png")).write_bytes(png(dib, n))
        continue
    images.append((n, png(dib, n) if n >= 128 else dib))

if assets:
    raise SystemExit(0)

directory = struct.pack("<HHH", 0, 1, len(images))
offset = 6 + 16 * len(images)
for n, data in images:
    directory += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(data), offset)
    offset += len(data)
Path("installer/Hikari.ico").write_bytes(directory + b"".join(d for _, d in images))
Path("assets/Hikari.png").write_bytes(images[-1][1])
