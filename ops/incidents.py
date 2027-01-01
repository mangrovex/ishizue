#!/usr/bin/env python3
"""Local operator incident ledger; no remote API, no ERP data, no automatic remediation."""
import argparse, datetime, getpass, json, os, re, sqlite3, sys
from pathlib import Path
RULES={"CollectorUnavailable":"critical","ApiHeartbeatMissing":"critical","WorkerHeartbeatMissing":"critical","ApiNotReady":"critical","OutboxDead":"warning","OutboxBacklog":"warning","ApiHighErrorRate":"warning"}
def now(): return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
def open_db(path):
    p=Path(path); p.parent.mkdir(mode=0o700,parents=True,exist_ok=True)
    if p.parent.is_symlink() or p.parent.stat().st_mode & 0o077: raise ValueError("incident directory must be private (0700)")
    if p.is_symlink(): raise ValueError("symlink refused")
    if not p.exists():
        fd=os.open(p,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
    if p.stat().st_mode & 0o077: raise ValueError("incident database must be private (0600)")
    db=sqlite3.connect(p,timeout=5,isolation_level=None)
    db.execute("PRAGMA foreign_keys=ON")
    db.executescript("""
    CREATE TABLE IF NOT EXISTS incident(id INTEGER PRIMARY KEY, rule TEXT NOT NULL, severity TEXT NOT NULL, state TEXT NOT NULL CHECK(state IN ('open','acknowledged','resolved')), opened_at TEXT NOT NULL, updated_at TEXT NOT NULL);
    CREATE UNIQUE INDEX IF NOT EXISTS one_active ON incident(rule) WHERE state!='resolved';
    CREATE TABLE IF NOT EXISTS history(id INTEGER PRIMARY KEY, incident_id INTEGER NOT NULL REFERENCES incident(id), action TEXT NOT NULL, actor TEXT NOT NULL, at TEXT NOT NULL, reason TEXT NOT NULL);
    CREATE TRIGGER IF NOT EXISTS history_no_update BEFORE UPDATE ON history BEGIN SELECT RAISE(ABORT,'history append-only'); END;
    CREATE TRIGGER IF NOT EXISTS history_no_delete BEFORE DELETE ON history BEGIN SELECT RAISE(ABORT,'history append-only'); END;
    """)
    return db
def event(db,i,action,actor,reason):
    db.execute("INSERT INTO history(incident_id,action,actor,at,reason) VALUES(?,?,?,?,?)",(i,action,actor,now(),reason))
def report(db,rule,actor):
    if rule not in RULES: raise ValueError("unknown alert")
    db.execute("BEGIN IMMEDIATE")
    try:
        row=db.execute("SELECT id FROM incident WHERE rule=? AND state!='resolved'",(rule,)).fetchone()
        if row: i=row[0]
        else:
            t=now();i=db.execute("INSERT INTO incident(rule,severity,state,opened_at,updated_at) VALUES(?,?,'open',?,?)",(rule,RULES[rule],t,t)).lastrowid
            event(db,i,"open",actor,"recognized_alert")
        db.commit();return i
    except Exception: db.rollback();raise
REASONS={"acknowledge":{"investigating"},"resolve":{"service_restored","false_positive","accepted_risk"}}
def transition(db,i,action,actor,reason):
    if reason not in REASONS[action]:raise ValueError("invalid reason")
    source,target={"acknowledge":("open","acknowledged"),"resolve":("acknowledged","resolved")}[action]
    db.execute("BEGIN IMMEDIATE")
    try:
        n=db.execute("UPDATE incident SET state=?,updated_at=? WHERE id=? AND state=?",(target,now(),i,source)).rowcount
        if n!=1:raise ValueError("invalid transition or unknown incident")
        event(db,i,action,actor,reason);db.commit()
    except Exception:db.rollback();raise
def import_alerts(db,alerts,actor):
    if not isinstance(alerts,list) or len(alerts)>1000:raise ValueError("expected bounded Alertmanager alert array")
    names=set()
    for a in alerts:
        if not isinstance(a,dict):raise ValueError("invalid alert")
        labels=a.get("labels");status=a.get("status")
        if not isinstance(labels,dict) or not isinstance(status,dict):raise ValueError("invalid alert shape")
        name=labels.get("alertname")
        if isinstance(name,str) and name in RULES and status.get("state")=="active":names.add(name)
    return [report(db,name,actor) for name in sorted(names)]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--db",default=".ops/incidents.sqlite")
    cmd=p.add_subparsers(dest="cmd",required=True)
    c=cmd.add_parser("report");c.add_argument("rule",choices=RULES)
    c=cmd.add_parser("import");c.add_argument("file")
    for action in REASONS:
        c=cmd.add_parser(action);c.add_argument("id",type=int);c.add_argument("--reason",required=True,choices=REASONS[action])
    cmd.add_parser("list");c=cmd.add_parser("history");c.add_argument("id",type=int)
    a=p.parse_args();actor=getpass.getuser()
    if not re.fullmatch(r"[A-Za-z0-9_.-]{1,64}",actor):raise ValueError("unsupported local actor")
    with open_db(a.db) as db:
        if a.cmd=="report": print(report(db,a.rule,actor))
        elif a.cmd=="import":
            f=Path(a.file)
            if f.stat().st_size>1024*1024:raise ValueError("alert file too large")
            print(json.dumps(import_alerts(db,json.loads(f.read_text()),actor)))
        elif a.cmd in REASONS:transition(db,a.id,a.cmd,actor,a.reason);print("transition recorded")
        else:
            db.row_factory=sqlite3.Row
            rows=db.execute("SELECT * FROM incident ORDER BY id DESC" if a.cmd=="list" else "SELECT * FROM history WHERE incident_id=? ORDER BY id",() if a.cmd=="list" else (a.id,)).fetchall()
            print(json.dumps([dict(r) for r in rows],indent=2))
if __name__=="__main__":
    try:main()
    except (ValueError,OSError,sqlite3.Error,json.JSONDecodeError):sys.exit("Incident operation failed: invalid input, state or local storage")
