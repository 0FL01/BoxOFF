#!/usr/bin/env python3
"""Fixtures only: skip/cadence/cost accounting plus original A13 parsers."""
import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("sample_light", Path(__file__).with_name("sample_light.py"))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class LightTests(unittest.TestCase):
    def sampler(self, interval):
        sampler = m.LightSampler(42, interval)
        sampler.stat = lambda errors: dict(start_ticks=7)
        sampler.drm = lambda errors: dict(clients=[], unidentified_fds=[], files_seen=0, read_failures=0)
        sampler.amd_devices = lambda errors: []
        return sampler

    def test_disabled_never_reads_smaps(self):
        reads = []
        def read(path, errors):
            reads.append(str(path))
            return ""
        with patch.object(m.a13, "read_text", side_effect=read):
            row = self.sampler(0).sample(0)
        self.assertFalse(any("smaps" in p for p in reads))
        self.assertIsNone(row["process"]["smaps_rollup_bytes"])
        self.assertFalse(row["pss_collection"]["attempted"])
        self.assertEqual(row["process_state"], "ok")
        self.assertIn("drm_fdinfo", row["component_costs"])
        self.assertGreater(row["sampler_cpu_ns"], 0)

    def test_low_cadence_no_forward_fill(self):
        sampler = self.sampler(30)
        with patch.object(m.a13, "read_text", return_value="Pss: 123 kB\n"):
            first, second = sampler.sample(0), sampler.sample(1)
            sampler.next_pss_ns = 0
            third = sampler.sample(2)
        self.assertEqual(first["process"]["smaps_rollup_bytes"]["Pss"], 123 * 1024)
        self.assertTrue(first["pss_collection"]["attempted"])
        self.assertIsNone(second["process"]["smaps_rollup_bytes"])
        self.assertNotIn("smaps_rollup", second["component_costs"])
        self.assertTrue(third["pss_collection"]["attempted"])

    def test_identity_change_discards_process(self):
        sampler = self.sampler(0)
        states = iter([dict(start_ticks=7), dict(start_ticks=8)])
        sampler.stat = lambda errors: next(states)
        with patch.object(m.a13, "read_text", return_value=""):
            row = sampler.sample(0)
        self.assertEqual(row["process_state"], "changed_during_sample")
        self.assertIsNone(row["process"])
        self.assertIsNone(row["drm_fdinfo"]["clients"])

    def test_pid_reuse_is_not_silently_followed(self):
        sampler = self.sampler(0)
        sampler.expected_start_ticks = 6
        with patch.object(m.a13, "read_text", return_value=""):
            row = sampler.sample(0)
        self.assertEqual(row["process_state"], "pid_reused")
        self.assertIsNone(row["process"])

    def manifest(self):
        return {"pid": 42, "process_state": "ok", "expected_start_ticks": 7,
                "drm_fdinfo": {"clients": [{"fd": 37, "device": "pci:0000:2d:00.0", "client_id": 7983, "driver": "amdgpu"}]}}

    def test_pinned_reads_only_selected_fd(self):
        sampler = m.LightSampler(42, drm_manifest=self.manifest())
        text = "drm-driver: amdgpu\ndrm-pdev: 0000:2d:00.0\ndrm-client-id: 7983\ndrm-total-vram: 16 KiB\n"
        with patch.object(m.a13, "read_text", return_value=text) as read:
            row = sampler.drm([])
        self.assertEqual(read.call_count, 1)
        self.assertEqual(str(read.call_args.args[0]), "/proc/42/fdinfo/37")
        self.assertEqual(row["clients"][0]["memory_regions"]["vram"]["requested_bytes"], 16384)
        self.assertTrue(row["new_clients_not_discovered"])

    def test_pinned_reuse_not_followed(self):
        sampler = m.LightSampler(42, drm_manifest=self.manifest())
        text = "drm-driver: amdgpu\ndrm-pdev: 0000:2d:00.0\ndrm-client-id: 123\n"
        errors = []
        with patch.object(m.a13, "read_text", return_value=text):
            row = sampler.drm(errors)
        self.assertIsNone(row["clients"])
        self.assertEqual(row["read_failures"], 1)
        self.assertEqual(errors[0]["error"], "PINNED_DRM_IDENTITY_MISSING_OR_CHANGED")

    def test_manifest_pid_mismatch_rejected(self):
        with self.assertRaises(ValueError):
            m.LightSampler(43, drm_manifest=self.manifest())


if __name__ == "__main__":
    unittest.main(verbosity=2)
