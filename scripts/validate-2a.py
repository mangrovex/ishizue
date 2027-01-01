#!/usr/bin/env python3
"""Source checks only. No claim of SQL execution, Rust runtime or regulatory compliance."""
from pathlib import Path
import hashlib,json,re,subprocess,sys,tomllib,xml.etree.ElementTree as ET,yaml
from jsonschema import Draft202012Validator
r=Path(__file__).resolve().parents[1]
subprocess.run([sys.executable,str(r/'scripts/validate-1k.py')],check=True)
for phase in ('1d','1e','1f'):
 subprocess.run([sys.executable,str(r/f'scripts/validate-{phase}.py')],check=True)
lines=(r/'docs/migrations-2a.sha256').read_text().splitlines()
assert len(lines)==9
for line in lines:
 h,p=line.split(maxsplit=1);assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h
sql=(r/'crates/arum-persistence/migrations/0009_business_foundation.sql').read_text()
for x in ['FORCE ROW LEVEL SECURITY','foundation_read','foundation_insert','foundation_update','foundation_audit','foundation_revision',"arum.member_role(tenant_id,company_id)='supervisor'","'app.read'","'app.create'","'app.edit'",'FOREIGN KEY(tenant_id,company_id,category_kind,category_id)','FOREIGN KEY(tenant_id,company_id,unit_kind,unit_id)','REVOKE ALL ON FUNCTION arum.capture_foundation() FROM PUBLIC']:
 assert x in sql,x
assert 'DELETE ON arum.business_master' not in sql
d=yaml.safe_load((r/'contracts/api/openapi.yaml').read_text())
ops=[o for p,v in d['paths'].items() if '/foundation/' in p for m,o in v.items() if m in {'get','post','patch'}]
assert len(ops)==5 and all(o['security']==[{'oidc':[]}] for o in ops)
assert len({o['operationId'] for o in ops})==5
schemas=d['components']['schemas']
def deref(o):
 if isinstance(o,dict):
  if '$ref' in o:return deref(schemas[o['$ref'].split('/')[-1]])
  return {k:deref(v) for k,v in o.items()}
 if isinstance(o,list):return [deref(v) for v in o]
 return o
for o in ['FoundationCreate','FoundationEdit','FoundationMaster','FoundationPage','CountryProfiles']:
 Draft202012Validator.check_schema(deref(schemas[o]))
fields={'code':'TEST-1','name':'Synthetic Party','active':True,'customer':True,'supplier':True,'country':'EC'}
v=Draft202012Validator(deref(schemas['FoundationCreate']))
assert v.is_valid({'id':1,'fields':fields})
assert not v.is_valid({'id':0,'fields':fields})
assert not v.is_valid({'id':1,'fields':{**fields,'tenant_id':2}})
assert not v.is_valid({'id':1,'fields':{**fields,'code':'bad code'}})
profiles=[json.loads(p.read_text()) for p in (r/'localizations').glob('*.json')]
assert {p['country'] for p in profiles}=={'EC','US'}
for p in profiles:
 assert p['fiscal_engine'] is False and p['profile_version']==1
 assert f"('{p['country']}','{p['name']}','{p['currency']}','{p['locale']}',{p['profile_version']})" in sql
assert 'crates/arum-foundation' in tomllib.loads((r/'Cargo.toml').read_text())['workspace']['members']
assert len(list((r/'.run').glob('*.xml')))==12
for p in (r/'.run').glob('*.xml'):
 env=ET.parse(p).find('.//envs');assert env is not None and len(env)==0
assert 'business_master country_profile' in (r/'scripts/backup-restore-1k.sh').read_text()
assert 'validate-2a.py' in (r/'ops/readiness.py').read_text()
spec_paths = (
    r/'openspec/changes/business-foundation-engine/specs/business-foundation/spec.md',
    r/'openspec/specs/business-foundation/spec.md',
)
assert any(path.is_file() for path in spec_paths), "Missing active or synchronized business foundation specification"
print('OK: 9 migration SHA256, typed foundation contract with 5 REST ops, pilot profiles, RLS source, catalog FK source, 12 IDE XML files; static only.')
