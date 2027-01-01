#!/usr/bin/env python3
"""Static checks only; does not compile Rust or run SQL."""
from pathlib import Path
import re, subprocess, tomllib, json, yaml, hashlib, base64
root=Path(__file__).resolve().parents[1]
contract=yaml.safe_load((root/'contracts/api/openapi.yaml').read_text())
assert contract['openapi']=='3.1.0'
source=(root/'apps/arum-api/src/main.rs').read_text()
prefix=re.search(r'let prefix="([^"]+)";',source).group(1)
routes={}
for suffix,method in re.findall(r'\.route\(&format!\("\{prefix\}([^"]+)"\),(get|post)\(',source):
 routes[prefix+suffix.replace('{{','{').replace('}}','}')]=method
for path,verb in re.findall(r'\.route\("([^"]+)",(get|post)\(',source):
 routes[path]=verb
assert set(routes)==set(contract['paths']), (routes,contract['paths'].keys())
for path,method in routes.items():
 op=contract['paths'][path][method]
 assert 'operationId' in op
 assert op['security']==([{'oidc':[]}] if path.startswith('/api/') else [])
 variables=set(re.findall(r'\{([^}]+)\}',path))
 assert variables=={p['name'] for p in contract['paths'][path].get('parameters',[]) if p['in']=='path'}
def walk(x):
 if isinstance(x,dict):
  if '$ref' in x:
   assert x['$ref'].split('/')[-1] in contract['components']['schemas']
  for v in x.values():walk(v)
 if isinstance(x,list):
  for v in x:walk(v)
walk(contract)
sql=(root/'crates/arum-persistence/migrations/0004_oidc_gateway.sql').read_text()
for s in ['CREATE TABLE arum.oidc_identity','ENABLE ROW LEVEL SECURITY','FORCE ROW LEVEL SECURITY','active_member_read','generation_member_read']:
 assert s in sql
# Confirm prior migration hashes from known ancestor.
for line in (root/'docs/migrations-1c.sha256').read_text().splitlines():
 digest,path=line.split(maxsplit=1)
 assert hashlib.sha256((root/path).read_bytes()).hexdigest()==digest
assert not (root/'.env').exists()
assert len(routes)>=8
p=root/'apps/arum-api/tests/fixtures'
j=json.loads((p/'jwks.json').read_text())['keys'][0]
m=subprocess.check_output(['openssl','rsa','-in',str(p/'TEST_ONLY_private.pem'),'-noout','-modulus'],text=True).strip().split('=')[1]
assert base64.urlsafe_b64encode(bytes.fromhex(m)).decode().rstrip('=')==j['n']
assert 'cfg(test)' in (root/'apps/arum-api/src/oidc.rs').read_text()
for f in root.rglob('*.rs'):assert b'\x00' not in f.read_bytes(),f
print('OK: OpenAPI/YAML, route paths, path params, auth markers, refs, migration invariants, ancestor hashes, test key match, no .env.')
print('NOT RUN: compilation, Rust tests, PostgreSQL, real IdP, OpenSpec CLI.')
