from pathlib import Path
import hashlib,json,subprocess,sys,xml.etree.ElementTree as ET
r=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(r))
from ops.supply_chain import check_cdx,load_images
subprocess.run([sys.executable,str(r/'scripts/validate-1j.py')],check=True)
lines=(r/'docs/migrations-1j.sha256').read_text().splitlines()
assert len(lines)==8
for line in lines:
 h,p=line.split(maxsplit=1);assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h
for p in (r/'scripts').glob('*.sh'):subprocess.run(['bash','-n',str(p)],check=True)
d=check_cdx(r/'docs/evidence/sbom/npm-lock.cdx.json')
lock=json.loads((r/'apps/arum-web/package-lock.json').read_text())['packages']
assert len(d['components'])==len(lock)-1==78
assert len([p for p in (r/'.run').glob('*.xml') if p.name[:2].isdigit() and 1<=int(p.name[:2])<=10])==10
for p in (r/'.run').glob('*.xml'):ET.parse(p)
tags=json.loads((r/'release-policy/image-tags.json').read_text())
example=json.loads((r/'release-policy/images.lock.example.json').read_text())
assert set(tags)==set(example['images']) and all(v is None for v in example['images'].values())
if (r/'release-policy/images.lock.json').exists():load_images(r)
assert (r/'openspec/changes/verification-release-readiness/tasks.md').is_file()
assert (r/'crates/arum-persistence/tests/release_readiness_lab.rs').is_file()
print('OK: 8 migration hashes, shell syntax, 78 npm lock components, 10 IDE configs, image policy, OpenSpec. Static only.')
