"""Install only the verified 1.4.1 DB1 node in the miner build directory."""
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import sys
import tarfile
import urllib.request
import zipfile

from package import ROOT, UPSTREAM, WIN, PLATFORM, EXE, smoke

TAG = "mainnet-v1.4.1-3"
DIGESTS = {
    "linux-x86_64": "cfa304ca0c6a1f7682c24c653dfa8b86d9edaed208547a05a9173d7bf7993839",
    "windows-x64": "1bcb563d3b54064da4a1bb1bf70bf3e233f02b1b50d385a96a3375b25199650a",
}


def main():
    if not __debug__ or sys.platform not in ("linux", "win32"):
        raise RuntimeError("Stage requires Python assertions and a supported platform")
    name = f"hacash-fullnode-{PLATFORM}"
    ext = "zip" if WIN else "tar.gz"
    url = f"https://github.com/Moskyera/fullnodedev/releases/download/{TAG}/{name}-{TAG}.{ext}"
    if len(sys.argv) > 1:
        data = Path(sys.argv[1]).read_bytes()
    else:
        with urllib.request.urlopen(url, timeout=90) as response:
            data = response.read(16 * 1024 * 1024)
    if sha256(data).hexdigest() != DIGESTS[PLATFORM]:
        raise RuntimeError(f"Archive digest mismatch for {name}")
    binary = f"{name}/bin/{EXE}"
    source = f"{name}/SOURCE-COMMIT.txt"
    if WIN:
        with zipfile.ZipFile(BytesIO(data)) as archive:
            rev = archive.read(source)
            executable = archive.read(binary)
    else:
        with tarfile.open(fileobj=BytesIO(data), mode="r:gz") as archive:
            rev = archive.extractfile(source).read()
            executable = archive.extractfile(binary).read()
    if rev.decode("ascii").strip() != UPSTREAM:
        raise RuntimeError("Unexpected upstream source revision")
    path = ROOT / "target/release" / EXE
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(executable)
    path.chmod(0o755)
    smoke(path, (ROOT / "mainnet-configs/hacash-db1.ini.example").read_text(encoding="ascii"))
    print(f"Staged {path.name} from {TAG} ({UPSTREAM})")


if __name__ == "__main__":
    main()
