#!/usr/bin/env python3
"""SBOM/security tooling. Reports are private; scanner failure is a gate failure."""
import argparse,json,os,re,shutil,subprocess,tempfile,tomllib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
EXCLUDED={".git",".idea",".ops",".secrets",".readiness","release","target","node_modules","dist","test-results","playwright-report","__pycache__"}
def files(root=ROOT):
    for base,dirs,names in os.walk(root,followlinks=False):
        dirs[:]=sorted(d for d in dirs if d not in EXCLUDED and not (Path(base)==root/"docs" and d=="evidence"))
        for d in dirs:
            if (Path(base)/d).is_symlink():raise ValueError("source symlink denied")
        for name in sorted(names):
            p=Path(base)/name
            if name in {".env","http-client.private.env.json"} or (name.startswith(".env.") and name!=".env.example") or name.endswith((".sqlite",".dump",".log",".pyc")):continue
            if p.is_symlink():raise ValueError("source symlink denied")
            if p.is_file():yield p
def fingerprint(root=ROOT):
    import hashlib
    h=hashlib.sha256()
    for p in sorted(files(root)):
        h.update(p.relative_to(root).as_posix().encode());h.update(b"\0");h.update(hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()
def load_images(root=ROOT):
    tags=json.loads((root/"release-policy/image-tags.json").read_text())
    d=json.loads((root/"release-policy/images.lock.json").read_text())
    if set(d)!={"version","images"} or d["version"]!=1 or set(d["images"])!=set(tags):raise ValueError("invalid image lock")
    for k,v in d["images"].items():
        if not isinstance(v,str) or not re.fullmatch(re.escape(tags[k])+r"@sha256:[a-f0-9]{64}",v):
            raise ValueError("image lock must pin the reviewed tag/repository and digest")
    return d["images"]
def check_cdx(p):
    d=json.loads(p.read_text())
    if d.get("bomFormat")!="CycloneDX" or not isinstance(d.get("components"),list) or not d["components"]:raise ValueError("empty or invalid CycloneDX")
    return d

def distribution_license_files(root=ROOT):
    notice_dir = root / "release-policy" / "third-party-notices"
    if notice_dir.is_symlink() or not notice_dir.is_dir():
        raise ValueError("reviewed release-policy/third-party-notices directory required")
    fileset = {"LICENSE": root / "LICENSE"}
    for path in sorted(notice_dir.rglob("*")):
        if path.is_symlink():
            raise ValueError("symlink in third-party notices: " + path.name)
        if path.is_dir():
            continue
        archive_path = "licenses/third-party/" + path.relative_to(notice_dir).as_posix()
        fileset[archive_path] = path
    if len(fileset) == 1:
        raise ValueError("third-party notices directory must contain files")
    for name, path in fileset.items():
        if path.is_symlink() or not path.is_file() or not path.stat().st_size:
            raise ValueError("missing or empty distribution license file: " + name)
    return fileset

def candidate_artifacts(report_dir):
    """Hash the freshly built candidate contents; do not accept missing files."""
    import hashlib
    fileset=distribution_license_files(ROOT)
    for n in ("arum-api","arum-integration","arum-governance","migrate","izu"):
        fileset["bin/"+n]=ROOT/"target/release"/n
    web=ROOT/"apps/arum-web/dist"
    if not (web/"index.html").is_file():raise ValueError("missing built SPA")
    for p in sorted(web.rglob("*")):
        if p.is_symlink():raise ValueError("build symlink denied")
        if p.is_file():fileset["web/"+p.relative_to(web).as_posix()]=p
    for n in ("npm","rust",*load_images()):
        p=report_dir/(n+".cdx.json");check_cdx(p);fileset["sbom/"+n+".cdx.json"]=p
    hashes={}
    for n,p in fileset.items():
        if not p.is_file() or p.is_symlink() or not p.stat().st_size:raise ValueError("missing candidate artifact: "+n)
        with p.open("rb") as f:hashes[n]=hashlib.file_digest(f,"sha256").hexdigest()
    return hashes
def npm_sbom(out):
    with out.open("w") as f:subprocess.run(["npm","sbom","--package-lock-only","--sbom-format=cyclonedx","--offline"],cwd=ROOT/"apps/arum-web",stdout=f,check=True)
    d=check_cdx(out)
    lock=json.loads((ROOT/"apps/arum-web/package-lock.json").read_text())["packages"]
    if len(d["components"])!=len(lock)-1:raise ValueError("unexpected npm inventory cardinality")
def rust_sbom(out):
    lock=ROOT/"Cargo.lock"
    if not lock.is_file():raise ValueError("reviewed Cargo.lock required")
    with tempfile.TemporaryDirectory() as t:
        temp=Path(t);shutil.copy2(lock,temp/"Cargo.lock");shutil.copy2(ROOT/"Cargo.toml",temp/"Cargo.toml")
        for p in files():
            if p.name=="Cargo.toml" and p!=ROOT/"Cargo.toml":
                target=temp/p.relative_to(ROOT);target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,target)
        with out.open("w") as f:subprocess.run(["syft","scan","dir:"+str(temp),"-o","cyclonedx-json"],stdout=f,check=True)
    declared={(x["name"],x["version"]) for x in tomllib.loads(lock.read_text())["package"] if "source" in x}
    got={(x.get("name"),x.get("version")) for x in check_cdx(out)["components"] if x.get("purl","").startswith("pkg:cargo/")}
    if not declared or not declared<=got:raise ValueError("Rust lock packages missing from inventory")
def source_scan(out):
    with tempfile.TemporaryDirectory() as t:
        temp=Path(t)
        import hashlib
        for p in files():
            # Only exact existing synthetic test key, never a broad path or rule ignore.
            if p.relative_to(ROOT).as_posix()== "apps/arum-api/tests/fixtures/TEST_ONLY_private.pem" and hashlib.sha256(p.read_bytes()).hexdigest()=="f4ead3ca1ade96dc7b38acc0dc42af850c8adc261a610450518fcd4f09b4694c":
                continue
            target=temp/p.relative_to(ROOT);target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,target)
        # Separate project snapshot from lab credentials and build logs.
        subprocess.run(["gitleaks","dir",str(temp),"--redact=100","--no-banner","--report-format=json","--report-path",str(out/"gitleaks.json")],check=True,cwd=temp)
        subprocess.run(["trivy","fs","--scanners","vuln,misconfig","--severity","HIGH,CRITICAL","--exit-code","1","--ignorefile","/dev/null","--format","json","--output",str(out/"trivy-source.json"),str(temp)],check=True,cwd=temp)
def image_scan(out):
    host=subprocess.check_output(["docker","context","inspect","--format","{{.Endpoints.docker.Host}}"],text=True).strip()
    if not host.startswith("unix://"):raise ValueError("image scans require the preflight's local Docker socket")
    image_env={**os.environ,"DOCKER_HOST":host}
    for k,ref in load_images().items():
        subprocess.run(["docker","pull","--platform","linux/arm64",ref],check=True)
        with (out/f"{k}.cdx.json").open("w") as f:subprocess.run(["syft","scan","docker:"+ref,"-o","cyclonedx-json"],stdout=f,env=image_env,check=True)
        check_cdx(out/f"{k}.cdx.json")
        subprocess.run(["trivy","image","--image-src","docker","--scanners","vuln","--severity","HIGH,CRITICAL","--exit-code","1","--ignorefile","/dev/null","--format","json","--output",str(out/f"{k}.trivy.json"),ref],env=image_env,check=True)
def audit_rust(out):
    p=out/"cargo-audit.json"
    with p.open("w") as f:subprocess.run(["cargo","audit","--json"],cwd=ROOT,stdout=f,check=True)
    d=json.loads(p.read_text())
    if d.get("vulnerabilities",{}).get("found",True) or any(d.get("warnings",{}).values()):raise ValueError("Rust advisories or warnings require review")
def main():
    p=argparse.ArgumentParser();p.add_argument("mode",choices=["npm","rust","source-scan","images","cargo-audit"]);p.add_argument("output",type=Path)
    a=p.parse_args();out=a.output.resolve();out.mkdir(mode=0o700,parents=True,exist_ok=True)
    if out.stat().st_mode&0o077:raise SystemExit("private output directory required")
    if a.mode=="npm":npm_sbom(out/"npm.cdx.json")
    elif a.mode=="rust":rust_sbom(out/"rust.cdx.json")
    elif a.mode=="source-scan":source_scan(out)
    elif a.mode=="images":image_scan(out)
    else:audit_rust(out)
    print("Requested supply-chain check completed")
if __name__=="__main__":main()
