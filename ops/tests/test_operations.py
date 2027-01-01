import sqlite3,tempfile,unittest
from pathlib import Path
from ops.incidents import open_db,report,transition,import_alerts
from ops.supervise import delay
class OpsTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.db=open_db(Path(self.temp.name)/"private"/"inc.sqlite")
    def tearDown(self):self.db.close();self.temp.cleanup()
    def test_lifecycle_dedup_reopen(self):
        i=report(self.db,"OutboxDead","operator")
        self.assertEqual(i,report(self.db,"OutboxDead","operator"))
        with self.assertRaises(ValueError):transition(self.db,i,"resolve","operator","service_restored")
        transition(self.db,i,"acknowledge","operator","investigating")
        transition(self.db,i,"resolve","operator","service_restored")
        self.assertNotEqual(i,report(self.db,"OutboxDead","operator"))
        self.assertEqual(self.db.execute("select count(*) from history").fetchone()[0],4)
    def test_import_minimizes_data(self):
        rows=[{"labels":{"alertname":"ApiNotReady","tenant":"secret"},"status":{"state":"active"}},{"labels":{"alertname":"ApiNotReady"},"status":{"state":"active"}},{"labels":{"alertname":"OutboxDead"},"status":{"state":"suppressed"}}]
        self.assertEqual(len(import_alerts(self.db,rows,"operator")),1)
        self.assertNotIn("secret","".join(self.db.iterdump()))
    def test_history_guard(self):
        report(self.db,"OutboxDead","operator")
        with self.assertRaises(sqlite3.Error):self.db.execute("delete from history")
    def test_unsafe_database_mode(self):
        p=Path(self.temp.name)/"unsafe.sqlite";p.touch();p.chmod(0o644)
        with self.assertRaises(ValueError):open_db(p)
    def test_retry_budget(self):
        self.assertEqual([delay(i) for i in range(1,5)],[2,4,8,16]); self.assertEqual(delay(100),60)
