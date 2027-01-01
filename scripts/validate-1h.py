from pathlib import Path
import sys
import hashlib, json, tomllib, subprocess
import yaml
from jsonschema import Draft202012Validator
r=Path(__file__).resolve().parents[1]
for line in (r/'docs/migrations-1g.sha256').read_text().splitlines():
 h,p=line.split(maxsplit=1);assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h,p
for f in r.glob('scripts/validate-1[g].py'):subprocess.run([sys.executable,str(f)],check=True)
for p in list(r.glob('**/Cargo.toml')):tomllib.loads(p.read_text())
compose=yaml.safe_load((r/'compose.yaml').read_text())
assert compose['name']=='arumbral-phase1h-lab'
assert all(x.startswith('127.0.0.1:') for s in compose['services'].values() for x in s['ports'])
sql=(r/'crates/arum-persistence/migrations/0007_integration.sql').read_text()
assert 'FORCE ROW LEVEL SECURITY' in sql and 'SECURITY DEFINER' not in sql
assert 'AFTER INSERT ON arum.outbox_event' in sql and 'AFTER INSERT ON arum.workflow_event' in sql
assert 'login_role=current_user' in sql and 'actor_kind' in sql
d=json.loads((r/'workflows/operations-approval.json').read_text())
auto=[v for v in d['transitions'].values() if v.get('automatic')]
assert len(auto)==1 and auto[0]['overdue_only'] and not auto[0].get('application_action') and not auto[0].get('different_from')
s=json.loads((r/'contracts/schemas/integration-event-v1.schema.json').read_text())
Draft202012Validator.check_schema(s)
v=Draft202012Validator(s)
v.validate({"version":1,"id":"sales:1:1:42","tenant_id":1,"company_id":1,"kind":"sales.order.created.v1","data":{"order_id":42}})
v.validate({"version":1,"id":"workflow:1:1:operations.request:42:2","tenant_id":1,"company_id":1,"kind":"workflow.escalated.v1","data":{"model":"operations.request","record_id":42,"revision":2,"transition":"escalate","state":"escalated"}})
assert not v.is_valid({"version":1,"id":"invalid","tenant_id":1,"company_id":1,"kind":"sales.order.created.v1","data":{"order_id":42,"secret":"x"}})
for p in r.glob('infra/postgres/init/*.sh'):subprocess.run(['bash','-n',str(p)],check=True)
spec_paths = (
    r/'openspec/changes/event-integration-engine/specs/event-integration/spec.md',
    r/'openspec/specs/event-integration/spec.md',
)
assert any(path.is_file() for path in spec_paths), "Missing active or synchronized event integration specification"
print("OK: six migration checksums, prior 1G checks, manifest/Compose, event schema positive/negative, declared automatic transition and scope policy source checks. Static only.")
