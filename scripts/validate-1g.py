from pathlib import Path
import hashlib,json,yaml,tomllib,subprocess
r=Path(__file__).resolve().parents[1]
for line in (r/'docs/migrations-1f.sha256').read_text().splitlines():
 h,p=line.split(maxsplit=1);assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h
d=yaml.safe_load((r/'contracts/api/openapi.yaml').read_text())
ops=[(p,m,o) for p,x in d['paths'].items() for m,o in x.items() if m in {'get','post','patch'}]
assert len([p for p,m,o in ops if p!="/health/ready" and "/foundation/" not in p and "/crm/" not in p])==20 and len([p for p,m,o in ops if '/workflows' in p])==5
assert all(o['security']==[{'oidc':[]}] for p,m,o in ops if '/workflows' in p)
sql=(r/'crates/arum-persistence/migrations/0006_workflow.sql').read_text()
for t in ['workflow_definition','workflow_instance','workflow_event']:assert f'ALTER TABLE arum.{t} FORCE ROW LEVEL SECURITY' in sql
f=json.loads((r/'workflows/operations-approval.json').read_text());c=json.loads((r/'applications/operations.json').read_text())
from jsonschema import Draft202012Validator
schema=json.loads((r/'contracts/schemas/workflow-v1.schema.json').read_text());Draft202012Validator.check_schema(schema);Draft202012Validator(schema).validate(f)
assert f['model'] in c['models'];assert f['initial'] in f['states']
for t in f['transitions'].values():
 assert t['from'] in f['states'] and t['to'] in f['states']
 assert t['role']==f['states'][t['from']]['task_role']
 if 'application_action' in t:assert t['application_action'] in c['models'][f['model']]['actions']
assert 'review_ok' in f['transitions']['approve']['different_from']
assert 'review_ok' in f['transitions']['approve_escalated']['different_from']
assert 'crates/arum-workflow' in tomllib.loads((r/'Cargo.toml').read_text())['workspace']['members']
for script in r.glob('scripts/*.sh'):subprocess.run(['bash','-n',str(script)],check=True)
print('OK: 5 unchanged migrations, 3 new RLS tables, 20 REST operations, workflow references and separation fixture, shell syntax.')
