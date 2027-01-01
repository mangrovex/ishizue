from pathlib import Path
import sys
import hashlib,json,re,subprocess,xml.etree.ElementTree as ET,yaml
from jsonschema import Draft202012Validator
r=Path(__file__).resolve().parents[1]
subprocess.run([sys.executable,str(r/'scripts/validate-1i.py')],check=True)
lines=(r/'docs/migrations-1i.sha256').read_text().splitlines();assert len(lines)==7
for line in lines:
 h,p=line.split(maxsplit=1);assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h
sql=(r/'crates/arum-persistence/migrations/0008_governance.sql').read_text()
for t in ['governance_scope','security_restriction','governance_event']:assert f'ALTER TABLE arum.{t} FORCE ROW LEVEL SECURITY' in sql
assert 'AS RESTRICTIVE FOR UPDATE' in sql and 'AS RESTRICTIVE FOR INSERT' in sql
assert 'REVOKE ALL ON FUNCTION arum.capture_governance() FROM PUBLIC' in sql and 'SET search_path=pg_catalog,pg_temp' in sql
assert not re.search(r'GRANT\s+(?:INSERT|UPDATE|DELETE).* ON arum.governance_event TO arum_(?:app|governor|auditor|worker)',sql)
s=json.loads((r/'contracts/schemas/security-restriction-v1.schema.json').read_text());Draft202012Validator.check_schema(s)
v=Draft202012Validator(s);v.validate({'actor_id':10,'denied':['quote.approve'],'approval_limit_minor':100})
assert not v.is_valid({'actor_id':10,'denied':['unknown'],'approval_limit_minor':0})
perms=s['properties']['denied']['items']['enum'];src=(r/'crates/arum-security/src/lib.rs').read_text()
assert len(perms)==12 and all(f'"{p}"' in src and f"'{p}'" in sql for p in perms)
for p in [r/'crates/arum-persistence/src/lib.rs',r/'crates/arum-persistence/src/declarative.rs',r/'crates/arum-persistence/src/workflow.rs']:
 for line in p.read_text().splitlines():
  if 'UnitOfWork::begin(' in line:assert 'Permission::' in line,p
for p in (r/'.run').glob('*.xml'):
 root=ET.parse(p).getroot();assert root.find('.//envs') is not None and len(root.find('.//envs'))==0
assert len(list((r/'.run').glob('0[1-7]-*.xml')))==7
spec_paths = (
    r/'openspec/changes/identity-governance-audit/specs/security-governance/spec.md',
    r/'openspec/specs/security-governance/spec.md',
)
assert any(path.is_file() for path in spec_paths), "Missing active or synchronized security governance specification"
assert 'ARUM_GOVERNOR_PASSWORD' in yaml.safe_load((r/'compose.yaml').read_text())['services']['postgres']['environment']
print("OK: seven migration hashes, 0008 RLS/grants source, 12 permission contract, typed entrypoints, 7 RustRover XML configs. Static only.")
