import unittest,tempfile,json
from pathlib import Path
from ops.readiness import ALL,technical_candidate
from ops.supply_chain import load_images,fingerprint,check_cdx
class ReadinessTests(unittest.TestCase):
 def setUp(self): self.stages={k:{"status":"PASS"} for k in ALL}
 def test_no_partial_profile_candidate(self):
  self.assertFalse(technical_candidate("lab",self.stages,True,True,True))
  self.assertFalse(technical_candidate("release",self.stages,False,True,True))
  self.assertFalse(technical_candidate("release",self.stages,True,False,True))
  self.assertFalse(technical_candidate("release",self.stages,True,True,False))
  self.assertTrue(technical_candidate("release",self.stages,True,True,True))
 def test_failed_or_missing_stage(self):
  for status in ["FAIL","BLOCKED","NOT_RUN","RUNNING"]:
   self.stages["rust-sbom"]["status"]=status
   self.assertFalse(technical_candidate("release",self.stages,True,True,True))
 def test_digest_lock_rejects_tag_and_wrong_repository(self):
  with tempfile.TemporaryDirectory() as t:
   root=Path(t);p=root/"release-policy";p.mkdir()
   (p/"image-tags.json").write_text(json.dumps({"postgres":"postgres:17"}))
   f=p/"images.lock.json"
   for ref in ["postgres:17","wrong:17@sha256:"+"1"*64,None]:
    f.write_text(json.dumps({"version":1,"images":{"postgres":ref}}))
    with self.assertRaises(ValueError):load_images(root)
   good="postgres:17@sha256:"+"1"*64
   f.write_text(json.dumps({"version":1,"images":{"postgres":good}}))
   self.assertEqual(load_images(root),{"postgres":good})
 def test_fingerprint_tracks_code_not_lab_files(self):
  with tempfile.TemporaryDirectory() as t:
   root=Path(t);(root/"Cargo.toml").write_text("x")
   a=fingerprint(root);(root/".env").write_text("fake")
   (root/"target").mkdir();(root/"target"/"artifact").write_text("temp")
   self.assertEqual(a,fingerprint(root));(root/"Cargo.toml").write_text("y")
   self.assertNotEqual(a,fingerprint(root))
 def test_empty_cdx_rejected(self):
  with tempfile.TemporaryDirectory() as t:
   p=Path(t)/"bom.json";p.write_text('{"bomFormat":"CycloneDX","components":[]}')
   with self.assertRaises(ValueError):check_cdx(p)
