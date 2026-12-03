import hashlib
import json
import runpy
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import replay


class ReplayTest(unittest.TestCase):
    def test_workload_paths_follow_the_benchmark_installation_inside_the_guest(self):
        with patch.object(Path, "home", return_value=Path("/nonexistent-launcher-account")):
            api = runpy.run_path(str(replay.HERE / "replay.py"))
            if api["PORTABLE"]:
                self.assertEqual(api["QWEN"], replay.HERE / "qwen")
            else:
                self.assertEqual(api["QWEN"], replay.BENCHMARKS.parent / "basalt-nvme-current")
                self.assertNotIn("nonexistent-launcher-account", str(api["default_paths"]()["dq6"]))

    def test_original_matrix_and_token_streams(self):
        rows = list(replay.cases(replay.default_paths()))
        self.assertEqual(len(rows), 31)
        for row in rows:
            if row["suite"] == "deepseek-native":
                replay.validate_native(row["stock"], row["stock"])
                continue
            stock = row["stock"]
            command = row["command"]
            self.assertEqual(command[1], "--serve")
            self.assertNotIn("serve", command)
            expected = list(stock["command"])
            expected[0] = str((replay.NATIVE if row["suite"] == "deepseek-matched" else replay.QWEN) / "bin/basalt")
            expected[expected.index("--model") + 1] = str(replay.default_paths()[row["assets"][0]])
            if "--ple-file" in expected:
                expected[expected.index("--ple-file") + 1] = str(replay.default_paths()["ple"])
            self.assertEqual(command, expected)
            depth = stock["prompt_tokens"]
            prompt = replay.prompt(depth, row["suite"] == "deepseek-matched")
            self.assertEqual(len(prompt.split(",")), depth)
            if "prompt_tokens_sha256" in stock:
                self.assertEqual(hashlib.sha256(prompt.encode()).hexdigest(), stock["prompt_tokens_sha256"])
            protocol = row["old_protocol"].read_text()
            parsed = replay.parse_protocol(protocol, depth)
            self.assertEqual(parsed["output_tokens_sha256"], stock["output_tokens_sha256"])
            self.assertEqual(parsed["generated_tokens"], stock["generated_tokens"])
            self.assertEqual(parsed["prefill_ms"], stock["prefill_ms"])
            self.assertEqual(parsed["decode_ms"], stock["decode_ms"])

    def test_reject_incomplete_and_misdirected_native_work(self):
        ordinals = runpy.run_path(str(replay.HERE.parent / "evidence/cuda_device_order.py"))["model_ordinals"]
        pair = replay.PAIR.split(",")
        self.assertEqual(ordinals(pair, pair), "0,1")
        self.assertEqual(ordinals(pair[::-1], pair), "1,0")
        with self.assertRaises(ValueError):
            ordinals([pair[0], pair[0]], pair)
        with self.assertRaises(ValueError):
            ordinals(pair[:1], pair)
        native = next(r for r in replay.cases(replay.default_paths()) if r["id"] == "deepseek-prefill-64k")
        for change in ({"reused_tokens": 1}, {"prompt_tokens": 65536}, {"engine_tok_s": 0}):
            bad = json.loads(json.dumps(native["stock"]))
            bad["results"][0].update(change)
            with self.assertRaises(ValueError):
                replay.validate_native(bad, native["stock"])
        with self.assertRaises(ValueError):
            replay.parse_protocol("ERR driver failed\n", 16384)

    def test_pipe_drives_one_generation_and_quits(self):
        row = next(iter(replay.cases(replay.default_paths())))
        fixture = row["old_protocol"]
        child = (
            "import os,pathlib,sys; assert os.environ['CUDA_DEVICE_ORDER'] == 'PCI_BUS_ID'; "
            "assert sys.stdin.readline().strip() == 'GEN 256 temperature=0 7,8'; "
            "print(pathlib.Path(sys.argv[1]).read_text(), end='', flush=True); "
            "assert sys.stdin.readline().strip() == 'QUIT'"
        )
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp)
            replay.pipe_trial([sys.executable, "-c", child, str(fixture)], "7,8", output)
            self.assertEqual((output / "protocol.txt").read_text(), fixture.read_text())

    def test_standalone_native_child_and_missing_input(self):
        row = next(r for r in replay.cases(replay.default_paths()) if r["id"] == "deepseek-decode")
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            command = [sys.executable, "-c", "import os,pathlib,sys; assert os.environ['CUDA_DEVICE_ORDER'] == 'PCI_BUS_ID'; print(pathlib.Path(sys.argv[1]).read_text())",
                       str(replay.PRIOR / "deepseek-decode.json")]
            self.assertEqual(replay.native_trial(command, out, row["stock"]), row["stock"]["results"])
            result = out / "skipped"
            child = subprocess.run([sys.executable, str(replay.HERE / "replay.py"), "run", "--suite", "deepseek-native",
                                    "--deepseek", str(out / "missing"), "--driver", "mock", "--output", str(result)],
                                   capture_output=True, text=True)
            self.assertEqual(child.returncode, 1, child.stderr)
            self.assertTrue((result / "run.json").is_file())
            self.assertEqual(json.loads((result / "run.json").read_text())["engine_core_limit_bytes"], 0)
            self.assertTrue((result / "pins.json").is_file())
            skipped = [json.loads(line) for line in (result / "results.jsonl").read_text().splitlines()]
            self.assertEqual([r["status"] for r in skipped], ["unavailable"] * 3)
            self.assertTrue(all(r["reason"] == {"deepseek": "missing"} for r in skipped))

    def test_archived_inputs_pass_current_pins(self):
        self.assertEqual(replay.check_pins(), [])


if __name__ == "__main__":
    unittest.main()
