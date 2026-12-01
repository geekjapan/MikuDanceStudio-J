"""Linux writer and signal custody from the accepted 82dc CMP wrapper."""
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import signal
import subprocess
import sys
import time

from cmp_input import file_identity, read_json, require


def check_host(local_linux):
    require(sys.platform == 'linux' and platform.machine() == 'x86_64', 'CMP custody requires Linux x64')
    require(local_linux or os.environ.get('GITHUB_ACTIONS') == 'true',
            'CMP custody requires GitHub Actions or explicit --local-linux')


def owned_children():
    return [int(pid) for pid in Path('/proc/self/task/' + str(os.getpid()) + '/children').read_text().split()]


def preflight_pidfd():
    require(hasattr(os, 'pidfd_open') and hasattr(signal, 'pidfd_send_signal'),
            'owned process custody requires Linux pidfd support')
    descriptor = os.pidfd_open(os.getpid())
    try:
        signal.pidfd_send_signal(descriptor, 0)
    finally:
        os.close(descriptor)


class WrapperRun:
    signals = (signal.SIGINT, signal.SIGTERM)

    def __init__(self, *, local_linux=False):
        self.local_linux = local_linux
        self.cancelled = False
        self.root = None
        self.phase = 'new'
        self.previous = {}
        self.original_mask = None
        self.writer = None
        self.publication_ready = False

    def interrupt(self, signum, frame):
        first = not self.cancelled
        self.cancelled = True
        if first and self.phase == 'working':
            raise KeyboardInterrupt('Interrupted by signal ' + str(signum))

    def checkpoint(self):
        if self.cancelled:
            raise KeyboardInterrupt('Cancelled wrapper')
        require(self.phase == 'working', 'wrapper is not accepting work')

    def __enter__(self):
        require(self.phase == 'new', 'wrapper owner cannot be reused')
        self.phase = 'admitting'
        try:
            self._signal_runtime()
            require(not set(self.signals) & signal.sigpending(), 'caller cancellation signals already pending')
            self.original_mask = signal.pthread_sigmask(signal.SIG_BLOCK, set())
            require(not set(self.signals) & self.original_mask, 'caller cancellation signals must be unblocked')
            self.phase = 'installing'
            for signum in self.signals:
                self.previous[signum] = signal.getsignal(signum)
            signal.pthread_sigmask(signal.SIG_BLOCK, self.signals)
            self._drain_python()
            for signum in self.signals:
                signal.signal(signum, self.interrupt)
            self._drain_python()
            signal.pthread_sigmask(signal.SIG_SETMASK, self.original_mask)
            self.phase = 'working'
            self.checkpoint()
        except BaseException as error:
            if self.phase != 'admitting' and self.original_mask is not None:
                self._finish(error)
            else:
                self.phase = 'failed'
                self._revoke('cancelled' if isinstance(error, KeyboardInterrupt) else 'failed')
            raise
        return self

    def __exit__(self, kind, error, traceback):
        self._finish(error)

    def _revoke(self, status):
        if self.root is None:
            return
        for name in ('output-manifest.json', 'output-manifest.pending'):
            (self.root / name).unlink(missing_ok=True)
        if self.cancelled:
            (self.root / 'CANCELLED').write_text('Cancelled wrapper; no final output publication.\n')
        for name in ('correct-input',):
            directory = self.root / name
            if directory.is_dir():
                ready = directory / 'receipt.json'
                if ready.exists():
                    os.replace(ready, directory / 'receipt.cancelled.json')
                (directory / 'INCOMPLETE').write_text('Unfinished wrapper; input is partial diagnostic data.\n')
        report_path = self.root / 'report.json'
        if report_path.is_file():
            report = read_json(report_path)
            report['status'] = status
            report_path.write_text(json.dumps(report, indent=2) + '\n')

    def _signal_runtime(self):
        check_host(self.local_linux)
        require(sys.implementation.name == 'cpython' and sys.version_info[:3] == (3, 12, 3),
                'signal handoff requires reviewed CPython 3.12.3')
        require(len(list(Path('/proc/self/task').iterdir())) == 1,
                'signal handoff requires a single owned thread')

    def _drain_python(self):
        import ctypes
        check = ctypes.pythonapi.PyErr_CheckSignals
        check.argtypes = []
        check.restype = ctypes.c_int
        require(check() == 0, 'queued Python signal dispatch failed')

    def _finish(self, error):
        self.cancelled = self.cancelled or isinstance(error, KeyboardInterrupt)
        self.phase = 'finishing'
        failures = []
        blocked = False
        try:
            self._signal_runtime()
            signal.pthread_sigmask(signal.SIG_BLOCK, self.signals)
            blocked = True
            self._drain_python()
            require(self.writer is None, 'owned writer closure unproven at handoff')
            if error is None and not self.cancelled:
                require(self.root is None or self.publication_ready, 'CMP publication incomplete at handoff')
        except BaseException as failure:
            failures.append(failure)
        if self.cancelled or error is not None or failures:
            try:
                self._revoke('cancelled' if self.cancelled else 'failed')
            except BaseException as failure:
                failures.append(failure)
        for signum, handler in self.previous.items():
            try:
                signal.signal(signum, handler)
            except BaseException as failure:
                failures.append(failure)
        if blocked:
            try:
                pending = set(self.signals) & signal.sigpending()
                if pending:
                    self.cancelled = True
                    for signum in pending:
                        require(signal.sigtimedwait({signum}, 0) is not None,
                                'owned pending signal could not be consumed')
            except BaseException as failure:
                failures.append(failure)
        if self.cancelled or error is not None or failures:
            self.phase = 'failed'
            try:
                self._revoke('cancelled' if self.cancelled else 'failed')
            except BaseException as failure:
                failures.append(failure)
        else:
            self.phase = 'completed' if self.root is not None else 'closed'
        try:
            signal.pthread_sigmask(signal.SIG_SETMASK, self.original_mask)
        except BaseException as failure:
            try:
                restored = signal.pthread_sigmask(signal.SIG_BLOCK, set()) == self.original_mask
            except BaseException:
                restored = False
            if self.phase in ('completed', 'closed') and restored:
                raise
            self.phase = 'failed'
            failures.append(failure)
            try:
                self._revoke('cancelled' if self.cancelled else 'failed')
            except BaseException as revoke_failure:
                failures.append(revoke_failure)
        if failures:
            raise BaseExceptionGroup('Wrapper handoff failed', failures)
        if self.cancelled and error is None:
            raise KeyboardInterrupt('Cancelled wrapper before completed handoff')

    def invoke(self, command, cwd, log, timeout, *, env=None):
        self.checkpoint()
        enable_custody(self.local_linux)
        self.checkpoint()
        marker = log.parent / 'OWNED_WRITERS_UNPROVEN'
        require(not marker.exists(), 'unclosed earlier writers; refusing another launch')
        marker.write_text('No final manifest or artifact publication until owned children are reaped.\n')
        started = datetime.now(timezone.utc).isoformat()
        begin = time.monotonic()
        process = None
        primary_session = None
        descendants = []
        with log.open('w') as stream:
            timed_out = False
            try:
                self.checkpoint()
                process = subprocess.Popen(command, cwd=cwd, stdout=stream, stderr=subprocess.STDOUT,
                                           start_new_session=True, env=env)
                self.writer = process
                primary_session = os.getsid(process.pid)
                process.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
            finally:
                self.phase = 'closing'
                interrupted = sys.exc_info()[0] is not None
                descendants = close_owned_children(process)
                require(not owned_children(), 'owned writers remain; no final manifest')
                if interrupted or self.cancelled or timed_out or descendants:
                    (log.parent / 'CUSTODY_FAILED').write_text('Closed partial diagnostics only; no final output manifest.\n')
                stream.close()
                contaminated = not timed_out and bool(descendants)
                receipt = {'command': command, 'cwd': str(cwd), 'pid': process.pid if process else None,
                    'started_utc': started, 'ended_utc': datetime.now(timezone.utc).isoformat(),
                    'wall_seconds': time.monotonic() - begin, 'exit_code': process.returncode if process else None,
                    'timed_out': timed_out, 'timeout': timeout, 'cancelled': self.cancelled,
                    'log': str(log), 'log_identity': file_identity(log), 'owned_descendants_reaped': descendants,
                    'owned_writers_closed': True, 'session': primary_session,
                    'custody_status': 'contaminated' if contaminated else 'clean'}
                log.with_suffix(log.suffix + '.custody.json').write_text(json.dumps(receipt, indent=2) + '\n')
                marker.unlink()
                self.writer = None
                self.phase = 'working'
                if self.cancelled:
                    raise KeyboardInterrupt('Cancelled invocation after owned writers closed')
        self.checkpoint()
        return receipt

def enable_custody(local_linux):
    check_host(local_linux)
    import ctypes
    preflight_pidfd()
    require(not owned_children(), 'owned process custody requires no pre-existing children')
    libc = ctypes.CDLL(None, use_errno=True)
    enabled = ctypes.c_int()
    require(libc.prctl(36, 1, 0, 0, 0) == 0
            and libc.prctl(37, ctypes.byref(enabled), 0, 0, 0) == 0 and enabled.value == 1,
            'Linux child subreaper unavailable; refusing to launch writers')


def close_owned_children(process):
    receipts = []
    deadline = time.monotonic() + 10
    while owned_children():
        require(time.monotonic() < deadline, 'owned descendant cleanup unproven; no final manifest')
        for pid in owned_children():
            try:
                descriptor = os.pidfd_open(pid)
            except ProcessLookupError:
                continue
            try:
                require(pid in owned_children(), 'owned child changed before signaling')
                try:
                    session = os.getsid(pid)
                except ProcessLookupError:
                    session = None
                try:
                    signal.pidfd_send_signal(descriptor, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                ended, status = os.waitpid(pid, os.WNOHANG)
                if ended:
                    code = os.waitstatus_to_exitcode(status)
                    if process is not None and pid == process.pid:
                        process.returncode = code
                    receipts.append({'pid': pid, 'session': session, 'exit_code': code,
                                     'reaped_utc': datetime.now(timezone.utc).isoformat()})
            finally:
                os.close(descriptor)
        time.sleep(0.01)
    require(process is None or process.returncode is not None, 'primary process was not reaped')
    return receipts
