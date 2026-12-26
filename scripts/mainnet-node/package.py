"""Package the pinned DB1 fullnode after a process-level offline API check."""
from pathlib import Path
import configparser
import hashlib
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
UPSTREAM = "a22f7622971c9f514d2798e6738b2d88303725c4"
WIN = os.name == "nt"
EXE = "fullnode.exe" if WIN else "fullnode"
PLATFORM = "windows-x64" if WIN else "linux-x86_64"


def smoke(exe, ini):
    config = configparser.ConfigParser(interpolation=None)
    config.read_string(ini)
    assert config["engine"]["data_dir"] == "./hacash_mainnet_db1"
    assert not config["engine"].getboolean("fast_sync")
    assert config["mint"]["chain_id"] == "0"
    assert config["p2p"]["listen_port"] == "0"
    assert not config["p2p"].getboolean("accept_nodes")
    assert len(config["p2p"]["boot_nodes"].split(",")) == 3
    assert config["server"]["listen_ip"] == "127.0.0.1"
    assert not config["server"].getboolean("debug_routes")
    for section in ("miner", "diamond_miner"):
        assert not config[section].getboolean("enable")
        assert "reward" not in config[section] and "bid_password" not in config[section]
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        local = folder / EXE
        shutil.copy2(exe, local)
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        config["server"]["listen_port"] = str(port)
        config["p2p"].update(boot_nodes="127.0.0.1:1", find_nodes="false", use_stable_nodes="false")
        with (folder / "hacash.config.ini").open("w", encoding="ascii") as out:
            config.write(out)
        env = {k:v for k,v in os.environ.items() if not k.startswith("HACASH_")}
        env["HACASH_DB_SYNC"] = "1"
        opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        with subprocess.Popen([str(local)], cwd=tmp, env=env) as proc:
            try:
                for _ in range(120):
                    if proc.poll() is not None:
                        raise RuntimeError("Node exited before its HTTP API started")
                    try:
                        with opener.open(f"http://127.0.0.1:{port}/status",timeout=1) as resp:
                            state = json.load(resp)
                        assert state["chain_id"] == 0 and state["height"] == 0 and state["peers"] == 0, state
                        print("Fresh DB1 node passed the isolated API check")
                        return
                    except OSError:
                        time.sleep(0.25)
                raise RuntimeError("No API")
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    proc.wait(timeout=15)


def main():
    source = Path(sys.argv[1]).resolve()
    assert subprocess.check_output(["git","-C",str(source),"rev-parse","HEAD"],text=True).strip() == UPSTREAM
    assert sys.argv[2] == "mainnet-v1.4.1-3" and __debug__
    exe = source / "target/release" / EXE
    ini = (ROOT / "mainnet-configs/hacash-db1.ini.example").read_text(encoding="ascii")
    smoke(exe, ini)
    out = ROOT / "dist-mainnet"
    out.mkdir(exist_ok=True)
    name = f"hacash-fullnode-{PLATFORM}"
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / name
        folder.mkdir()
        (folder / "bin").mkdir()
        shutil.copy2(exe, folder / "bin" / EXE)
        launcher = "START-NODE.bat" if WIN else "START-NODE.sh"
        shutil.copy2(Path(__file__).with_name(launcher), folder / launcher)
        (folder / launcher).chmod(0o755)
        shutil.copy2(Path(__file__).with_name("README.txt"), folder)
        (folder / "SOURCE-COMMIT.txt").write_text(UPSTREAM+"\n",encoding="ascii")
        (folder / "hacash-db1.ini").write_text(ini,encoding="ascii")
        archive = Path(shutil.make_archive(str(out / f"{name}-{sys.argv[2]}"),"zip" if WIN else "gztar",tmp,name))
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    Path(str(archive)+".sha256").write_bytes(f"{digest}  {archive.name}\n".encode("ascii"))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Package checks require Python assertions")
    main()
