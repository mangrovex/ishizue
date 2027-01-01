import json
import subprocess
import unittest
from unittest.mock import patch

from ops.release_images import DHI, OTEL, PROVENANCE, arm64_digest, validate_tags, verified_images, verify_provenance


class ReleaseImageTests(unittest.TestCase):
    def test_requires_candidate_registries(self):
        tags = {service: f"dhi.io/{service}:candidate" for service in DHI}
        tags.update(jaeger="cgr.dev/example/jaeger:2", otel=OTEL)
        validate_tags(tags)
        tags["postgres"] = "postgres:17"
        with self.assertRaisesRegex(ValueError, "Docker Hardened Images"):
            validate_tags(tags)

    def test_rejects_repointed_otel_tag(self):
        tags = {service: f"dhi.io/{service}:candidate" for service in DHI}
        tags.update(jaeger="cgr.dev/example/jaeger:2", otel=OTEL)
        digest = "sha256:" + "2" * 64
        with (
            patch("ops.release_images.jaeger_signer", return_value=("https://signer", "https://issuer")),
            patch("ops.release_images.manifest", return_value={"digest": digest}),
            patch("ops.release_images.arm64_digest", return_value=digest),
            patch("ops.release_images.verify_provenance"),
            patch("ops.release_images.verify_keyless"),
        ):
            with self.assertRaisesRegex(ValueError, "otel: manifest or signature verification failed"):
                verified_images(tags, signers=None)

    def test_rejects_index_without_arm64(self):
        with self.assertRaisesRegex(ValueError, "expected one linux/arm64"):
            arm64_digest("example.invalid/image:1", {
                "digest": "sha256:" + "1" * 64,
                "manifests": [{
                    "digest": "sha256:" + "2" * 64,
                    "platform": {"os": "linux", "architecture": "amd64"},
                }],
            })

    def test_provenance_must_match_selected_digest(self):
        digest = "sha256:" + "2" * 64

        def scout(args, **kwargs):
            from pathlib import Path
            self.assertIn("--verify", args)
            self.assertNotIn("--skip-tlog", args)
            Path(args[args.index("--output") + 1]).write_text(json.dumps({
                "predicateType": PROVENANCE,
                "subject": [{"digest": {"sha256": "3" * 64}}],
            }))
            return subprocess.CompletedProcess(args, 0)

        with patch("ops.release_images.subprocess.run", side_effect=scout):
            with self.assertRaisesRegex(ValueError, "selected ARM64 digest"):
                verify_provenance("dhi.io/postgres:17@" + digest, digest)
