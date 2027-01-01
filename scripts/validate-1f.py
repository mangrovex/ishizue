from pathlib import Path
import hashlib,json,yaml,tomllib,re,subprocess
r=Path(__file__).resolve().parents[1]
for line in (r/'docs/migrations-1e.sha256').read_text().splitlines():
 h,p=line.split(maxsplit=1);assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h
d=yaml.safe_load((r/'contracts/api/openapi.yaml').read_text())
ops=[(p,m,o) for p,x in d['paths'].items() for m,o in x.items() if m in {'get','post','patch'}]
assert len([x for x in ops if "/workflows" not in x[0] and "/foundation/" not in x[0] and "/crm/" not in x[0] and x[0]!="/health/ready"])==15
assert all(o['security']==[{'oidc':[]}] for p,m,o in ops if '/applications' in p)
assert len([1 for p,m,o in ops if '/applications' in p])==6
sql=(r/'crates/arum-persistence/migrations/0005_declarative.sql').read_text()
for t in ['application_catalog','dynamic_record','dynamic_audit']:
 assert f'ALTER TABLE arum.{t} FORCE ROW LEVEL SECURITY' in sql
c=json.loads((r/'applications/operations.json').read_text());m=c['models']['operations.request']
from jsonschema import Draft202012Validator
schema=json.loads((r/'contracts/schemas/application-v1.schema.json').read_text())
Draft202012Validator.check_schema(schema);Draft202012Validator(schema).validate(c)
assert 'viewer' not in m['fields']['cost_minor']['read']
assert m['fields']['confirmed']['write']==[]
assert set(m['view']['form'])<=m['fields'].keys()
assert set(m['actions']['confirm']['set'])<=m['fields'].keys()
ws=tomllib.loads((r/'Cargo.toml').read_text()); assert 'crates/arum-declarative' in ws['workspace']['members']
for script in r.glob('scripts/*.sh'):subprocess.run(['bash','-n',str(script)],check=True)
print('OK: 4 immutable migrations, 3 RLS tables, 15 API operations, fixture ACL references, workspace and scripts.')
