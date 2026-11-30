#!/usr/bin/env python3
"""Summarize phoenix_sample JSONL without combining memory scopes or frame times.

Streaming, standard library only. Means are unweighted means of observed samples,
not a time integral. Null/missing values are excluded and coverage is explicit.
"""
import argparse
import json
import math
import sys

SCHEMA = "phoenix-telemetry-v1"


def metrics(row):
    process = row.get("process") or {}
    for family, keys in (("smaps_rollup_bytes", ("Rss", "Pss", "Swap", "SwapPss")),
                         ("status_bytes", ("VmSize", "VmRSS", "VmSwap", "VmPTE"))):
        values = process.get(family) or {}
        for key in keys:
            yield f"process.{family}.{key}", "bytes", "one_pid", values.get(key)
    host = row.get("host") or {}
    for key in ("MemTotal", "MemAvailable", "SwapTotal", "SwapFree", "Dirty", "Writeback", "Shmem"):
        yield "host.meminfo_bytes." + key, "bytes", "whole_host", (host.get("meminfo_bytes") or {}).get(key)
    for resource in ("cpu", "memory", "io"):
        for kind in ("some", "full"):
            values = ((host.get("psi") or {}).get(resource) or {}).get(kind) or {}
            for key in ("avg10_percent", "avg60_percent", "avg300_percent", "total_us"):
                unit = "cumulative_us" if key == "total_us" else "percent"
                yield f"host.psi.{resource}.{kind}.{key}", unit, "whole_host", values.get(key)
    for device in row.get("amd_devices") or []:
        for key, value in device["counters"].items():
            yield f"amd[{device['device']}].{key}", "bytes" if key.endswith("bytes") else "percent", "whole_gpu", value
    for client in (row.get("drm_fdinfo") or {}).get("clients") or []:
        for region, values in client["memory_regions"].items():
            for key, value in values.items():
                if key.endswith("_bytes"):
                    yield f"drm[{client['device']}/client={client['client_id']}].{region}.{key}", "bytes", "one_drm_client", value
    yield "sampler.collection_ns", "ns", "sampler", row.get("collection_ns")


def summarize(lines):
    stats, metadata = {}, None
    samples, bad, errors, partial_fdinfo, unresolved, no_amd, unknown_amd = 0, 0, 0, 0, 0, 0, 0
    start, last, end = None, None, None
    for line_number, line in enumerate(lines, 1):
        if not line.strip():
            continue
        try:
            row = json.loads(line)
        except json.JSONDecodeError as exc:
            raise ValueError(f"invalid JSON on line {line_number}; truncated runs must be repaired explicitly") from exc
        if row.get("schema") != SCHEMA:
            raise ValueError(f"unsupported schema on line {line_number}")
        if row.get("record_type") == "metadata":
            if metadata is not None or samples:
                raise ValueError("one run per input; multiple metadata records are not merged")
            metadata = row
            continue
        if row.get("record_type") == "end":
            end = row
            continue
        if row.get("record_type") != "sample":
            raise ValueError(f"unknown record_type on line {line_number}")
        timestamp = row.get("t_monotonic_ns")
        if not isinstance(timestamp, int) or (last is not None and timestamp <= last):
            raise ValueError("sample timestamps must be strictly increasing CLOCK_MONOTONIC nanoseconds")
        if metadata is not None and row.get("pid") != metadata.get("pid"):
            raise ValueError("PID differs from run metadata")
        if end is not None:
            raise ValueError("sample after end record")
        start = timestamp if start is None else start
        last = timestamp
        samples += 1
        bad += row.get("process_state") != "ok"
        errors += len(row.get("errors") or [])
        fdinfo = row.get("drm_fdinfo") or {}
        partial_fdinfo += fdinfo.get("clients") is None or (fdinfo.get("read_failures") or 0) > 0
        unresolved += len(fdinfo.get("unidentified_fds") or [])
        unknown_amd += row.get("amd_devices") is None
        no_amd += row.get("amd_devices") == []
        seen = set()
        for name, unit, scope, value in metrics(row):
            if name in seen:
                raise ValueError("duplicate metric in sample (possible missing client deduplication): " + name)
            seen.add(name)
            item = stats.setdefault(name, {"unit": unit, "scope": scope, "observed_samples": 0,
                                          "min": None, "max": None, "sample_mean": None,
                                          "first": None, "last": None, "sum": 0})
            if value is None:
                continue
            if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
                raise ValueError("nonfinite or nonnumeric metric: " + name)
            item["observed_samples"] += 1
            item["sum"] += value
            item["min"] = value if item["min"] is None else min(item["min"], value)
            item["max"] = value if item["max"] is None else max(item["max"], value)
            if item["observed_samples"] == 1:
                item["first"] = value
                item["first_observed_monotonic_ns"] = timestamp
            item["last"] = value
            item["last_observed_monotonic_ns"] = timestamp
    for item in stats.values():
        count = item["observed_samples"]
        item["missing_samples"] = samples - count
        total = item.pop("sum")
        item["sample_mean"] = total / count if count else None
    return {"schema": "phoenix-summary-v1", "metadata": metadata, "sample_count": samples,
            "first_sample_monotonic_ns": start, "last_sample_monotonic_ns": last,
            "sample_span_s": (last - start) / 1e9 if start is not None else None,
            "end_record": end, "coverage": {"process_invalid_samples": bad, "read_error_events": errors,
                "partial_or_unavailable_fdinfo_samples": partial_fdinfo, "unidentified_fd_observations": unresolved,
                "no_readable_amd_device_samples": no_amd, "amd_discovery_unavailable_samples": unknown_amd},
            "contract": "Independent sampled gauges/cumulative counters; no memory totals, GPU rates, frame times or causal attribution. Means are unweighted over valid observations.",
            "metrics": stats}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", help="one phoenix JSONL run")
    parser.add_argument("--out", default="-", help="new summary JSON, refuses overwrite; default stdout")
    args = parser.parse_args()
    with open(args.input, encoding="utf-8") as source:
        result = summarize(source)
    output = sys.stdout if args.out == "-" else open(args.out, "x", encoding="utf-8")
    try:
        json.dump(result, output, ensure_ascii=True, indent=2, allow_nan=False)
        output.write("\n")
    finally:
        if output is not sys.stdout:
            output.close()
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError) as exc:
        print(f"phoenix_summary: {exc}", file=sys.stderr)
        sys.exit(2)
