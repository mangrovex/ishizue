"""Resolve and verify release image digests without pulling or running images."""
import argparse
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path

try:
    from .supply_chain import ROOT
except ImportError:
    from supply_chain import ROOT

DHI = {"postgres", "rabbitmq", "prometheus", "alertmanager", "grafana"}
SERVICES = DHI | {"jaeger", "otel"}
OTEL_VERSION = "0.167.0"
OTEL = f"otel/opentelemetry-collector-contrib:{OTEL_VERSION}"
OTEL_ARM64_DIGEST = "sha256:75321e1db056a04dcd01d966d1c9bfb617bf54fe61e22c006eca3bebc022b00e"
OTEL_REFERENCE = f"{OTEL}@{OTEL_ARM64_DIGEST}"
OTEL_SIGNER = (
    "https://github.com/open-telemetry/opentelemetry-collector-releases/"
    f".github/workflows/base-release.yaml@refs/tags/v{OTEL_VERSION}",
    "https://token.actions.githubusercontent.com",
)
DHI_KEY = "https://registry.scout.docker.com/keyring/dhi/latest.pub"
PROVENANCE = "https://slsa.dev/provenance/v1"
DIGEST = re.compile(r"sha256:[a-f0-9]{64}")
TAG = r"[A-Za-z0-9_][A-Za-z0-9_.-]{0,127}"


def command_json(*args):
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("COSIGN_", "SIGSTORE_", "DOCKER_SCOUT_"))}
    result = subprocess.run(args, capture_output=True, timeout=90, check=True, env=env)
    return json.loads(result.stdout)


def manifest(ref):
    return command_json(
        "docker", "buildx", "imagetools", "inspect", "--format", "{{json .Manifest}}", "--", ref,
    )


def arm64_digest(ref, descriptor):
    digest = descriptor["digest"]
    if not DIGEST.fullmatch(digest):
        raise ValueError("invalid registry digest")
    if "manifests" in descriptor:
        arm = [item["digest"] for item in descriptor["manifests"]
               if item.get("platform", {}).get("os") == "linux"
               and item.get("platform", {}).get("architecture") == "arm64"]
        if len(arm) != 1 or not DIGEST.fullmatch(arm[0]):
            raise ValueError("expected one linux/arm64 image manifest")
        return arm[0]
    config = command_json(
        "docker", "buildx", "imagetools", "inspect", "--format", "{{json .Image}}", "--", ref,
    )
    if (config.get("os"), config.get("architecture")) != ("linux", "arm64"):
        raise ValueError("expected a linux/arm64 image")
    return digest


def validate_tags(tags):
    if set(tags) != SERVICES or tags["otel"] != OTEL:
        raise ValueError(f"candidate tags must cover all services and preserve OpenTelemetry {OTEL_VERSION}")
    for name in DHI:
        if not isinstance(tags[name], str) or not re.fullmatch(rf"dhi[.]io/{name}:{TAG}", tags[name]):
            raise ValueError(f"{name} requires an exact Docker Hardened Images tag")
    if not isinstance(tags["jaeger"], str) or not re.fullmatch(
        rf"cgr[.]dev/[a-z0-9][a-z0-9-]*/jaeger:{TAG}", tags["jaeger"]
    ):
        raise ValueError("Jaeger requires an exact tag in the authorized Chainguard repository")


def jaeger_signer(path):
    policy = json.loads(path.read_text())
    identity, issuer = policy["jaeger"]["identity"], policy["jaeger"]["issuer"]
    if not all(isinstance(x, str) and x.startswith("https://") and not any(c.isspace() for c in x)
               for x in (identity, issuer)):
        raise ValueError("exact Jaeger signer identity and issuer required")
    return identity, issuer


def verify_provenance(ref, digest):
    with tempfile.TemporaryDirectory() as directory:
        output = Path(directory) / "provenance.json"
        subprocess.run([
            "docker", "scout", "attestation", "get", "--platform", "linux/arm64",
            "--predicate-type", PROVENANCE, "--verify", "--key", DHI_KEY,
            "--output", str(output), f"registry://{ref}",
        ], check=True, capture_output=True, timeout=90,
            env={k: v for k, v in os.environ.items()
                 if not k.startswith(("DOCKER_SCOUT_", "COSIGN_", "SIGSTORE_"))})
        statement = json.loads(output.read_text())
    if statement.get("predicateType") != PROVENANCE or not any(
        subject.get("digest", {}).get("sha256") == digest.removeprefix("sha256:")
        for subject in statement.get("subject", [])
    ):
        raise ValueError("signed provenance does not identify the selected ARM64 digest")


def verify_keyless(ref, digest, identity, issuer):
    signatures = command_json(
        "cosign", "verify", "--certificate-identity", identity,
        "--certificate-oidc-issuer", issuer, "--", ref,
    )
    if not any(sig["critical"]["image"]["docker-manifest-digest"] == digest
               for sig in signatures):
        raise ValueError("verified signature does not identify the selected ARM64 digest")


def verified_images(tags, signers, locked=None):
    validate_tags(tags)
    jaeger_identity = jaeger_signer(signers)
    references, evidence = {}, {}
    for name, tag in sorted(tags.items()):
        try:
            selected = locked[name] if locked else tag
            descriptor = manifest(selected)
            digest = arm64_digest(selected, descriptor)
            ref = f"{tag}@{digest}"
            if name == "otel" and ref != OTEL_REFERENCE:
                raise ValueError("OpenTelemetry must match the reviewed ARM64 digest")
            if locked and (ref != selected or descriptor["digest"] != digest):
                raise ValueError("lock must pin the ARM64 image manifest directly")
            if name in DHI:
                verify_provenance(ref, digest)
                method = "docker-scout-slsa"
            else:
                identity, issuer = jaeger_identity if name == "jaeger" else OTEL_SIGNER
                verify_keyless(ref, digest, identity, issuer)
                method = "cosign-keyless"
            references[name] = ref
            evidence[name] = {"reference": ref, "platform": "linux/arm64", "method": method}
            if name not in DHI:
                evidence[name].update({"identity": identity, "issuer": issuer})
        except subprocess.SubprocessError as exc:
            tool = " ".join(exc.cmd[:3]) if isinstance(exc.cmd, list) else "registry tool"
            raise ValueError(f"{name}: {tool} failed or timed out; check registry access and signatures") from exc
        except (KeyError, TypeError, ValueError, OSError) as exc:
            raise ValueError(f"{name}: manifest or signature verification failed") from exc
    return references, evidence


def write_private(path, data):
    fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    with os.fdopen(fd, "w") as output:
        json.dump(data, output, indent=2)
        output.write("\n")


def main():
    parser = argparse.ArgumentParser(description="Prepare a verified image lock draft for human review")
    parser.add_argument("--tags", required=True, type=Path)
    parser.add_argument("--signers", required=True, type=Path)
    args = parser.parse_args()
    try:
        references, evidence = verified_images(json.loads(args.tags.read_text()), args.signers)
        private = ROOT / ".readiness"
        private.mkdir(mode=0o700, exist_ok=True)
        if private.is_symlink() or private.stat().st_mode & 0o077:
            raise ValueError("private .readiness directory required")
        review = Path(tempfile.mkdtemp(prefix="image-lock-", dir=private))
        write_private(review / "image-signatures.json", evidence)
        write_private(review / "images.lock.draft.json", {"version": 1, "images": references})
        print(review.relative_to(ROOT))
    except (KeyError, TypeError, ValueError, OSError) as exc:
        parser.exit(1, f"Image lock draft blocked: {exc}\n")


if __name__ == "__main__":
    main()
