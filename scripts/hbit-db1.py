"""Configuration and local readiness checks for the official DB1 node in HBIT."""
import argparse
import http.client
import json
import os
from pathlib import Path
import re
import sys
import time


BASE = "http://127.0.0.1:8080"
BLOCK_ONE = "001e231cb03f9938d54f04407797b8188f0375eb10f0bcb426dccae87dcadb56"
DATA = "./hbit-mainnet-db1"
EXPECTED = {
    "engine": {"data_dir": DATA, "fast_sync": "false"},
    "p2p": {"listen_ip": "0.0.0.0", "listen_port": "3337", "boot_nodes": None},
    "server": {"enable": "true", "listen_ip": "127.0.0.1", "listen_port": "8080", "debug_routes": "false"},
    "mint": {"chain_id": "0", "diamond_form": "true"},
    "miner": {"enable": "true", "reward": None, "message": "HBIT"},
    "diamond_miner": {"enable": "false"},
}


def check_config(path, prepare=False):
    if "HACASH_DATA_DIR" in os.environ:
        raise ValueError("Unset HACASH_DATA_DIR. The HBIT node requires a dedicated DB1 folder.")
    if path.is_symlink() or not path.is_file():
        raise ValueError("Use a regular DB1 config and a separate local data directory.")
    # Accept only the simple, complete archive profile. Do not silently reinterpret
    # a legacy DB8 file, duplicate keys, quoted overrides or a non-local API.
    values = {}
    section = None
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith((";", "#")):
            continue
        if line.startswith("[") and line.endswith("]"):
            section = line[1:-1]
            if section not in EXPECTED or section in values:
                raise ValueError("Unknown or duplicate section. Start with the packaged DB1 example.")
            values[section] = {}
            continue
        key, sep, value = line.partition("=")
        key = key.strip()
        if not sep or section is None or key in values[section]:
            raise ValueError("Invalid or duplicated configuration entry.")
        values[section][key] = value.strip()
    if set(values) != set(EXPECTED):
        raise ValueError("Incomplete DB1 configuration. Start with the packaged example.")
    for name, required in EXPECTED.items():
        if set(values[name]) != set(required):
            raise ValueError(f"Unexpected or missing key in [{name}]. Use the DB1 example.")
        for key, wanted in required.items():
            if wanted is not None and values[name][key] != wanted:
                raise ValueError(f"Set [{name}] {key} = {wanted} for this package.")
    if not values["p2p"]["boot_nodes"]:
        raise ValueError("The node needs boot peers to start a fresh synchronization.")
    reward = values["miner"]["reward"]
    if not re.fullmatch(r"[1-9A-HJ-NP-Za-km-z]{26,35}", reward):
        raise ValueError("Set [miner] reward to your own public mainnet address before starting.")
    # The official node validates the full address. Never infer ownership here.
    check_directory(Path(DATA), prepare)
    print("DB1 configuration checked. Compare [miner] reward with your own public wallet address.")


def check_directory(root, prepare):
    # The node can automatically migrate other state versions. Refuse them
    # before the binary can touch a previous installation or a linked folder.
    if root.is_symlink() or (root.exists() and not root.is_dir()):
        raise ValueError("Use a separate local DB1 directory.")
    marker = root / ".hbit-mainnet-db1-sync"
    if root.exists():
        for item in root.iterdir():
            if item.is_symlink() or (item.name.startswith("state_v") and item.name != "state_v1"):
                raise ValueError("Unexpected links or database version in the HBIT data folder.")
            if not marker.is_file():
                raise ValueError("This nonempty folder belongs to another installation. Start in a fresh directory.")
    if prepare and not marker.exists():
        root.mkdir(mode=0o700, exist_ok=True)
        marker.touch(mode=0o600, exist_ok=False)


def get_local(path):
    # Direct connection only. No proxy, redirects, credentials or outside URLs.
    conn = http.client.HTTPConnection("127.0.0.1", 8080, timeout=5)
    try:
        conn.request("GET", path)
        response = conn.getresponse()
        if response.status != 200:
            raise ValueError("Local API is not ready.")
        limit = 4 * 1024 * 1024
        raw = response.read(limit + 1)
        if len(raw) > limit:
            raise ValueError("Oversized node response.")
        data = json.loads(raw)
        if not isinstance(data, dict) or type(data.get("ret")) is not int or data["ret"] != 0:
            raise ValueError("Local API refused the request. Check node sync and [miner] settings.")
        return data
    finally:
        conn.close()


def probe(query, now):
    height = query("/query/latest").get("height")
    if type(height) is not int or height < 738654:
        raise ValueError("Waiting for mainnet synchronization.")
    first = query("/query/block/intro?height=1")
    if first.get("height") != 1 or str(first.get("hash")).lower() != BLOCK_ONE:
        raise ValueError("Cannot verify mainnet block 1.")
    tip = query(f"/query/block/intro?height={height}")
    ts = tip.get("timestamp")
    if (tip.get("height") != height or type(ts) is not int or not 0 <= now - ts <= 3600
            or not isinstance(tip.get("hash"), str) or not re.fullmatch(r"[a-fA-F0-9]{64}", tip["hash"])):
        raise ValueError("Local tip is missing or stale. Check synchronization and the system clock.")
    job = query("/query/miner/pending?detail=true&transaction=true&stuff=true")
    bodies, siblings = job.get("transaction_body_list"), job.get("mkrl_modify_list")
    if (job.get("height") != height + 1 or job.get("prevhash") != tip["hash"]
            or not isinstance(bodies, list) or not bodies or not isinstance(siblings, list)
            or not job.get("block_intro") or not job.get("coinbase_body")
            or bodies[0] != job["coinbase_body"]):
        raise ValueError("The node has not served a template for this tip yet.")
    return height, tip["hash"]


def wait(base, limit):
    if base.rstrip("/") != BASE or not re.fullmatch(r"[0-9]+", limit):
        raise ValueError("Expected http://127.0.0.1:8080 and a non-negative timeout in seconds.")
    limit = int(limit)
    started = time.monotonic()
    while True:
        try:
            height, block = probe(get_local, int(time.time()))
            print(f"Mainnet block {height} {block}. Local node is serving work.")
            return
        except (ValueError, OSError, http.client.HTTPException) as exc:
            if limit and time.monotonic() - started >= limit:
                raise ValueError("Node not ready before the timeout. Check the node log.") from exc
            print(f"Waiting for the local node. {exc}", file=sys.stderr)
            time.sleep(10)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", type=Path)
    mode.add_argument("--prepare", type=Path)
    mode.add_argument("--wait", nargs=2, metavar=("NODE", "SECONDS"))
    args = parser.parse_args()
    try:
        if args.check or args.prepare:
            check_config(args.check or args.prepare, prepare=bool(args.prepare))
        else:
            wait(*args.wait)
    except (OSError, ValueError) as error:
        sys.exit(str(error))
