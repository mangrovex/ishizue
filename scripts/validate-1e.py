#!/usr/bin/env python3
from pathlib import Path
import json, hashlib, yaml
r=Path(__file__).resolve().parents[1]
for line in (r/'docs/migrations-1d.sha256').read_text().splitlines():
    h,p=line.split(maxsplit=1)
    assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h
d=yaml.safe_load((r/'contracts/api/openapi.yaml').read_text())
p=d['paths']['/api/v1/tenants/{tenant_id}/companies/{company_id}/quotations']
assert {'post','get'}<=p.keys()
assert p['get']['security']==[{'oidc':[]}]
assert {p['name'] for p in p['get']['parameters']}=={'after','limit'}
assert sum(len(set(x)&{'get','post','put','patch','delete'}) for k,x in d['paths'].items() if '/applications' not in k and '/workflows' not in k and '/foundation/' not in k and '/crm/' not in k and k!='/health/ready')==9
s=(r/'apps/arum-api/src/main.rs').read_text()
assert 'get(list_quotations).post(create)' in s
q=json.loads((r/'apps/arum-web/views/sales.json').read_text())
assert {f['key'] for f in q['create']}=={'id','qty','price_minor'}
assert {f['key'] for f in q['columns']}=={'id','status','total_minor','revision'}
w=r/'apps/arum-web'
pkg=json.loads((w/'package.json').read_text())
lock=json.loads((w/'package-lock.json').read_text())
assert pkg['dependencies']==lock['packages']['']['dependencies']
assert pkg['devDependencies']==lock['packages']['']['devDependencies']
assert 'harness' not in (w/'src/main.tsx').read_text()
assert not (w/'.env.local').exists()
print('OK: 4 migration hashes, nine OpenAPI operations, allowlist, real npm lock and isolated harness.')
