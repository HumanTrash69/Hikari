"""Build a Store upload with MakeAppx (Windows SDK) or makemsix (MSIX SDK)."""
from base64 import b64encode
from hashlib import sha256
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
from xml.etree import ElementTree as ET
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "target/store"
MANIFEST = ROOT / "installer/store/AppxManifest.xml"
TARGET = "x86_64-pc-windows-msvc" if os.name == "nt" else "x86_64-pc-windows-gnu"


def check_package(path, payload):
    with ZipFile(path) as archive:
        expected = {p.relative_to(payload).as_posix(): p for p in payload.rglob("*") if p.is_file()}
        entries = set(expected) | {"[Content_Types].xml", "AppxBlockMap.xml"}
        if set(archive.namelist()) != entries or len(archive.namelist()) != len(entries):
            raise ValueError("Unexpected package contents")
        blockmap = ET.fromstring(archive.read("AppxBlockMap.xml"))
        checked = set()
        for entry in blockmap.findall("{*}File"):
            name = entry.attrib["Name"].replace("\\", "/")
            data = archive.read(name)
            if data != expected[name].read_bytes() or len(data) != int(entry.attrib["Size"]):
                raise ValueError(f"Payload mismatch for {name}")
            hashes = [b64encode(sha256(data[i:i+65536]).digest()).decode()
                      for i in range(0, len(data), 65536)]
            if hashes != [b.attrib["Hash"] for b in entry.findall("{*}Block")]:
                raise ValueError(f"Incorrect block map for {name}")
            checked.add(name)
        if checked != set(expected):
            raise ValueError("Incomplete block map")


def build():
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"] + ".0"
    identity = ET.parse(MANIFEST).find("{*}Identity")
    if identity.get("Version") != version or identity.get("ProcessorArchitecture") != "x64":
        raise ValueError("Check package version and architecture in AppxManifest.xml")
    subprocess.run(["cargo", "build", "--locked", "--release", "--features", "store",
                    "--target-dir", OUTPUT, "--target", TARGET], cwd=ROOT, check=True)
    name = f"Hikari_{version}_x64.msix"
    with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
        payload = Path(tmp) / "payload"
        payload.mkdir()
        subprocess.run([sys.executable, "installer/icons.py", "--store-assets", payload / "Assets"],
                       cwd=ROOT, check=True)
        (payload / "Assets/ListingLogo.png").replace(OUTPUT / "ListingLogo.png")
        shutil.copyfile(OUTPUT / TARGET / "release/Hikari.exe", payload / "Hikari.exe")
        shutil.copyfile(MANIFEST, payload / "AppxManifest.xml")
        shutil.copyfile(ROOT / "LICENSE", payload / "LICENSE.txt")
        shutil.copyfile(ROOT / "THIRD-PARTY.txt", payload / "THIRD-PARTY.txt")
        package = Path(tmp) / name
        if os.name == "nt":
            cmd = ["makeappx.exe", "pack", "/d", payload, "/p", package]
        else:
            cmd = ["makemsix", "pack", "-d", payload, "-p", package]
        subprocess.run(cmd, check=True)
        check_package(package, payload)
        package.replace(OUTPUT / name)
    print(OUTPUT / name)


if __name__ == "__main__":
    build()
