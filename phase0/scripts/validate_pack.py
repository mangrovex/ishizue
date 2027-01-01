#!/usr/bin/env python3
"""Structural document checks only; no Rust, Mermaid or OpenSpec compiler."""
from pathlib import Path
import csv, re, json, tomllib
r=Path(__file__).resolve().parents[1]
rows=list(csv.DictReader((r/'governance/requisitos.csv').open(encoding='utf-8')))
ids={x['id']:x for x in rows}
assert len(ids)==len(rows) and len(rows)==18
seen=set()
def walk(k,stack):
    assert k not in stack, ('cycle',k)
    for d in filter(None,ids[k]['dependencies'].split(';')):
        assert d in ids
        if ids[k]['priority']=='M': assert ids[d]['priority']=='M'
        walk(d,stack|{k})
    seen.add(k)
for k in ids:walk(k,set())
spec='\n'.join(x.read_text() for x in (r/'openspec/changes/foundation-vertical-slice/specs').rglob('spec.md'))
for k,x in ids.items():
    assert x['approval']=='draft'
    if x['priority']=='M':
        assert k in spec and 'SPEC-'+k.split('-')[1] in spec
        for t in re.findall(r'T-\d+',x['rationale']):assert t in spec,t
assert sum(float(x['effort_hours']) for x in rows if x['priority']=='M')==580
for p in r.rglob('*.json'):json.loads(p.read_text())
for p in r.rglob('*.toml'):tomllib.loads(p.read_text())
for p in r.rglob('*.mmd'):assert p.read_text().startswith(('flowchart','classDiagram','erDiagram','stateDiagram','sequenceDiagram'))
for p in r.rglob('*.md'):
    for target in re.findall(r'\]\(([^)]+)\)',p.read_text()):
        if target.startswith(('https://','http://','#')):continue
        assert (p.parent/target.split('#')[0]).exists(),(p,target)
print(f'OK: {len(rows)} requirements; {len(seen)} dependency nodes; 14 Must; 580h; spec/test references; JSON/TOML parse; Mermaid headers; local links.')
print('NOT RUN: Rust compilation, database, React, Mermaid rendering, OpenSpec CLI, functional/security tests or approvals.')
