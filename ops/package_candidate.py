#!/usr/bin/env python3
import argparse,hashlib,json,platform,zipfile
from pathlib import Path
try:
 from .readiness import technical_candidate
 from .supply_chain import ROOT,fingerprint,check_cdx,load_images,candidate_artifacts,distribution_license_files
except ImportError:
 from readiness import technical_candidate
 from supply_chain import ROOT,fingerprint,check_cdx,load_images,candidate_artifacts,distribution_license_files

def write_distribution_licenses(bundle, expected_hashes, root=ROOT):
 notices=distribution_license_files(root)
 expected_paths={name for name in expected_hashes if name=="LICENSE" or name.startswith("licenses/third-party/")}
 if set(notices)!=expected_paths:
  raise ValueError("distribution license files changed after validation")
 for archive_path, source in notices.items():
  contents=source.read_bytes()
  if hashlib.sha256(contents).hexdigest()!=expected_hashes.get(archive_path):
   raise ValueError("distribution license changed after validation: "+archive_path)
  bundle.writestr(archive_path, contents)

def main():
 p=argparse.ArgumentParser();p.add_argument("summary",type=Path);a=p.parse_args()
 s=a.summary.resolve()
 if ROOT/".readiness" not in s.parents or s.name!="summary.json":raise SystemExit("Use local readiness summary")
 d=json.loads(s.read_text());
 if d.get("phase")!="2A" or d.get("version")!="0.12.0":raise SystemExit("Wrong release evidence version")
 unchanged=d.get("source_sha256")==fingerprint()
 if not d.get("technical_candidate_verified") or not technical_candidate(d.get("profile"),d["stages"],unchanged,(ROOT/"Cargo.lock").is_file(),bool(load_images())):raise SystemExit("Technical candidate gate not satisfied")
 images=load_images();reports=s.parent/"reports"
 for n in ["npm","rust",*images]:check_cdx(reports/(n+".cdx.json"))
 if d.get("artifact_sha256")!=candidate_artifacts(reports):raise SystemExit("Candidate artifacts changed after validation")
 # This is an unsigned, local candidate; human release approval is separate.
 out=ROOT/"release";out.mkdir(mode=0o700,exist_ok=True)
 z=out/("ishizue-0.12.0-candidate-"+platform.system().lower()+"-"+platform.machine()+".zip")
 if z.exists():raise SystemExit("Candidate exists; do not overwrite")
 bins=["arum-api","arum-integration","arum-governance","migrate","izu"]
 with zipfile.ZipFile(z,"x",zipfile.ZIP_DEFLATED) as b:
  write_distribution_licenses(b,d["artifact_sha256"])
  for name in bins:b.write(ROOT/"target/release"/name,"bin/"+name)
  for folder,arc in [(ROOT/"apps/arum-web/dist","web"),(ROOT/"contracts","contracts"),(ROOT/"localizations","localizations"),(ROOT/"crates/arum-persistence/migrations","migrations")]:
   if not folder.is_dir():raise SystemExit("Missing build or contract")
   for f in sorted(folder.rglob("*")):
    if f.is_file() and not f.is_symlink():b.write(f,arc+"/"+f.relative_to(folder).as_posix())
  b.write(ROOT/"Cargo.lock","Cargo.lock")
  b.write(ROOT/"apps/arum-web/package-lock.json","package-lock.json")
  b.write(ROOT/"release-policy/images.lock.json","images.lock.json")
  b.write(s,"verification-summary.json")
  for n in ["npm","rust",*images]:b.write(reports/(n+".cdx.json"),"sbom/"+n+".cdx.json")
 with zipfile.ZipFile(z) as b:
  if b.testzip() is not None:raise SystemExit("Bad candidate archive")
 checksum=hashlib.sha256(z.read_bytes()).hexdigest();(out/(z.name+".sha256")).write_text(checksum+"  "+z.name+"\n");print("Unsigned candidate generated; no deployment or release approval.")
if __name__=="__main__":main()
