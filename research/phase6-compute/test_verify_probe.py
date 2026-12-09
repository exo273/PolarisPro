import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SHADERS = ROOT / "crates/polaris-linux/src/shaders"
LINUX_LADDER_REV = "dae7a50bf2e5c988092a8ba45f8f1b03eadf8dcf"


def verify(variant, *args):
    return subprocess.run(
        [sys.executable, "-B", str(HERE / "verify_probe.py"), variant, *map(str, args)],
        cwd=HERE, capture_output=True, text=True, timeout=5,
    )


def blob_at_revision(path):
    return subprocess.check_output(
        ["git", "show", f"{LINUX_LADDER_REV}:{path.relative_to(ROOT).as_posix()}"],
        cwd=ROOT,
    )


class VerifyProbeTest(unittest.TestCase):
    def test_verifies_three_real_linux_probes_against_archived_git_blobs(self):
        for variant, stem, label, signature, size in (
            ("flat", "probe-gfx803", "N2", "0x4b495100", 32),
            ("mubuf", "probe-gfx803-mubuf", "N3", "0x4b495101", 36),
            ("smem", "probe-gfx803-smem", "N4", "0x4b495102", 32),
        ):
            with self.subTest(variant=variant):
                result = verify(variant)
                self.assertEqual(result.returncode, 0, result.stderr)
                report = json.loads(result.stdout)
                self.assertEqual(report["artifact"], "raw-gcn-isa")
                self.assertEqual(report["target"], "gfx803")
                self.assertEqual(report["bytes"], size)
                self.assertEqual(report["binary_sha256"], hashlib.sha256(
                    blob_at_revision(SHADERS / (stem + ".bin"))).hexdigest())
                self.assertEqual(report["source_sha256"], hashlib.sha256(
                    blob_at_revision(SHADERS / (stem + ".s"))).hexdigest())
                self.assertEqual(report["evidence"]["stage"], label)
                self.assertEqual(report["evidence"]["run"], "20261204-233315")
                self.assertEqual(report["evidence"]["expected_signature"], signature)
                self.assertEqual(report["evidence"]["platform"], "Linux VFIO")
                self.assertEqual(report["evidence"]["pass_criteria"], {
                    "signature": signature,
                    "guard_unchanged": "0xcafedead",
                    "fence": {"N2": "0x52", "N3": "0x53", "N4": "0x54"}[label],
                    "ring_read_pointer": "equals-published-write-pointer",
                })
                self.assertFalse(report["macos_hardware_validated"])

    def assertRejected(self, result, reason):
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertIn(reason, result.stderr)

    def test_verifies_explicit_archived_candidate_paths(self):
        with tempfile.TemporaryDirectory() as temp:
            source, binary = (Path(temp) / name for name in ("candidate.s", "candidate.bin"))
            source.write_bytes(blob_at_revision(SHADERS / "probe-gfx803.s"))
            binary.write_bytes(blob_at_revision(SHADERS / "probe-gfx803.bin"))
            result = verify("flat", "--source", source, "--binary", binary)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout)["variant"], "flat")

    def test_rejects_same_size_modified_isa(self):
        baseline = blob_at_revision(SHADERS / "probe-gfx803.bin")
        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / "mutated.bin"
            binary.write_bytes(bytes([baseline[0] ^ 1]) + baseline[1:])
            self.assertRejected(verify("flat", "--binary", binary), "SHA-256 del binario")

    def test_rejects_truncated_or_extended_isa(self):
        baseline = blob_at_revision(SHADERS / "probe-gfx803.bin")
        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / "resized.bin"
            for data in (baseline[:-1], baseline + b"\0"):
                with self.subTest(size=len(data)):
                    binary.write_bytes(data)
                    self.assertRejected(verify("flat", "--binary", binary), "tamaño incorrecto")

    def test_rejects_different_probe_with_same_size(self):
        result = verify("flat", "--binary", SHADERS / "probe-gfx803-smem.bin")
        self.assertRejected(result, "SHA-256 del binario")

    def test_rejects_changed_source_with_correct_binary(self):
        baseline = blob_at_revision(SHADERS / "probe-gfx803.s")
        with tempfile.TemporaryDirectory() as temp:
            source = Path(temp) / "changed.s"
            source.write_bytes(baseline.replace(b"s_waitcnt", b"s_barrier"))
            self.assertRejected(verify("flat", "--source", source), "SHA-256 del fuente")

    def test_rejects_missing_candidate_without_evidence(self):
        with tempfile.TemporaryDirectory() as temp:
            self.assertRejected(verify("flat", "--binary", Path(temp) / "missing.bin"), "missing.bin")

    def test_does_not_accept_the_nonterminating_probe(self):
        result = verify("loop")
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertEqual(result.stdout, "")


if __name__ == "__main__":
    unittest.main()
