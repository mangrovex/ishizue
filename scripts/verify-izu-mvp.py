#!/usr/bin/env python3
"""Check the local CLI against a disposable workspace without services."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(sys.argv[1]).resolve()


def call(*args, cwd, error=None, structured=True):
    options = [*args, "--json"] if structured else list(args)
    process = subprocess.run([BINARY, *map(str, options)], cwd=cwd, capture_output=True, text=True)
    if error:
        assert process.returncode != 0, process.stdout
        report = json.loads(process.stderr)
        assert report["schema_version"] == 1 and not report["ok"], report
        assert report["diagnostic"]["code"] == error, report
        assert report["diagnostic"]["location"], report
        return report
    assert process.returncode == 0, process.stderr
    if not structured:
        return process.stdout
    report = json.loads(process.stdout)
    assert report["schema_version"] == 1 and report["ok"], report
    return report["result"]


def project(path, paths, version=1):
    (path / "izu.json").write_text(json.dumps({"schema_version": version, "modules": paths}))


def verify(root):
    assert "module plan" in call("--help", cwd=root, structured=False)
    assert call("--version", cwd=root, structured=False).startswith("izu ")
    historical = call("plan", ROOT / "modules/sales.core", ROOT / "modules/sales.review",
                      cwd=root, structured=False)
    assert historical.startswith("Digest: ") and "sales.review" in historical
    rejected = subprocess.run([BINARY, "active", "3"], cwd=root, capture_output=True, text=True)
    assert rejected.returncode and "synthetic tenants" in rejected.stderr

    workspace = root / "project"
    call("init", workspace, cwd=root, structured=False)
    collision = subprocess.run([BINARY, "init", workspace], cwd=root, capture_output=True, text=True)
    assert collision.returncode and "OUTPUT_EXISTS" in collision.stderr
    empty = root / "empty"
    empty.mkdir()
    collision = subprocess.run([BINARY, "init", empty], cwd=root, capture_output=True, text=True)
    assert collision.returncode and list(empty.iterdir()) == []
    racers = [subprocess.Popen([BINARY, "init", root / "race"], cwd=root,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) for _ in range(2)]
    assert sorted(process.wait() for process in racers) == [0, 1]
    assert not list(root.glob(".izu-stage-*"))
    assert json.loads((workspace / "izu.json").read_text())["modules"] == []
    call("module", "new", "example.a", cwd=workspace, structured=False)
    call("module", "new", "example.b", cwd=workspace, structured=False)
    call("module", "new", "example.a", cwd=workspace, error="USAGE")
    duplicate = subprocess.run([BINARY, "module", "new", "example.a"], cwd=workspace,
                               capture_output=True, text=True)
    assert duplicate.returncode and "OUTPUT_EXISTS" in duplicate.stderr
    assert not (workspace / "--json").exists()
    assert not list((workspace / "modules").glob(".izu-stage-*"))
    case_paths = ["modules/example.a", "modules/example.b"]
    project(workspace, case_paths, version=2)
    call("module", "validate", cwd=workspace, error="PROJECT_VERSION")
    project(workspace, ["../example.a"])
    call("module", "validate", cwd=workspace, error="MODULE_PATH")
    external = workspace / "external"
    external.symlink_to(root, target_is_directory=True)
    project(workspace, ["external"])
    call("module", "validate", cwd=workspace, error="MODULE_PATH")
    external.unlink()

    base = workspace / case_paths[0]
    other = workspace / case_paths[1]
    a_text = (base / "module.toml").read_text()
    b_text = (other / "module.toml").read_text()
    (base / "module.toml").write_text(a_text + '"example.b" = "0.1"\n')
    project(workspace, case_paths[:1])
    call("module", "validate", cwd=workspace, error="DEPENDENCY")
    project(workspace, case_paths)
    (other / "module.toml").write_text(b_text + '"example.a" = "0.1"\n')
    call("module", "validate", cwd=workspace, error="DEPENDENCY_CYCLE")
    (other / "module.toml").write_text(b_text)

    app = base / "application.json"
    app.write_text(json.dumps({"version": 1, "menus": [], "models": {"example.a.record": {
        "label": "Request", "create": [], "edit": [],
        "fields": {"name": {"label": "Name", "kind": "text", "required": False,
                            "read": ["viewer", "supervisor"], "write": []}},
        "view": {"form": ["name"], "list": ["name"]},
        "actions": {"apply": {"label": "Apply", "roles": ["unregistered_role"],
                              "when": [{"op": "eq", "field": "name", "value": "old"}],
                              "set": {"name": "new"}}},
    }}}))
    call("module", "validate", cwd=workspace, error="APPLICATION_CONTRACT")
    app.unlink()
    call("module", "validate", cwd=workspace)
    first = call("module", "plan", "--write-lock", cwd=workspace)
    assert first["lock"]["order"] == ["example.b", "example.a"]
    assert first["lock"]["modules"]["example.a"]["dependencies"] == {"example.b": "0.1.0"}
    lock = (workspace / "izu.lock").read_bytes()
    project(workspace, case_paths[::-1])
    assert call("module", "plan", "--locked", cwd=workspace) == first
    assert (workspace / "izu.lock").read_bytes() == lock

    notice = base / "NOTICE"
    original = notice.read_bytes()
    notice.write_bytes(original + b"additional text\n")
    bad = root / "bad.tar"
    call("module", "pack", "example.a", "--locked", "--out", bad, cwd=workspace, error="LOCK_MISMATCH")
    assert not bad.exists()
    assert (workspace / "izu.lock").read_bytes() == lock
    notice.write_bytes(original)
    notice.unlink()
    notice.symlink_to(other / "NOTICE")
    call("module", "pack", "example.a", "--locked", "--out", bad, cwd=workspace, error="INPUT_FILE")
    notice.unlink()
    notice.write_bytes(original)
    excluded = base / ".env"
    excluded.touch()
    call("module", "pack", "example.a", "--locked", "--out", bad, cwd=workspace, error="EXCLUDED_FILE")
    excluded.unlink()
    assert not bad.exists() and not list(workspace.glob(".izu-stage-*"))

    first_tar, second_tar = root / "first.tar", root / "second.tar"
    one = call("module", "pack", "example.a", "--locked", "--out", first_tar, cwd=workspace)
    copy = root / "second-checkout"
    shutil.copytree(workspace, copy)
    two = call("module", "pack", "example.a", "--locked", "--out", second_tar, cwd=copy)
    assert first_tar.read_bytes() == second_tar.read_bytes() and one == two
    assert one["digest"] == "sha256:" + hashlib.sha256(first_tar.read_bytes()).hexdigest()
    with tarfile.open(first_tar) as archive:
        listing = archive.getmembers()
        assert {entry.name for entry in listing} == {"module.toml", "models.json", "LICENSE", "NOTICE",
                                                      "izu-package.json"}
        assert all(entry.isfile() and entry.mtime == entry.uid == entry.gid == 0 for entry in listing)
        metadata = json.load(archive.extractfile("izu-package.json"))
        assert metadata["license"] == "MIT"
        for name, sha in metadata["files"].items():
            assert sha == "sha256:" + hashlib.sha256(archive.extractfile(name).read()).hexdigest()
    call("module", "pack", "example.a", "--locked", "--out", first_tar, cwd=workspace, error="OUTPUT_EXISTS")
    assert first_tar.read_bytes() == second_tar.read_bytes()
    print("PASS: compatible commands, atomic scaffold, diagnostics, deterministic lock and USTAR")

    example = root / "sales-demo"
    shutil.copytree(ROOT / "examples/izu-sales", example)
    call("module", "validate", cwd=example)
    call("module", "plan", "--write-lock", cwd=example)
    call("module", "plan", "--locked", cwd=example)
    call("module", "pack", "example.sales", "--locked", "--out", root / "sales-demo.tar", cwd=example)
    print("PASS: community sales example")

    catalog = root / "community-crm"
    (catalog / "modules").mkdir(parents=True)
    sales = catalog / "modules/sales.core"
    shutil.copytree(ROOT / "modules/sales.core", sales)
    shutil.copyfile(ROOT / "LICENSE", sales / "LICENSE")
    (sales / "NOTICE").write_text("Dependencia interna de Ishizue para este laboratorio.\n")
    shutil.copytree(ROOT / "modules/community/crm.opportunity", catalog / "modules/crm.opportunity")
    project(catalog, ["modules/crm.opportunity", "modules/sales.core"])
    plan = call("module", "plan", "--write-lock", cwd=catalog)
    assert plan["lock"]["order"] == ["sales.core", "crm.opportunity"]
    call("module", "pack", "crm.opportunity", "--locked", "--out", root / "crm.tar", cwd=catalog)
    print("PASS: community CRM and its open dependency")



with tempfile.TemporaryDirectory(prefix="izu-mvp-", dir=os.environ.get("IZU_TEST_TMPDIR")) as directory:
    verify(Path(directory))
