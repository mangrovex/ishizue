import hashlib
import io
import tempfile
import unittest
import zipfile
from pathlib import Path

from ops.package_candidate import write_distribution_licenses
from ops.supply_chain import distribution_license_files


class PackageLicenseTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.notices = self.root / "release-policy" / "third-party-notices"
        (self.notices / "dependency").mkdir(parents=True)
        (self.root / "LICENSE").write_text("Project license\n")
        (self.notices / "NOTICE.md").write_text("Dependency attribution\n")
        (self.notices / "dependency" / "LICENSE").write_text("Dependency license\n")

    def hashes(self):
        return {
            name: hashlib.sha256(path.read_bytes()).hexdigest()
            for name, path in distribution_license_files(self.root).items()
        }

    def test_zip_preserves_project_license_and_nested_notices(self):
        output = io.BytesIO()
        with zipfile.ZipFile(output, "w") as bundle:
            write_distribution_licenses(bundle, self.hashes(), self.root)
        with zipfile.ZipFile(output) as bundle:
            self.assertIsNone(bundle.testzip())
            self.assertEqual(bundle.read("LICENSE"), b"Project license\n")
            self.assertEqual(bundle.read("licenses/third-party/NOTICE.md"), b"Dependency attribution\n")
            self.assertEqual(bundle.read("licenses/third-party/dependency/LICENSE"), b"Dependency license\n")

    def test_missing_or_symlinked_notices_are_rejected(self):
        notice = self.notices / "NOTICE.md"
        notice.unlink()
        (self.notices / "dependency" / "LICENSE").unlink()
        with self.assertRaisesRegex(ValueError, "must contain files"):
            distribution_license_files(self.root)
        notice.symlink_to(self.root / "LICENSE")
        with self.assertRaisesRegex(ValueError, "symlink"):
            distribution_license_files(self.root)

    def test_notice_changed_after_validation_is_rejected(self):
        hashes = self.hashes()
        (self.notices / "dependency" / "LICENSE").write_text("Changed after review\n")
        with zipfile.ZipFile(io.BytesIO(), "w") as bundle:
            with self.assertRaisesRegex(ValueError, "changed after validation"):
                write_distribution_licenses(bundle, hashes, self.root)

    def test_notice_removed_after_validation_is_rejected(self):
        hashes = self.hashes()
        (self.notices / "dependency" / "LICENSE").unlink()
        with zipfile.ZipFile(io.BytesIO(), "w") as bundle:
            with self.assertRaisesRegex(ValueError, "license files changed after validation"):
                write_distribution_licenses(bundle, hashes, self.root)
