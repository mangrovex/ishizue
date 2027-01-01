#!/usr/bin/env python3
"""Structural validation, not Rust compiler or database execution."""
from pathlib import Path
import json,tomllib,subprocess,re
root=Path(__file__).resolve().parents[1]
ws=tomllib.loads((root/'Cargo.toml').read_text())
for m in ws['workspace']['members']:
 f=root/m/'Cargo.toml'; d=tomllib.loads(f.read_text())
 for dep in d.get('dependencies',{}).values():
  if isinstance(dep,dict) and 'path' in dep: assert (f.parent/dep['path']/'Cargo.toml').exists()
schema=json.loads((root/'contracts/schemas/models-v1.schema.json').read_text())
try:
 from jsonschema import Draft202012Validator
except ImportError:
 print('jsonschema unavailable; skip JSON Schema validation, parse only')
 validator=None
else:
 Draft202012Validator.check_schema(schema);validator=Draft202012Validator(schema)
for m in sorted((root/'modules').iterdir()):
 d=tomllib.loads((m/'module.toml').read_text());assert d['id']==m.name and d['schema_version']==1
 j=json.loads((m/'models.json').read_text());assert j['schema_version']==1
 if validator:validator.validate(j)
sql=(root/'crates/arum-persistence/migrations/0003_metadata.sql').read_text()
for t in ['metadata_admin','module_artifact','registry_generation','registry_active','registry_audit']:
 assert f'CREATE TABLE arum.{t}' in sql
 for verb in ['ENABLE','FORCE']:assert f'ALTER TABLE arum.{t} {verb} ROW LEVEL SECURITY;' in sql
 assert re.search(r'CREATE POLICY \w+ ON arum\.'+t+r'\b',sql)
for f in [*root.glob('scripts/*.sh'),*root.glob('infra/postgres/init/*.sh')]:subprocess.run(['bash','-n',str(f)],check=True)
assert not (root/'.env').exists()
print('OK: manifests, JSON'+(' Schema' if validator else '')+', TOML workspace, 5 RLS declarations, shell syntax, no .env.')
print('NOT RUN: Cargo, PostgreSQL/SQLx, OpenSpec CLI.')
