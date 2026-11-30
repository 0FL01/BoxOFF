#!/usr/bin/env python3
"""Check input availability for Boxon's existing frec/frames.py; no timing math."""
import argparse
import json
from pathlib import Path
import re
import sys


def check(run):
    run = Path(run)
    starts, ends, reached, executes = set(), set(), set(), set()
    present = qpresent = frec = own = period = 0
    with (run / "lat.txt").open(encoding="utf-8", errors="replace") as source:
        for line in source:
            fields = line.split()
            if len(fields) < 3 or not fields[0].isdigit():
                continue
            kind = fields[1]
            if kind == "frec":
                frec += 1
                _, sep, labels = line.partition("|")
                own += bool(sep and any(len(label.split(":")) >= 4 for label in labels.split()))
                continue
            if len(fields) != 4 or not fields[2].isdigit() or not fields[3].isdigit():
                continue
            first, second = int(fields[2]), int(fields[3])
            if kind == "present":
                present += 1
            elif kind == "qpresent":
                qpresent += 1
            elif kind == "period_ps" and first > 0:
                period += 1
            elif kind == "gpu":
                starts.add(first)
            elif kind == "gpuend":
                ends.add(first)
            elif kind == "reached":
                reached.add(first)
            elif kind == "execd":
                executes.add(second)
    try:
        world_marker = bool(re.search(r"in the world at \d+:\d+:\d+", (run / "autorun.txt").read_text(errors="replace")))
        autorun = True
    except OSError:
        autorun, world_marker = False, None
    paired = starts & ends
    matched_reached = paired & reached
    missing_execute = executes - paired
    return {"schema": "phoenix-frec-inputs-v1", "renderer_present_events": present,
            "display_qpresent_events": qpresent, "frec_records": frec, "own_time_profile_records": own,
            "autorun_readable": autorun, "world_marker_available": world_marker,
            "reader_required_inputs_available": autorun and present >= 2,
            "positive_timestamp_period_events": period, "paired_gpu_serials": len(paired),
            "paired_gpu_serials_with_reached": len(matched_reached),
            "execute_serials": len(executes), "execute_serials_without_gpu_pair": len(missing_execute),
            "gpu_input_evidence_available": bool(period and paired and matched_reached),
            "all_observed_executes_have_gpu_pair": bool(executes) and not missing_execute,
            "sched_file_present": (run / "sched.txt").is_file(), "perf_file_present": (run / "perf.data").is_file(),
            "contract": "Presence/count check only: no frame times, GPU clock validation, workload equivalence or rendering proof. Missing GPU evidence invalidates an idle-GPU interpretation of frec's 0 ms."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", help="run directory containing lat.txt and autorun.txt")
    args = parser.parse_args()
    json.dump(check(args.run), sys.stdout, indent=2)
    print()


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as exc:
        print(f"phoenix_frec_check: {exc}", file=sys.stderr)
        sys.exit(2)
