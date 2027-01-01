#!/usr/bin/env python3
"""Structural checks; deliberately no claim of SQL syntax/compilation tests."""
from pathlib import Path
import tomllib, re, subprocess
root=Path(__file__).resolve().parents[1]
ws=tomllib.loads((root/'Cargo.toml').read_text())
for m in ws['workspace']['members']:
    f=root/m/'Cargo.toml'
    assert f.exists()
    for spec in tomllib.loads(f.read_text()).get('dependencies',{}).values():
        if isinstance(spec,dict) and 'path' in spec:
            assert (f.parent/spec['path']/'Cargo.toml').exists()
base=root/'crates/arum-persistence'
schema=(base/'migrations/0001_schema.sql').read_text()
rls=(base/'migrations/0002_rls.sql').read_text()
for table in ['membership','quotation','sales_order','audit_event','outbox_event','idempotency']:
    assert f'CREATE TABLE arum.{table}' in schema
    for verb in ['ENABLE','FORCE']:
        assert f'ALTER TABLE arum.{table} {verb} ROW LEVEL SECURITY;' in rls
    assert re.search(r'CREATE POLICY \w+ ON arum\.'+table+r'\b',rls)
assert 'SECURITY DEFINER' not in re.sub(r'--[^\n]*','',rls)
assert 'BYPASSRLS PASSWORD' in (root/'infra/postgres/init/01-roles.sh').read_text()
for path in [*root.glob('scripts/*.sh'), *root.glob('infra/postgres/init/*.sh')]:
    subprocess.run(['bash','-n',str(path)],check=True)
assert not (root/'.env').exists()
assert (base/'src/lib.rs').read_text().count('#[tokio::test]')+(base/'tests/postgres_lab.rs').read_text().count('#[tokio::test]')==5
print('OK: workspace, TOML path deps, six RLS table declarations, shell syntax, five integration declarations, no .env.')
print('Not executed: Rust/Cargo, PostgreSQL/SQLx migrations or RLS, Docker, OpenSpec CLI.')
