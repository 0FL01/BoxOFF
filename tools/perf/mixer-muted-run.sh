#!/bin/sh
# Keep this repo-authored launcher in the project's allowed shell-tool format.
# The event-driven mixer controller uses only the existing Python standard library.
exec python3 - "$@" <<'BOXON_MIXER_PY'
"""Run a command behind a private, zero-volume/muted PulseAudio mixer sink.

Usage: sh tools/perf/mixer-muted-run.sh --log NEW.jsonl -- command [args...]
Requires Python's standard library and pactl with JSON support (PipeWire Pulse).
Never changes the default device, hardware sink volume, or foreign streams.
The command must remain alive for its children's full audio-producing lifetime.
Pulse clients must inherit PULSE_SINK; native ALSA/other audio servers are outside
this wrapper's scope. No game configuration or audio-emulation flags are used.
"""

import argparse
import datetime
import json
import os
from pathlib import Path
import re
import selectors
import signal
import subprocess
import sys
import threading
import uuid


PROPERTY = 'boxon.quiet.run_id'
EVENT = re.compile(r"Event '(new|change|remove)' on (sink-input|sink|server)(?: #(\d+))?")


def zero_muted(row):
    volumes = row.get('volume', {})
    return row.get('mute') is True and bool(volumes) and all(
        channel.get('value') == 0 for channel in volumes.values())


class QuietRun:
    def __init__(self, log):
        self.log = log
        self.run_id = uuid.uuid4().hex
        self.sink_name = 'boxon_quiet_' + self.run_id
        self.module = None
        self.sink = None
        self.child = None
        self.waiter = None
        self.subscriber = None
        self.selector = selectors.DefaultSelector()
        self.buffer = b''
        self.done = threading.Event()
        self.wake_read, self.wake_write = os.pipe()
        self.selector.register(self.wake_read, selectors.EVENT_READ, 'child')
        self.control_env = dict(os.environ, LC_ALL='C')
        self.signalled = None
        self.kill_timer = None
        self.default_before = None

    def record(self, event, **values):
        row = dict(time=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                   event=event, run_id=self.run_id, **values)
        self.log.write(json.dumps(row, ensure_ascii=False) + '\n')
        self.log.flush()

    def pactl(self, *args):
        result = subprocess.run(['pactl', *map(str, args)], env=self.control_env,
                                text=True, capture_output=True, timeout=5)
        if result.returncode:
            raise RuntimeError(f'pactl {args[0]}: {result.stderr.strip()}')
        return result.stdout.strip()

    def listing(self, kind):
        rows = json.loads(self.pactl('--format=json', 'list', kind))
        if not isinstance(rows, list):
            raise RuntimeError('pactl JSON list is unavailable')
        return rows

    def own_module(self):
        # PipeWire Pulse 1.6.11 omits module indexes from JSON output. The
        # tab-separated short form retains them; native modules may be multiline.
        for line in self.pactl('list', 'short', 'modules').splitlines():
            fields = line.split('\t', 2)
            if (len(fields) == 3 and fields[0] == str(self.module)
                    and fields[1] == 'module-null-sink'
                    and f'sink_name={self.sink_name} ' in fields[2]):
                return True
        return False

    def guard_sink(self):
        row = next((row for row in self.listing('sinks') if row['name'] == self.sink_name), None)
        if row is None or row.get('properties', {}).get(PROPERTY) != self.run_id:
            raise RuntimeError('private mixer sink missing or identity changed')
        self.sink = row
        if not zero_muted(row):
            self.pactl('set-sink-mute', self.sink_name, '1')
            self.pactl('set-sink-volume', self.sink_name, '0%')
            row = next((row for row in self.listing('sinks') if row['name'] == self.sink_name), None)
        if row is None or not zero_muted(row):
            raise RuntimeError('private sink is not verifiably zero-volume AND muted')
        self.sink = row
        return row

    def ownership(self, row):
        props = row.get('properties', {})
        if self.sink is not None and str(row.get('sink')) == str(self.sink['index']):
            return 'private_sink'
        if props.get('target.object') == self.sink_name:
            return 'private_target'
        if props.get(PROPERTY) == self.run_id:
            return 'pulse_property'
        pid = str(props.get('application.process.id', ''))
        if pid.isdecimal():
            try:
                marker = ('BOXON_QUIET_RUN_ID=' + self.run_id).encode()
                if marker in Path(f'/proc/{pid}/environ').read_bytes().split(b'\0'):
                    return 'process_environment'
            except OSError:
                pass
        return None

    @staticmethod
    def stream_state(row):
        props = row.get('properties', {})
        return dict(index=row['index'], sink=row.get('sink'), mute=row.get('mute'),
                    volume=row.get('volume'), name=props.get('application.name'),
                    media_name=props.get('media.name'), pid=props.get('application.process.id'),
                    binary=props.get('application.process.binary'),
                    application_id=props.get('application.id'),
                    marker=props.get(PROPERTY))

    def reconcile(self, reason):
        self.guard_sink()
        for row in self.listing('sink-inputs'):
            owned = self.ownership(row)
            if not owned:
                continue
            index = row['index']
            before = self.stream_state(row)
            try:
                # Bounded read-after-write verification tolerates a concurrent
                # startup restore/change; there is no periodic polling loop.
                for _ in range(3):
                    if not zero_muted(row):
                        self.pactl('set-sink-input-mute', index, '1')
                        self.pactl('set-sink-input-volume', index, '0%')
                    # Move only identified OWNED streams, after muting them.
                    connecting = (row.get('sink') == 4294967295
                                  and row.get('properties', {}).get('target.object') == self.sink_name)
                    if str(row.get('sink')) != str(self.sink['index']) and not connecting:
                        self.pactl('move-sink-input', index, self.sink_name)
                    after = next((item for item in self.listing('sink-inputs') if item['index'] == index), None)
                    if after is None or zero_muted(after):
                        break
                    row = after
            except (RuntimeError, subprocess.TimeoutExpired):
                # Short-lived startup streams may disappear between pactl calls.
                if not any(item['index'] == index for item in self.listing('sink-inputs')):
                    self.record('stream_gone', reason=reason, ownership=owned, before=before)
                    continue
                raise
            if after is None:
                self.record('stream_gone', reason=reason, ownership=owned, before=before)
                continue
            if not zero_muted(after):
                raise RuntimeError(f'owned stream #{index} is not zero-volume/muted')
            if str(after['sink']) != str(self.sink['index']):
                # PipeWire reports UINT32_MAX while WirePlumber links a new
                # stream. It is already muted; require a later change event for
                # private-route verification, rather than polling or failing on
                # this legitimate transient. A redirected owned stream is also
                # kept muted while its move completes.
                self.record('stream_pending_route', reason=reason, ownership=owned,
                            before=before, after=self.stream_state(after))
                continue
            self.record('stream_verified', reason=reason, ownership=owned,
                        before=before, after=self.stream_state(after))

    def read_events(self):
        chunk = os.read(self.subscriber.stdout.fileno(), 65536)
        if not chunk:
            raise RuntimeError('pactl subscription ended unexpectedly')
        self.buffer += chunk
        lines = self.buffer.split(b'\n')
        self.buffer = lines.pop()
        return [match.groups() for line in lines
                if (match := EVENT.search(line.decode('utf-8', errors='replace')))]

    def prepare(self):
        self.default_before = self.pactl('get-default-sink')
        self.listing('sink-inputs')  # Validate mixer/JSON availability before exec.
        properties = (f'device.description=BoxonQuiet-{self.run_id} '
                      f'priority.session=-10000 priority.driver=1 node.virtual=true '
                      f'{PROPERTY}={self.run_id}')
        self.module = self.pactl('load-module', 'module-null-sink',
                                 f'sink_name={self.sink_name}',
                                 f"sink_properties='{properties}'")
        if not self.module.isdecimal():
            raise RuntimeError('mixer did not return a private module ID')
        self.record('module_loaded', module=self.module, sink_name=self.sink_name,
                    default_sink=self.default_before)
        self.guard_sink()
        self.subscriber = subprocess.Popen(['pactl', 'subscribe'], env=self.control_env,
                                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0)
        self.selector.register(self.subscriber.stdout, selectors.EVENT_READ, 'pulse')
        # Bounded subscription handshake, not periodic stream polling. Toggling
        # ONLY our silent sink proves the event listener is connected before exec.
        ready = False
        for _ in range(3):
            self.pactl('set-sink-mute', self.sink_name, '0')  # Volume remains zero.
            self.pactl('set-sink-mute', self.sink_name, '1')
            for key, _ in self.selector.select(timeout=1):
                if key.data == 'pulse':
                    events = self.read_events()
                    ready = ready or any(kind == 'sink' and index == str(self.sink['index'])
                                         for _, kind, index in events)
            if ready:
                break
        if not ready:
            raise RuntimeError('mixer subscription handshake timed out; command NOT launched')
        row = self.guard_sink()
        if self.pactl('get-default-sink') != self.default_before:
            raise RuntimeError('default sink changed during setup; refusing child exec (no default-device edits)')
        self.record('sink_ready', module=self.module, sink_name=self.sink_name,
                    sink_index=row['index'], mute=row['mute'], volume=row['volume'],
                    default_sink=self.default_before, subscription_ready=True)

    def signal_child(self, number):
        if self.child is not None and not self.done.is_set():
            try:
                os.killpg(self.child.pid, number)
            except ProcessLookupError:
                pass

    def handle_signal(self, number, _frame):
        self.signalled = number
        if self.child is None:
            return  # Defer abort until setup finishes; never orphan a half-spawned child.
        self.signal_child(number)
        if self.kill_timer is None:
            self.kill_timer = threading.Timer(10, self.signal_child, args=(signal.SIGKILL,))
            self.kill_timer.daemon = True
            self.kill_timer.start()

    def run(self, command):
        self.prepare()
        if self.signalled:
            raise InterruptedError(f'received signal {self.signalled} before command exec')
        env = dict(os.environ, PULSE_SINK=self.sink_name, BOXON_QUIET_RUN_ID=self.run_id)
        previous = env.get('PULSE_PROP', '')
        env['PULSE_PROP'] = previous + (' ' if previous else '') + f'{PROPERTY}={self.run_id}'
        self.child = subprocess.Popen(command, env=env, start_new_session=True)
        self.record('child_started', pid=self.child.pid, command=command,
                    sink_name=self.sink_name, pulse_prop_prefix_preserved=True)
        if self.signalled:
            self.handle_signal(self.signalled, None)

        def wait_child():
            self.child.wait()
            self.done.set()
            try:
                os.write(self.wake_write, b'x')
            except OSError:
                pass  # Bounded emergency cleanup may already have closed the pipe.

        self.waiter = threading.Thread(target=wait_child, daemon=True)
        self.waiter.start()
        self.reconcile('child_exec_snapshot')
        while not self.done.is_set():
            for key, _ in self.selector.select():
                if self.done.is_set():
                    break
                if key.data == 'pulse':
                    events = self.read_events()
                    if any(kind in ('sink-input', 'sink') for _, kind, _ in events):
                        self.reconcile('subscription')
        self.waiter.join()
        result = self.child.returncode
        self.record('child_exited', returncode=result)
        return result if result >= 0 else 128 - result

    def cleanup(self):
        errors = []
        try:
            if self.child is not None and self.child.poll() is None:
                self.signal_child(signal.SIGTERM)
                try:
                    self.child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    self.signal_child(signal.SIGKILL)
                    self.child.wait(timeout=5)
        except (OSError, subprocess.SubprocessError) as error:
            errors.append(str(error))
            self.record('child_stop_error', error=str(error))
        if self.kill_timer:
            self.kill_timer.cancel()
        if self.waiter:
            self.waiter.join(timeout=2)
        try:
            if self.module is not None and self.own_module():
                if errors:
                    raise RuntimeError('command could not be stopped; retaining private sink as safety guard')
                if self.child is not None:
                    self.reconcile('cleanup')
                    owned = [self.stream_state(row) for row in self.listing('sink-inputs') if self.ownership(row)]
                    if not all(zero_muted(row) for row in owned):
                        raise RuntimeError('leftover owned streams not muted; retaining private sink as safety guard')
                    self.record('pre_unload', module=self.module, owned_streams=owned)
                self.pactl('unload-module', self.module)
                self.record('module_unloaded', module=self.module, sink_name=self.sink_name)
        except (OSError, RuntimeError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
            errors.append(str(error))
            self.record('cleanup_error', error=str(error), module=self.module,
                        note='Never unload an unverified foreign module; own sink may remain after mixer failure.')
        finally:
            if self.subscriber:
                self.subscriber.terminate()
                try:
                    _, stderr = self.subscriber.communicate(timeout=3)
                except subprocess.TimeoutExpired:
                    self.subscriber.kill()
                    _, stderr = self.subscriber.communicate(timeout=3)
                self.record('subscription_stopped', returncode=self.subscriber.returncode,
                            stderr=stderr.decode(errors='replace')[:1000])
            self.selector.close()
            os.close(self.wake_read)
            os.close(self.wake_write)
        try:
            after = self.pactl('get-default-sink')
            self.record('default_sink_after', name=after, before=self.default_before,
                        unchanged=after == self.default_before, default_device_writes=False)
        except (OSError, RuntimeError, subprocess.SubprocessError) as error:
            errors.append(str(error))
        return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--log', type=Path, required=True, help='new JSONL log; parent directory must already exist')
    parser.add_argument('command', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if not args.command or args.command[0] != '--' or len(args.command) == 1:
        parser.error('expected -- command [args...]')
    try:
        log = args.log.open('x')
    except OSError as error:
        parser.exit(125, f'mixer-muted-run: cannot create log: {error}\n')
    result = 125
    with log:
        quiet = QuietRun(log)
        handlers = {number: signal.signal(number, quiet.handle_signal)
                    for number in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)}
        try:
            result = quiet.run(args.command[1:])
        except (OSError, RuntimeError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
            quiet.record('error', error=str(error), child_started=quiet.child is not None)
            print(f'mixer-muted-run: {error}', file=sys.stderr)
            result = 128 + quiet.signalled if quiet.signalled else 125
        finally:
            try:
                errors = quiet.cleanup()
                if errors:
                    result = 125
            finally:
                for number, handler in handlers.items():
                    signal.signal(number, handler)
    return result


if __name__ == '__main__':
    raise SystemExit(main())
BOXON_MIXER_PY
