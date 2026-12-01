"""Credential invalidation regression; MySQL cases run only in the CI Docker service."""
import os
from pathlib import Path
import re
import subprocess
import sys
import types
import unittest

sys.path.insert(0, str(Path(__file__).parents[1]))
if sys.platform == 'win32':
    sys.modules.setdefault('fcntl', types.ModuleType('fcntl'))
from bastion_backup_engine import RESTORED_CREDENTIAL_COLUMNS, restored_credential_sql


class CredentialPlan(unittest.TestCase):
    def test_missing_core_fails_closed(self):
        with self.assertRaises(ValueError):
            restored_credential_sql({'sessions'})

    def test_old_backup_and_untrusted_identifiers(self):
        sql = restored_credential_sql({'sessions', 'trusted_devices', 'x; DROP DATABASE evil'})
        self.assertNotIn('DROP', sql)
        self.assertNotIn('oauth_grants', sql)
        self.assertTrue(sql.startswith('START TRANSACTION;'))
        self.assertTrue(sql.endswith('COMMIT;'))


@unittest.skipUnless(os.environ.get('BASTION_BACKUP_TEST_CONTAINER'), 'isolated MySQL Docker service required')
class MysqlCredentialRevocation(unittest.TestCase):
    database = 'bastion_backup_revocation_test'

    @classmethod
    def command(cls, sql, database=True):
        container = os.environ['BASTION_BACKUP_TEST_CONTAINER']
        if not re.fullmatch('[0-9a-f]{12,64}', container):
            raise ValueError('Only an explicit isolated Docker container ID is accepted')
        args = ['docker', 'exec', '-i', container, 'mysql', '-uroot', '-pbastion_ci_only', '--batch', '--skip-column-names']
        if database:
            args.append(cls.database)
        return subprocess.run(args, input=sql, text=True, capture_output=True, check=True, timeout=60).stdout.strip()

    def setUp(self):
        self.command(f'DROP DATABASE IF EXISTS {self.database}; CREATE DATABASE {self.database} CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;', False)

    def tearDown(self):
        self.command(f'DROP DATABASE IF EXISTS {self.database};', False)

    def test_query_matches_actual_core_schema(self):
        migrations = Path(__file__).parents[2] / 'crates/core/migrations'
        for migration in sorted(migrations.glob('*.sql')):
            self.command(migration.read_text(encoding='utf-8'))
        tables = set(self.command('SHOW TABLES;').splitlines())
        self.assertTrue(set(RESTORED_CREDENTIAL_COLUMNS).issubset(tables))
        self.command(restored_credential_sql(tables))

    def test_failed_revocation_rolls_back_prior_updates(self):
        self.command('CREATE TABLE sessions(id INT,revoked_at DATETIME(6)) ENGINE=InnoDB; INSERT INTO sessions VALUES(1,NULL); CREATE TABLE trusted_devices(id INT) ENGINE=InnoDB;')
        with self.assertRaises(subprocess.CalledProcessError):
            self.command(restored_credential_sql({'sessions', 'trusted_devices'}))
        self.assertEqual(self.command('SELECT COUNT(*) FROM sessions WHERE revoked_at IS NULL;'), '1')

    def test_restored_live_and_previously_consumed_credentials(self):
        # Model a restored snapshot: row 1 is live again; row 2 was already
        # revoked in that snapshot and must retain its historical timestamp.
        tables = set(RESTORED_CREDENTIAL_COLUMNS)
        for table, column in RESTORED_CREDENTIAL_COLUMNS.items():
            extra = ', revocation_reason VARCHAR(48)' if table == 'oauth_grants' else ''
            self.command(f'CREATE TABLE {table}(id INT PRIMARY KEY, {column} DATETIME(6){extra}) ENGINE=InnoDB; INSERT INTO {table}(id,{column}) VALUES(1,NULL),(2,"2026-01-01");')
        self.command("CREATE TABLE oauth_access_tokens(id INT,expires_at DATETIME(6)); INSERT INTO oauth_access_tokens VALUES(1,UTC_TIMESTAMP()+INTERVAL 1 DAY);")
        self.command("CREATE TABLE mcp_quote_email_confirmations(id INT,confirmed_at DATETIME(6),denied_at DATETIME(6)); INSERT INTO mcp_quote_email_confirmations VALUES(1,NULL,NULL),(2,'2026-01-01',NULL);")
        self.command("CREATE TABLE mail_outbox(id INT,account_token_id INT,delivery_status VARCHAR(24),body_ciphertext BLOB,last_error_code VARCHAR(80)); INSERT INTO mail_outbox VALUES(1,1,'pending','synthetic',NULL),(2,NULL,'pending','business-message',NULL),(3,1,'sent','',NULL);")
        self.command("CREATE TABLE business_documents(id INT,amount DECIMAL(12,2)); INSERT INTO business_documents VALUES(1,125.50);")
        tables.update(['oauth_access_tokens', 'mcp_quote_email_confirmations', 'mail_outbox', 'business_documents'])
        sql = restored_credential_sql(tables)
        self.command(sql)
        self.command(sql)  # Safe to retry; historical revocations remain intact.
        for table, column in RESTORED_CREDENTIAL_COLUMNS.items():
            self.assertEqual(self.command(f'SELECT COUNT(*) FROM {table} WHERE {column} IS NULL;'), '0', table)
            self.assertEqual(self.command(f'SELECT DATE({column}) FROM {table} WHERE id=2;'), '2026-01-01', table)
        self.assertEqual(self.command('SELECT COUNT(*) FROM oauth_access_tokens WHERE expires_at>UTC_TIMESTAMP(6);'), '0')
        self.assertEqual(self.command('SELECT COUNT(*) FROM mcp_quote_email_confirmations WHERE confirmed_at IS NULL AND denied_at IS NULL;'), '0')
        self.assertEqual(self.command("SELECT delivery_status,LENGTH(body_ciphertext) FROM mail_outbox WHERE id=1;"), 'cancelled\t0')
        self.assertEqual(self.command("SELECT delivery_status FROM mail_outbox WHERE id=2;"), 'pending')
        self.assertEqual(self.command("SELECT delivery_status FROM mail_outbox WHERE id=3;"), 'sent')
        self.assertEqual(self.command('SELECT amount FROM business_documents;'), '125.50')


if __name__ == '__main__':
    unittest.main()
