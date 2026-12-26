"""Offline contract checks. Never start a node, wallet, pool or miner."""
from contextlib import redirect_stdout
import importlib.util
import io
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[2]
PROFILE = ROOT / "hbit-pool" / "official-node"
EXAMPLE = (PROFILE / "hacash.config.ini.example").read_text(encoding="utf-8")
SPEC = importlib.util.spec_from_file_location("hbit_db1", ROOT / "scripts" / "hbit-db1.py")
db1 = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(db1)


class ConfigTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        old = Path.cwd()
        os.chdir(temp.name)
        self.addCleanup(os.chdir, old)
        env = patch.object(db1.os, "environ", {})
        env.start()
        self.addCleanup(env.stop)
        self.path = Path("test.ini")
        # Deliberately synthetic. Ownership and the address checksum are never
        # inferred from a configuration file.
        self.example = EXAMPLE.replace("reward =", "reward = 1" + "A" * 33)

    def verify(self, text, prepare=False):
        self.path.write_text(text, encoding="utf-8")
        with redirect_stdout(io.StringIO()):
            db1.check_config(self.path, prepare)

    def test_blank_or_invalid_reward_refused(self):
        with self.assertRaises(ValueError):
            self.verify(EXAMPLE)
        with self.assertRaises(ValueError):
            self.verify(EXAMPLE.replace("reward =", "reward = not-an-address"))

    def test_only_new_mainnet_profile(self):
        self.verify(self.example)
        self.assertFalse(Path(db1.DATA).exists())
        for before, after in [
            ("listen_ip = 127.0.0.1", "listen_ip = 0.0.0.0"),
            ("listen_port = 8080", "listen_port = 8082"),
            ("listen_port = 8080", "listen = 8080"),
            ("debug_routes = false", "api_token = something"),
            ("debug_routes = false", "debug_routes = true"),
            ("chain_id = 0", "chain_id = 1"),
            ("chain_id = 0", ""),
            ("fast_sync = false", "fast_sync = true"),
            ("fast_sync = false", "fast_sync = 1"),
            ("fast_sync = false", "fast_sync = true\nfast_sync = false"),
            ("[miner]\nenable = true", "[miner]\nenable = false"),
            ("[diamond_miner]\nenable = false", "[diamond_miner]\nenable = true"),
            ("./hbit-mainnet-db1", "./old-db8"),
            ("[p2p]", "[engine]\n[p2p]"),
        ]:
            with self.subTest(after=after):
                with self.assertRaises(ValueError):
                    self.verify(self.example.replace(before, after))
        with patch.dict(db1.os.environ, {"HACASH_DATA_DIR": "old-db"}):
            with self.assertRaises(ValueError):
                self.verify(self.example, prepare=True)
        self.assertFalse(Path(db1.DATA).exists())

    def test_fresh_folder_and_restart_only(self):
        self.verify(self.example, prepare=True)
        data = Path(db1.DATA)
        (data / "state_v1").mkdir()
        self.verify(self.example, prepare=True)
        (data / "state_v8").mkdir()
        with self.assertRaises(ValueError):
            self.verify(self.example, prepare=True)
        self.assertTrue((data / "state_v8").exists())

    def test_foreign_folder_untouched(self):
        data = Path(db1.DATA)
        data.mkdir()
        (data / "block").mkdir()
        with self.assertRaises(ValueError):
            self.verify(self.example, prepare=True)
        self.assertEqual(list(data.iterdir()), [data / "block"])


class ReadinessTest(unittest.TestCase):
    def setUp(self):
        self.now = 1800000000
        self.height = 800000
        self.tip = "ab" * 32
        self.latest = {"height": self.height}
        self.first = {"height": 1, "hash": db1.BLOCK_ONE}
        self.intro = {"height": self.height, "hash": self.tip, "timestamp": self.now - 200}
        self.work = {"height": self.height + 1, "prevhash": self.tip, "block_intro": "ff",
                     "transaction_body_list": ["aa"], "coinbase_body": "aa", "mkrl_modify_list": []}
        self.responses = {
            "/query/latest": self.latest,
            "/query/block/intro?height=1": self.first,
            f"/query/block/intro?height={self.height}": self.intro,
            "/query/miner/pending?detail=true&transaction=true&stuff=true": self.work,
        }

    def probe(self):
        return db1.probe(self.responses.__getitem__, self.now)

    def test_recent_mainnet_template(self):
        self.assertEqual(self.probe(), (self.height, self.tip))

    def test_wrong_chain_stale_tip_or_invalid_job_blocks_start(self):
        for obj, change in [
            (self.latest, {"height": 0}),
            (self.latest, {"height": "800000"}),
            (self.first, {"hash": "00" * 32}),
            (self.intro, {"timestamp": self.now - 3601}),
            (self.intro, {"timestamp": self.now + 1}),
            (self.work, {"height": self.height}),
            (self.work, {"prevhash": "cd" * 32}),
            (self.work, {"transaction_body_list": []}),
            (self.work, {"coinbase_body": "bb"}),
            (self.work, {"mkrl_modify_list": None}),
            (self.work, {"block_intro": ""}),
        ]:
            with self.subTest(change=change), patch.dict(obj, change):
                with self.assertRaises(ValueError):
                    self.probe()

    @patch.object(db1.http.client, "HTTPConnection")
    def test_no_remote_or_redirect(self, connect):
        for base, limit in [("http://node:8080", "0"), ("https://127.0.0.1:8080", "1"), (db1.BASE, "-1")]:
            with self.assertRaises(ValueError):
                db1.wait(base, limit)
        connect.assert_not_called()
        response = connect.return_value.getresponse.return_value
        for status, body in [(302, b""), (200, b"{}"), (200, b"[]"), (200, b'{"ret":1}'),
                             (200, b'{"ret":false}'), (200, b"not-json")]:
            response.status = status
            response.read.return_value = body
            with self.assertRaises(ValueError):
                db1.get_local("/query/latest")
        response.status = 200
        response.read.return_value = b'{"ret":0,"height":800000}'
        self.assertEqual(db1.get_local("/query/latest")["height"], self.height)
        connect.assert_called_with("127.0.0.1", 8080, timeout=5)
        connect.return_value.request.assert_called_with("GET", "/query/latest")
        self.assertEqual(connect.call_count, connect.return_value.close.call_count)


class PackageTest(unittest.TestCase):
    def test_official_package_sources_and_executable_paths(self):
        workflow = (ROOT / ".github/workflows/release-pool.yml").read_text(encoding="utf-8")
        self.assertIn("repository: hacash/fullnode", workflow)
        self.assertIn("HBIT_NODE_COMMIT: a22f7622971c9f514d2798e6738b2d88303725c4", workflow)
        self.assertIn("cargo build --locked -p app --release --bin fullnode", workflow)
        self.assertNotIn("cp target/release/hacash", workflow)
        self.assertNotIn("deploy/node/hacash.config.ini", workflow)
        self.assertNotIn("deploy/systemd/hacash-node.service", workflow)
        self.assertIn("hbit-pool/official-node/hacash.config.ini.example", workflow)
        self.assertIn("hbit-pool/official-node/hacash-node.service", workflow)
        self.assertIn("NODE-SOURCE-COMMIT.txt", workflow)
        service = (PROFILE / "hacash-node.service").read_text(encoding="utf-8")
        self.assertIn("Environment=HACASH_DB_SYNC=1", service)
        self.assertIn("WorkingDirectory=/var/lib/hbit/node-db1", service)
        self.assertIn("ExecStart=/opt/hbit/bin/START-NODE.sh /etc/hbit/hacash-db1.config.ini", service)
        start = (ROOT / "scripts/hbit-db1-start.sh").read_text(encoding="utf-8")
        self.assertIn("export HACASH_DB_SYNC=1", start)
        self.assertLess(start.index("--prepare"), start.index('exec "$here/hacash"'))
        self.assertIn("unset HBIT_WALLET_PASSWORD HBIT_WALLET_PASSWORD_FILE", start)


if __name__ == "__main__":
    unittest.main()
