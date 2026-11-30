#!/usr/bin/env python3
"""A13-compatible telemetry: fdinfo/sysfs/status/PSI at 1 Hz, PSS opt-in.

Default --pss-interval 0 does NOT read smaps_rollup. Nonzero intervals sample PSS
at startup and then at most once per interval, never carry stale PSS into rows.
Source parsers/DRM deduplication come from the unchanged local A13 core; see README.md.
"""
import argparse
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import signal
import sys
import time

BASE = Path(__file__).resolve().with_name("phoenix_sample.py")
spec = importlib.util.spec_from_file_location("a13_sample", BASE)
a13 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a13)


class LightSampler(a13.Sampler):
    def __init__(self, pid, pss_interval=0, drm_manifest=None, **kwargs):
        super().__init__(pid, **kwargs)
        self.pss_interval_ns = round(pss_interval * 1e9)
        self.next_pss_ns = 0
        self.pinned = None
        if drm_manifest is not None:
            if drm_manifest.get("pid") != pid or drm_manifest.get("process_state") != "ok":
                raise ValueError("DRM manifest must be an ok sample of this exact PID")
            self.expected_start_ticks = drm_manifest["expected_start_ticks"]
            if self.expected_start_ticks is None:
                raise ValueError("DRM manifest needs start_ticks")
            clients = (drm_manifest.get("drm_fdinfo") or {}).get("clients")
            if not clients or any(c.get("device") is None or c.get("client_id") is None for c in clients):
                raise ValueError("DRM manifest needs identified clients")
            self.pinned = [{key: c[key] for key in ("fd", "device", "client_id", "driver")} for c in clients]
            if len({(c["device"], c["client_id"]) for c in self.pinned}) != len(self.pinned):
                raise ValueError("DRM manifest clients must already be deduplicated")

    def drm(self, errors):
        if self.pinned is None:
            return super().drm(errors)
        records, failures = [], 0
        for pin in self.pinned:
            path = self.process / "fdinfo" / str(pin["fd"])
            text = a13.read_text(path, errors)
            record = a13.parse_fdinfo(text) if text is not None else None
            if record is None or any(record[key] != pin[key] for key in ("device", "client_id", "driver")):
                errors.append({"source": str(path), "error": "PINNED_DRM_IDENTITY_MISSING_OR_CHANGED"})
                failures += 1
                continue
            record["fd"] = pin["fd"]
            record["read_monotonic_ns"] = time.monotonic_ns()
            records.append(record)
        clients, unidentified = a13.deduplicate_clients(records)
        return {"clients": clients if len(records) == len(self.pinned) else None,
                "unidentified_fds": unidentified, "files_seen": len(self.pinned),
                "read_failures": failures, "pinned_only": True,
                "new_clients_not_discovered": True}

    def sample(self, sequence):
        started, cpu0 = time.monotonic_ns(), time.process_time_ns()
        errors, costs = [], {}

        def timed(name, function):
            wall0, proc0 = time.monotonic_ns(), time.process_time_ns()
            value = function()
            costs[name] = {"wall_ns": time.monotonic_ns() - wall0,
                           "sampler_cpu_ns": time.process_time_ns() - proc0}
            return value

        before = timed("identity_before", lambda: self.stat(errors))
        if self.expected_start_ticks is None:
            self.expected_start_ticks = before["start_ticks"]
        identity_ok = self.expected_start_ticks is not None and before["start_ticks"] == self.expected_start_ticks
        process = None
        drm = {"clients": None, "unidentified_fds": None, "files_seen": None, "read_failures": None}
        pss = {"attempted": False, "reason": "disabled" if not self.pss_interval_ns else "not_due"}
        if identity_ok:
            status = timed("status", lambda: a13.proc_bytes(a13.read_text(self.process / "status", errors), a13.STATUS_KEYS))
            smaps = None
            if self.pss_interval_ns and started >= self.next_pss_ns:
                pss = {"attempted": True, "reason": "scheduled", "start_monotonic_ns": time.monotonic_ns()}
                smaps = timed("smaps_rollup", lambda: a13.proc_bytes(a13.read_text(self.process / "smaps_rollup", errors), a13.SMAPS_KEYS))
                pss["end_monotonic_ns"] = time.monotonic_ns()
                self.next_pss_ns = pss["end_monotonic_ns"] + self.pss_interval_ns
            process = {"smaps_rollup_bytes": smaps, "status_bytes": status, "stat": before}
            drm = timed("drm_fdinfo", lambda: self.drm(errors))
        host = timed("host_meminfo_psi", lambda: {
            "meminfo_bytes": a13.proc_bytes(a13.read_text(self.proc / "meminfo", errors), a13.MEMINFO_KEYS),
            "psi": {kind: a13.parse_psi(a13.read_text(self.proc / "pressure" / kind, errors))
                    for kind in ("cpu", "memory", "io")}})
        amd = timed("amd_sysfs", lambda: self.amd_devices(errors))
        after = timed("identity_after", lambda: self.stat(errors))
        if before["start_ticks"] is None or after["start_ticks"] is None:
            state = "exited_or_unreadable"
        elif before["start_ticks"] != after["start_ticks"]:
            state = "changed_during_sample"
        elif not identity_ok:
            state = "pid_reused"
        else:
            state = "ok"
        if state != "ok":
            process = None
            drm = {"clients": None, "unidentified_fds": None, "files_seen": None, "read_failures": None}
        ended = time.monotonic_ns()
        return {"record_type": "sample", "schema": a13.SCHEMA, "sequence": sequence, "pid": self.pid,
                "t_monotonic_ns": started, "t_end_monotonic_ns": ended, "collection_ns": ended - started,
                "sampler_cpu_ns": time.process_time_ns() - cpu0, "component_costs": costs,
                "pss_collection": pss, "expected_start_ticks": self.expected_start_ticks,
                "observed_start_ticks": after["start_ticks"], "process_state": state,
                "process": process, "host": host, "amd_devices": amd, "drm_fdinfo": drm, "errors": errors}


def nonnegative(value):
    number = float(value)
    if not math.isfinite(number) or number < 0:
        raise argparse.ArgumentTypeError("must be finite and >= 0")
    return number


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pid", required=True, type=a13.positive_int)
    parser.add_argument("--interval", default=1, type=a13.positive_float)
    parser.add_argument("--pss-interval", default=0, type=nonnegative,
                        help="seconds between expensive PSS reads; 0 disables (default)")
    parser.add_argument("--drm-manifest", help="prior same-PID JSONL ok sample: pin its clients, skip full FD scans")
    parser.add_argument("--duration", type=a13.positive_float)
    parser.add_argument("--samples", type=a13.positive_int)
    parser.add_argument("--out", default="-")
    args = parser.parse_args()
    manifest = None
    if args.drm_manifest:
        with open(args.drm_manifest, encoding="utf-8") as source:
            manifest = next((row for line in source if line.strip()
                             if (row := json.loads(line)).get("record_type") == "sample"), None)
        if manifest is None:
            raise ValueError("DRM manifest contains no sample")
    sampler = LightSampler(args.pid, args.pss_interval, manifest)
    output = sys.stdout if args.out == "-" else open(args.out, "x", encoding="utf-8", buffering=1)
    stop = [False]
    for sig in (signal.SIGINT, signal.SIGTERM):
        signal.signal(sig, lambda *_: stop.__setitem__(0, True))
    started, count, missed = time.monotonic(), 0, 0
    deadline = started
    reason = "stopped"

    def emit(row):
        print(json.dumps(row, separators=(",", ":"), allow_nan=False), file=output, flush=True)

    try:
        emit({"record_type": "metadata", "schema": a13.SCHEMA, "pid": args.pid,
              "t_monotonic_ns": time.monotonic_ns(), "wall_time_unix_ns": time.time_ns(),
              "clock": "CLOCK_MONOTONIC", "boot_id": Path("/proc/sys/kernel/random/boot_id").read_text().strip(),
              "interval_s": args.interval, "pss_interval_s": args.pss_interval,
              "drm_mode": "pinned_clients_no_new_discovery" if manifest is not None else "full_fd_scan",
              "drm_manifest": args.drm_manifest,
              "drm_manifest_sha256": hashlib.sha256(Path(args.drm_manifest).read_bytes()).hexdigest() if args.drm_manifest else None,
              "pss_contract": "null when disabled/not due; never forward-filled; optional reads perturb the process VM",
              "kernel_release": os.uname().release, "python_version": sys.version.split()[0],
              "clock_ticks_per_second": os.sysconf("SC_CLK_TCK"), "page_size_bytes": os.sysconf("SC_PAGE_SIZE"),
              "parser_source": str(BASE), "parser_sha256": hashlib.sha256(BASE.read_bytes()).hexdigest(),
              "collector_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
              "boxon_source_reference": a13.SOURCE_REFERENCE, "target_checkout_verified": False,
              "fdinfo_semantics_reference": a13.FDINFO_ABI,
              "counter_contract": "A13 scope/units/deduplication; one PID, no client summation; collection is sequential"})
        while not stop[0]:
            row = sampler.sample(count)
            row["missed_intervals_before_sample"] = missed
            emit(row)
            count += 1
            if row["process_state"] != "ok":
                reason = row["process_state"]
                break
            if args.samples is not None and count >= args.samples:
                reason = "sample_limit"
                break
            deadline += args.interval
            now = time.monotonic()
            missed = 0
            if deadline < now:
                missed = math.floor((now - deadline) / args.interval) + 1
                deadline += missed * args.interval
            if args.duration is not None and deadline - started >= args.duration:
                reason = "duration_limit"
                break
            while not stop[0] and time.monotonic() < deadline:
                time.sleep(min(.1, max(0, deadline - time.monotonic())))
        emit({"record_type": "end", "schema": a13.SCHEMA, "t_monotonic_ns": time.monotonic_ns(),
              "reason": reason, "samples": count})
    finally:
        if output is not sys.stdout:
            output.close()
    return 0 if reason in ("stopped", "sample_limit", "duration_limit", "exited_or_unreadable") else 2


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError) as exc:
        sys.exit(f"sample_light: {exc}")
