#!/usr/bin/env python3
"""Read-only Linux telemetry for one explicit PID; Python standard library only.

All memory values are bytes, times have explicit suffixes, unavailable = None.
No process bytes, command line, environment, credentials, GPU ioctls or writes.
fdinfo clients are deduplicated by (DRM device, client ID), never summed.
See reports/A13-phoenix-tools.md for interpretation and qualification limits.
"""
import argparse
import errno
import json
import math
import os
from pathlib import Path
import re
import signal
import stat
import sys
import time

SCHEMA = "phoenix-telemetry-v1"
SOURCE_REFERENCE = "27e21deaadb024d2c6acad54c67f806f22f4b60e"
FDINFO_ABI = "https://docs.kernel.org/7.2/gpu/drm-usage-stats.html"
SMAPS_KEYS = ("Rss", "Pss", "Pss_Anon", "Pss_File", "Pss_Shmem", "Shared_Clean",
              "Shared_Dirty", "Private_Clean", "Private_Dirty", "Anonymous", "Swap", "SwapPss", "Locked")
STATUS_KEYS = ("VmPeak", "VmSize", "VmLck", "VmPin", "VmHWM", "VmRSS", "RssAnon",
               "RssFile", "RssShmem", "VmData", "VmStk", "VmExe", "VmLib", "VmPTE", "VmSwap")
MEMINFO_KEYS = ("MemTotal", "MemFree", "MemAvailable", "Buffers", "Cached", "SwapCached",
                "Active", "Inactive", "Unevictable", "Mlocked", "SwapTotal", "SwapFree",
                "Dirty", "Writeback", "AnonPages", "Mapped", "Shmem", "Slab",
                "SReclaimable", "SUnreclaim", "PageTables", "Committed_AS", "CommitLimit")
SYSFS_KEYS = {
    "vram_total_bytes": "mem_info_vram_total", "vram_used_bytes": "mem_info_vram_used",
    "visible_vram_total_bytes": "mem_info_vis_vram_total", "visible_vram_used_bytes": "mem_info_vis_vram_used",
    "gtt_total_bytes": "mem_info_gtt_total", "gtt_used_bytes": "mem_info_gtt_used",
    "gpu_busy_percent": "gpu_busy_percent", "memory_busy_percent": "mem_busy_percent",
}
MEMORY_KINDS = {"requested_bytes": "total", "shared_bytes": "shared", "resident_bytes": "resident",
                "active_bytes": "active", "purgeable_bytes": "purgeable"}
PCI_ID = re.compile(r"[0-9a-fA-F]{4,8}:[0-9a-fA-F]{2}:[0-9a-fA-F]{2}\.[0-7]\Z")


def read_text(path, errors):
    try:
        return Path(path).read_text(encoding="ascii", errors="replace")
    except OSError as exc:
        errors.append({"source": str(path), "error": errno.errorcode.get(exc.errno, "OSERROR")})
        return None


def uint(value):
    return int(value) if value is not None and re.fullmatch(r"[0-9]+", value.strip()) else None


def quantity(value, units):
    if value is None:
        return None
    parts = value.split()
    if len(parts) not in (1, 2):
        return None
    number = uint(parts[0])
    factor = units.get(parts[1] if len(parts) == 2 else "")
    return None if number is None or factor is None else number * factor


def pairs(text):
    return {key.strip(): value.strip() for line in (text or "").splitlines()
            for key, sep, value in [line.partition(":")] if sep}


def proc_bytes(text, keys):
    values = pairs(text)
    # Linux /proc's historical kB spelling means 1024 bytes, not SI kB.
    return {key: quantity(values.get(key), {"kB": 1024}) for key in keys}


def parse_stat(text):
    result = {key: None for key in ("minor_faults", "major_faults", "user_ticks", "system_ticks",
                                    "threads", "start_ticks", "vsize_bytes", "rss_pages")}
    if not text or ")" not in text:
        return result
    # comm can contain spaces and closing parentheses; never emit its contents.
    fields = text[text.rfind(")") + 1:].split()
    for key, index in (("minor_faults", 7), ("major_faults", 9), ("user_ticks", 11),
                       ("system_ticks", 12), ("threads", 17), ("start_ticks", 19),
                       ("vsize_bytes", 20), ("rss_pages", 21)):
        if index < len(fields):
            result[key] = uint(fields[index])
    return result


def parse_psi(text):
    result = {kind: {"avg10_percent": None, "avg60_percent": None,
                     "avg300_percent": None, "total_us": None} for kind in ("some", "full")}
    for line in (text or "").splitlines():
        fields = line.split()
        if not fields or fields[0] not in result:
            continue
        values = dict(part.split("=", 1) for part in fields[1:] if "=" in part)
        row = result[fields[0]]
        row["total_us"] = uint(values.get("total"))
        for key in ("avg10", "avg60", "avg300"):
            try:
                value = float(values.get(key, "nan"))
                row[key + "_percent"] = value if math.isfinite(value) and 0 <= value <= 100 else None
            except ValueError:
                pass
    return result


def parse_fdinfo(text):
    fields = pairs(text)
    if "drm-driver" not in fields:
        return None
    driver = fields["drm-driver"]
    # Retain the driver identifier, never the optional user-controlled client name.
    driver = driver if re.fullmatch(r"[A-Za-z0-9_.-]+", driver) else None
    pci = fields.get("drm-pdev")
    pci = pci.lower() if pci and PCI_ID.fullmatch(pci) else None
    regions = {"vram", "gtt", "cpu"}
    raw_counters = {}
    for key in fields:
        if re.fullmatch(r"drm-(?:total|shared|resident|memory|active|purgeable|engine|cycles|maxfreq)-[A-Za-z0-9_.-]+", key):
            parts = fields[key].split()
            raw_counters[key] = {
                "value": uint(parts[0]) if parts else None,
                "unit": parts[1] if len(parts) == 2 and re.fullmatch(r"[A-Za-z]{1,16}", parts[1]) else None,
            }
        if key.startswith("drm-total-cycles-"):
            continue  # A cumulative GPU counter, not a memory region called cycles-*.
        match = re.fullmatch(r"drm-(?:total|shared|resident|memory|active|purgeable)-([A-Za-z0-9_.-]+)", key)
        if match:
            regions.add(match[1])
    memory, warnings = {}, []
    for region in sorted(regions):
        row, sources = {}, {}
        for name, kind in MEMORY_KINDS.items():
            key = "drm-" + kind + "-" + region
            sources[name] = key if key in fields else None
            row[name] = quantity(fields.get(key), {"": 1, "B": 1, "KiB": 1024, "MiB": 1024**2})
            if key in fields and row[name] is None:
                warnings.append("invalid_value_or_unit:" + key)
        legacy = "drm-memory-" + region
        if legacy in fields:
            value = quantity(fields[legacy], {"": 1, "B": 1, "KiB": 1024, "MiB": 1024**2})
            if value is None:
                warnings.append("invalid_value_or_unit:" + legacy)
            # Current AMD ABI: drm-memory is an alias of resident, NOT total/requested.
            if driver == "amdgpu":
                if sources["resident_bytes"] is None:
                    row["resident_bytes"], sources["resident_bytes"] = value, legacy
                elif row["resident_bytes"] != value:
                    warnings.append("resident_alias_disagrees:" + region)
            else:
                # Do not apply AMD's legacy semantics to an unknown driver.
                row["unclassified_legacy_memory_bytes"] = value
                sources["unclassified_legacy_memory_bytes"] = legacy
        row["source_keys"] = sources
        memory[region] = row
    engines, capacities = {}, {}
    for key, value in fields.items():
        if key.startswith("drm-engine-capacity-"):
            capacities[key[len("drm-engine-capacity-"):]] = uint(value)
        elif key.startswith("drm-engine-"):
            engines[key[len("drm-engine-"):]] = quantity(value, {"ns": 1})
    return {"driver": driver, "device": "pci:" + pci if pci else None,
            "client_id": uint(fields.get("drm-client-id")), "memory_regions": memory,
            "engine_busy_ns": engines, "engine_capacity": capacities,
            "raw_counters": raw_counters, "parse_warnings": warnings}


def deduplicate_clients(records):
    """Keep one whole first snapshot per device+client, not a per-field maximum.

    Values from later duplicate FDs may have changed during sequential reads.
    Unknown identities remain unaggregated and are not called unique clients.
    """
    clients, unidentified = {}, []
    for record in records:
        key = (record["device"], record["client_id"])
        if None in key:
            unidentified.append(record)
            continue
        if key not in clients:
            row = dict(record)
            row["fds"] = [record["fd"]]
            row["duplicate_samples_differ"] = False
            clients[key] = row
        else:
            row = clients[key]
            row["fds"].append(record["fd"])
            row["duplicate_samples_differ"] |= any(row[name] != record[name] for name in
                ("driver", "memory_regions", "engine_busy_ns", "engine_capacity", "raw_counters"))
    return list(clients.values()), unidentified


class Sampler:
    def __init__(self, pid, proc_root="/proc", sys_root="/sys"):
        self.pid = pid
        self.proc = Path(proc_root)
        self.sys = Path(sys_root)
        self.process = self.proc / str(pid)
        self.expected_start_ticks = None

    def stat(self, errors):
        return parse_stat(read_text(self.process / "stat", errors))

    def drm(self, errors):
        folder = self.process / "fdinfo"
        try:
            names = sorted((p for p in folder.iterdir() if p.name.isdigit()), key=lambda p: int(p.name))
        except OSError as exc:
            errors.append({"source": str(folder), "error": errno.errorcode.get(exc.errno, "OSERROR")})
            return {"clients": None, "unidentified_fds": None, "files_seen": None, "read_failures": None}
        records, failures = [], 0
        for path in names:
            text = read_text(path, errors)
            if text is None:
                failures += 1
                continue
            record = parse_fdinfo(text)
            if record is None:
                continue
            record["fd"] = int(path.name)
            record["read_monotonic_ns"] = time.monotonic_ns()
            if record["device"] is None:
                # stat only: never open/read the target FD or log its symlink path.
                try:
                    info = (self.process / "fd" / path.name).stat()
                    if stat.S_ISCHR(info.st_mode):
                        device = (self.sys / "dev/char" / f"{os.major(info.st_rdev)}:{os.minor(info.st_rdev)}" / "device").resolve(strict=True)
                        record["device"] = "sysfs:" + str(device.relative_to(self.sys.resolve()))
                except (OSError, ValueError):
                    pass
            records.append(record)
        clients, unidentified = deduplicate_clients(records)
        return {"clients": clients, "unidentified_fds": unidentified,
                "files_seen": len(names), "read_failures": failures}

    def amd_devices(self, errors):
        folder = self.sys / "class/drm"
        try:
            nodes = sorted(p for p in folder.iterdir() if re.fullmatch(r"(?:card[0-9]+|renderD[0-9]+)", p.name))
        except OSError as exc:
            errors.append({"source": str(folder), "error": errno.errorcode.get(exc.errno, "OSERROR")})
            return None
        devices = {}
        for node in nodes:
            device = node / "device"
            vendor = read_text(device / "vendor", errors)
            if vendor is None or vendor.strip().lower() != "0x1002":
                continue
            identity = str(device.resolve())
            if identity in devices:
                devices[identity]["drm_nodes"].append(node.name)
                continue
            pci = device.resolve().name
            values = {}
            for name, filename in SYSFS_KEYS.items():
                values[name] = uint(read_text(device / filename, errors))
                if name.endswith("percent") and values[name] is not None and values[name] > 100:
                    values[name] = None
            devices[identity] = {"device": "pci:" + pci.lower() if PCI_ID.fullmatch(pci) else "sysfs:" + identity,
                                 "vendor": "0x1002", "drm_nodes": [node.name],
                                 "source_dir": str(device), "counters": values}
        return list(devices.values())

    def sample(self, sequence):
        started = time.monotonic_ns()
        errors = []
        before = self.stat(errors)
        if self.expected_start_ticks is None:
            self.expected_start_ticks = before["start_ticks"]
        identity_ok = self.expected_start_ticks is not None and before["start_ticks"] == self.expected_start_ticks
        process = None
        drm = {"clients": None, "unidentified_fds": None, "files_seen": None, "read_failures": None}
        if identity_ok:
            status_text = read_text(self.process / "status", errors)
            process = {"smaps_rollup_bytes": proc_bytes(read_text(self.process / "smaps_rollup", errors), SMAPS_KEYS),
                       "status_bytes": proc_bytes(status_text, STATUS_KEYS), "stat": before}
            drm = self.drm(errors)
        host = {"meminfo_bytes": proc_bytes(read_text(self.proc / "meminfo", errors), MEMINFO_KEYS),
                "psi": {kind: parse_psi(read_text(self.proc / "pressure" / kind, errors))
                        for kind in ("cpu", "memory", "io")}}
        amd = self.amd_devices(errors)
        after = self.stat(errors)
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
        return {"record_type": "sample", "schema": SCHEMA, "sequence": sequence, "pid": self.pid,
                "t_monotonic_ns": started, "t_end_monotonic_ns": ended, "collection_ns": ended - started,
                "expected_start_ticks": self.expected_start_ticks, "observed_start_ticks": after["start_ticks"],
                "process_state": state, "process": process, "host": host, "amd_devices": amd,
                "drm_fdinfo": drm, "errors": errors}


def positive_float(value):
    number = float(value)
    if not math.isfinite(number) or number <= 0:
        raise argparse.ArgumentTypeError("must be finite and > 0")
    return number


def positive_int(value):
    number = int(value)
    if number <= 0:
        raise argparse.ArgumentTypeError("must be > 0")
    return number


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pid", type=positive_int, required=True, help="explicit Linux renderer PID, never auto-discovered")
    parser.add_argument("--interval", type=positive_float, default=1.0, help="seconds between starts, default 1 (1 Hz)")
    parser.add_argument("--duration", type=positive_float, help="maximum elapsed seconds; otherwise until exit/Ctrl-C")
    parser.add_argument("--samples", type=positive_int, help="maximum sample count")
    parser.add_argument("--out", default="-", help="new JSONL file, refuses overwrite; default stdout")
    args = parser.parse_args()
    sampler = Sampler(args.pid)
    output = sys.stdout if args.out == "-" else open(args.out, "x", encoding="utf-8", buffering=1)
    stop = [False]
    for sig in (signal.SIGINT, signal.SIGTERM):
        signal.signal(sig, lambda _sig, _frame: stop.__setitem__(0, True))
    def emit(record):
        print(json.dumps(record, ensure_ascii=True, separators=(",", ":"), allow_nan=False), file=output, flush=True)
    started = time.monotonic()
    sequence, deadline, missed = 0, started, 0
    reason = "stopped"
    try:
        emit({"record_type": "metadata", "schema": SCHEMA, "pid": args.pid,
              "t_monotonic_ns": time.monotonic_ns(), "wall_time_unix_ns": time.time_ns(),
              "clock": "CLOCK_MONOTONIC", "interval_s": args.interval,
              "clock_ticks_per_second": os.sysconf("SC_CLK_TCK"), "page_size_bytes": os.sysconf("SC_PAGE_SIZE"),
              "kernel_release": os.uname().release, "python_version": sys.version.split()[0],
              "boxon_source_reference": SOURCE_REFERENCE, "target_checkout_verified": False,
              "fdinfo_semantics_reference": FDINFO_ABI,
              "counter_contract": {
                  "memory_unit": "bytes", "missing": "null; never zero-filled",
                  "process_scope": "one PID, no descendants; PSS/status/stat are separate views",
                  "amd_sysfs_scope": "whole device; visible VRAM is a subset, GTT is separate",
                  "fdinfo_scope": "one DRM client; different clients may share BOs; no totals",
                  "fdinfo_dedupe": "device+client ID; first whole snapshot; unresolved identities unaggregated",
                  "requested_vs_resident": "drm-total=requested; drm-resident=resident; AMD drm-memory aliases resident",
                  "engine_busy_ns": "raw per-engine cumulative counters; may temporarily regress; not frame latency",
                  "snapshot": "sequential reads bracketed by monotonic timestamps, not atomic"}})
        while not stop[0]:
            row = sampler.sample(sequence)
            row["missed_intervals_before_sample"] = missed
            emit(row)
            sequence += 1
            if row["process_state"] != "ok":
                reason = row["process_state"]
                break
            if args.samples is not None and sequence >= args.samples:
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
                time.sleep(min(0.1, max(0.0, deadline - time.monotonic())))
        emit({"record_type": "end", "schema": SCHEMA, "t_monotonic_ns": time.monotonic_ns(),
              "reason": reason, "samples": sequence})
    finally:
        if output is not sys.stdout:
            output.close()
    return 0 if reason in ("stopped", "sample_limit", "duration_limit", "exited_or_unreadable") else 2


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError) as exc:
        print(f"phoenix_sample: {exc}", file=sys.stderr)
        sys.exit(2)
