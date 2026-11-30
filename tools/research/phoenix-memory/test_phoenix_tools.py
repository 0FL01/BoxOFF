#!/usr/bin/env python3
"""CPU fixture tests; do not assert GPU hardware or title performance."""
import copy
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest


def module(name):
    folder = Path(__file__).parent
    if name in ("phoenix_summary", "phoenix_frec_check"):
        folder = folder / "test_support"
    spec = importlib.util.spec_from_file_location(name, folder / (name + ".py"))
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


sample = module("phoenix_sample")
summary = module("phoenix_summary")
frec_check = module("phoenix_frec_check")


def stat_text(start=123):
    fields = ["S"] + ["0"] * 49
    for index, value in ((7, 5), (9, 2), (11, 100), (12, 30), (17, 4), (19, start), (20, 8192), (21, 2)):
        fields[index] = str(value)
    return "77 (name ) with spaces) " + " ".join(fields)


def fdinfo(device="0000:03:00.0", client=7, extra=""):
    return f"drm-driver: amdgpu\ndrm-pdev: {device}\ndrm-client-id: {client}\n" + extra


class Fixtures(unittest.TestCase):
    def test_missing_and_units(self):
        data = sample.proc_bytes("Pss: 12 kB\nRss: 0 kB\nSwap: 9 frogs\n", ("Pss", "Rss", "Swap", "SwapPss"))
        self.assertEqual(data, {"Pss": 12288, "Rss": 0, "Swap": None, "SwapPss": None})
        self.assertIsNone(sample.quantity("1.5 MiB", {"MiB": 1024**2}))
        self.assertIsNone(sample.quantity("-4 KiB", {"KiB": 1024}))
        self.assertEqual(sample.quantity("42", {"": 1}), 42)

    def test_stat_comm_and_ticks(self):
        data = sample.parse_stat(stat_text())
        self.assertEqual((data["start_ticks"], data["minor_faults"], data["major_faults"]), (123, 5, 2))
        self.assertEqual((data["user_ticks"], data["system_ticks"], data["rss_pages"]), (100, 30, 2))
        self.assertIsNone(sample.parse_stat(None)["start_ticks"])
        self.assertNotIn("comm", data)

    def test_psi_missing_full_and_invalid(self):
        data = sample.parse_psi("some avg10=0.00 avg60=1.25 avg300=nan total=9\n")
        self.assertEqual(data["some"]["avg10_percent"], 0)
        self.assertEqual(data["some"]["avg60_percent"], 1.25)
        self.assertIsNone(data["some"]["avg300_percent"])
        self.assertIsNone(data["full"]["total_us"])

    def test_fdinfo_allocated_resident_alias_and_privacy(self):
        data = sample.parse_fdinfo(fdinfo(extra="drm-total-vram: 2 MiB\ndrm-resident-vram: 8 KiB\n"
            "drm-memory-vram: 8 KiB\ndrm-shared-vram: 1024\ndrm-engine-gfx: 123 ns\n"
            "drm-client-name: secret must not persist\n"))
        vram = data["memory_regions"]["vram"]
        self.assertEqual(vram["requested_bytes"], 2097152)
        self.assertEqual(vram["resident_bytes"], 8192)
        self.assertEqual(vram["shared_bytes"], 1024)
        self.assertIsNone(vram["active_bytes"])
        self.assertEqual(data["engine_busy_ns"]["gfx"], 123)
        self.assertEqual(data["raw_counters"]["drm-memory-vram"], {"value": 8, "unit": "KiB"})
        self.assertNotIn("secret", json.dumps(data))
        legacy = sample.parse_fdinfo(fdinfo(extra="drm-memory-vram: 1 MiB\n"))["memory_regions"]["vram"]
        self.assertEqual(legacy["resident_bytes"], 1048576)
        self.assertIsNone(legacy["requested_bytes"])
        conflict = sample.parse_fdinfo(fdinfo(extra="drm-resident-vram: 8 KiB\ndrm-memory-vram: 9 KiB\n"))
        self.assertEqual(conflict["memory_regions"]["vram"]["resident_bytes"], 8192)
        self.assertIn("resident_alias_disagrees:vram", conflict["parse_warnings"])

    def test_fdinfo_cycle_keys_are_not_memory(self):
        data = sample.parse_fdinfo(fdinfo(extra="drm-cycles-gfx: 100\ndrm-total-cycles-gfx: 250\n"
            "drm-memory-gtt: 7 unexpected\n"))
        self.assertNotIn("cycles-gfx", data["memory_regions"])
        self.assertEqual(data["raw_counters"]["drm-total-cycles-gfx"]["value"], 250)
        self.assertIsNone(data["memory_regions"]["gtt"]["resident_bytes"])
        self.assertIn("invalid_value_or_unit:drm-memory-gtt", data["parse_warnings"])

    def test_fdinfo_dedup_device_client_and_whole_snapshot(self):
        records = []
        for fd, device, client, size in ((3, "0000:03:00.0", 7, 8), (9, "0000:03:00.0", 7, 9),
                                         (10, "0000:04:00.0", 7, 16), (11, "0000:03:00.0", 8, 4)):
            row = sample.parse_fdinfo(fdinfo(device, client, f"drm-memory-vram: {size} KiB\n"))
            row.update(fd=fd, read_monotonic_ns=fd)
            records.append(row)
        unknown = copy.deepcopy(records[0])
        unknown.update(fd=12, device=None)
        clients, unidentified = sample.deduplicate_clients(records + [unknown, dict(unknown, fd=13)])
        self.assertEqual(len(clients), 3)
        self.assertEqual(clients[0]["fds"], [3, 9])
        self.assertTrue(clients[0]["duplicate_samples_differ"])
        self.assertEqual(clients[0]["memory_regions"]["vram"]["resident_bytes"], 8192)
        self.assertEqual(len(unidentified), 2)

    def test_fixture_filesystem_missing_counters_and_pci_dedup(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            def put(relative, text):
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
            put("proc/77/stat", stat_text())
            put("proc/77/status", "VmRSS: 16 kB\n")
            put("proc/77/fdinfo/3", fdinfo(extra="drm-memory-vram: 4 KiB\n"))
            put("proc/77/fdinfo/7", fdinfo(extra="drm-memory-vram: 4 KiB\n"))
            put("proc/meminfo", "MemTotal: 32 kB\n")
            put("sys/devices/0000:03:00.0/vendor", "0x1002\n")
            put("sys/devices/0000:03:00.0/mem_info_vram_used", "123\n")
            put("sys/devices/0000:03:00.0/gpu_busy_percent", "0\n")
            for node in ("card1", "renderD128"):
                path = root / "sys/class/drm" / node
                path.mkdir(parents=True)
                (path / "device").symlink_to(root / "sys/devices/0000:03:00.0", target_is_directory=True)
            collector = sample.Sampler(77, root / "proc", root / "sys")
            row = collector.sample(0)
            self.assertEqual(row["process_state"], "ok")
            self.assertIsNone(row["process"]["smaps_rollup_bytes"]["Pss"])
            self.assertEqual(len(row["drm_fdinfo"]["clients"]), 1)
            self.assertEqual(len(row["amd_devices"]), 1)
            self.assertEqual(row["amd_devices"][0]["counters"]["vram_used_bytes"], 123)
            self.assertEqual(row["amd_devices"][0]["counters"]["gpu_busy_percent"], 0)
            self.assertIsNone(row["amd_devices"][0]["counters"]["gtt_used_bytes"])
            self.assertGreaterEqual(row["t_end_monotonic_ns"], row["t_monotonic_ns"])
            put("proc/77/stat", stat_text(124))
            reused = collector.sample(1)
            self.assertEqual(reused["process_state"], "pid_reused")
            self.assertIsNone(reused["process"])
            self.assertIsNone(reused["drm_fdinfo"]["clients"])

    def test_summary_coverage_does_not_impute_or_total(self):
        base = {"schema": sample.SCHEMA, "record_type": "sample", "pid": 77, "process_state": "ok",
                "t_monotonic_ns": 1, "process": {"smaps_rollup_bytes": {"Pss": 1024}},
                "amd_devices": [], "drm_fdinfo": {"clients": [], "read_failures": 0}}
        next_row = copy.deepcopy(base)
        next_row.update(t_monotonic_ns=1000000001)
        next_row["process"]["smaps_rollup_bytes"]["Pss"] = None
        result = summary.summarize(io.StringIO("\n".join(json.dumps(x) for x in (base, next_row))))
        pss = result["metrics"]["process.smaps_rollup_bytes.Pss"]
        self.assertEqual((pss["observed_samples"], pss["missing_samples"], pss["sample_mean"]), (1, 1, 1024))
        self.assertIsNone(result["metrics"]["process.smaps_rollup_bytes.Swap"]["sample_mean"])
        self.assertNotIn("sum", result["metrics"]["process.smaps_rollup_bytes.Swap"])
        self.assertEqual(result["sample_span_s"], 1)
        self.assertNotIn("total_memory", result)
        with self.assertRaises(ValueError):
            summary.summarize(io.StringIO(json.dumps(base) + "\n{"))
        with self.assertRaises(ValueError):
            summary.summarize(io.StringIO(json.dumps(base) + "\n" + json.dumps(base)))

    def test_frec_availability_never_infers_gpu_time(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "autorun.txt").write_text("in the world at 12:00:00\n")
            trace = "100 present 1 0\n200 present 2 0\n"
            (root / "lat.txt").write_text(trace)
            result = frec_check.check(root)
            self.assertTrue(result["reader_required_inputs_available"])
            self.assertFalse(result["gpu_input_evidence_available"])
            self.assertNotIn("gpu_ms", result)
            trace += "1 period_ps 1000 0\n2 gpu 9 10\n3 gpuend 9 20\n4 reached 9 0\n5 execd 0 9\n"
            (root / "lat.txt").write_text(trace)
            result = frec_check.check(root)
            self.assertTrue(result["gpu_input_evidence_available"])
            self.assertTrue(result["all_observed_executes_have_gpu_pair"])
            (root / "lat.txt").write_text(trace + "6 execd 0 10\n")
            self.assertFalse(frec_check.check(root)["all_observed_executes_have_gpu_pair"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
