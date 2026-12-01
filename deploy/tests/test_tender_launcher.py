import importlib.util
import os
import socket
import fcntl
import stat
import subprocess
from types import SimpleNamespace
from unittest import mock
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('launcher', Path(__file__).parents[1] / 'bastion-tender-launcher.py')
launcher = importlib.util.module_from_spec(spec)
spec.loader.exec_module(launcher)


class TenderLauncherValidation(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        os.chmod(self.root, 0o700)
        (self.root / 'request.json').write_text('{}')

    def tearDown(self):
        self.temp.cleanup()

    def test_accepts_only_safe_regular_input_files(self):
        (self.root / 'source-000003.typ').write_text('= Ejemplo')
        self.assertEqual(set(launcher.check_staged(self.root, os.getuid())), {'request.json', 'source-000003.typ'})
        for name in ('../secret.typ', '.hidden.typ', 'other.sh', 'x/file.pdf'):
            self.assertFalse(launcher.validate_name(name))

    def test_rejects_symlinks_hardlinks_and_accessible_directories(self):
        (self.root / 'source.typ').symlink_to(self.root / 'request.json')
        with self.assertRaises(ValueError):
            launcher.check_staged(self.root, os.getuid())
        (self.root / 'source.typ').unlink()
        os.link(self.root / 'request.json', self.root / 'second.json')
        with self.assertRaises(ValueError):
            launcher.check_staged(self.root, os.getuid())
        (self.root / 'second.json').unlink()
        os.chmod(self.root, 0o755)
        with self.assertRaises(ValueError):
            launcher.check_staged(self.root, os.getuid())

    def test_socket_reads_only_a_bounded_identifier_and_checks_peer(self):
        left, right = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
        saved = os.dup(0)
        try:
            os.dup2(left.fileno(), 0)
            right.sendall(b'a' * 48 + b'\n')
            identifier, uid = launcher.socket_request()
            self.assertEqual(identifier, 'a' * 48)
            self.assertEqual(uid, os.getuid())
        finally:
            os.dup2(saved, 0)
            os.close(saved)
            left.close()
            right.close()

    def test_rejects_oversized_worker_request(self):
        with open(self.root / 'request.json', 'wb') as f:
            f.truncate(2_000_001)
        with self.assertRaises(ValueError):
            launcher.check_staged(self.root, os.getuid())

    def test_status_is_idle_only_when_broker_and_worker_are_inactive(self):
        lock = self.root / 'worker.lock'
        info = SimpleNamespace(st_mode=stat.S_IFREG | 0o600, st_uid=0, st_nlink=1)
        with mock.patch.object(launcher, 'LOCK', str(lock)), \
             mock.patch.object(launcher.os, 'geteuid', return_value=0), \
             mock.patch.object(launcher.os, 'fstat', return_value=info), \
             mock.patch.object(launcher.pwd, 'getpwnam', return_value=SimpleNamespace(pw_uid=os.getuid())), \
             mock.patch.object(launcher.subprocess, 'run') as run:
            for active, load, expected in [('inactive','not-found','idle'), ('failed','loaded','idle'),
                                           ('active','loaded','busy'), ('activating','loaded','busy'),
                                           ('','not-found','busy'), ('inactive','error','busy')]:
                run.return_value = SimpleNamespace(returncode=0, stdout=f'ActiveState={active}\nLoadState={load}\n')
                self.assertEqual(launcher.status('a' * 48, os.getuid()), expected)
            run.return_value = SimpleNamespace(returncode=1, stdout='ActiveState=inactive\nLoadState=loaded\n')
            self.assertEqual(launcher.status('a' * 48, os.getuid()), 'busy')
            run.side_effect = subprocess.TimeoutExpired('systemctl', 3)
            with self.assertRaises(subprocess.TimeoutExpired):
                launcher.status('a' * 48, os.getuid())
            run.reset_mock(side_effect=True)
            with open(lock, 'a') as held:
                fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
                self.assertEqual(launcher.status('a' * 48, os.getuid()), 'busy')
                run.assert_not_called()
            with self.assertRaises(PermissionError):
                launcher.status('a' * 48, os.getuid() + 1)
            with self.assertRaises(ValueError):
                launcher.status('../other', os.getuid())

    def test_status_protocol_and_disconnected_caller(self):
        left, right = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
        saved = os.dup(0)
        try:
            os.dup2(left.fileno(), 0)
            right.sendall(b'status:' + b'a' * 48 + b'\n')
            request, uid = launcher.socket_request()
            self.assertEqual(request, 'status:' + 'a' * 48)
            self.assertEqual(uid, os.getuid())
            self.assertTrue(launcher.caller_connected())
            right.close()
            self.assertFalse(launcher.caller_connected())
        finally:
            os.dup2(saved, 0)
            os.close(saved)
            left.close()
            right.close()


if __name__ == '__main__':
    unittest.main()
