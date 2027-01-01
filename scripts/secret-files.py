#!/usr/bin/env python3
"""Export local generated lab URLs to private files for RustRover. Never prints values."""
import os,re
from pathlib import Path
root=Path(__file__).resolve().parents[1];source=root/".env";dest=root/".secrets"
if source.is_symlink() or source.stat().st_mode & 0o077:raise SystemExit("Unsafe lab .env")
if dest.exists():raise SystemExit(".secrets exists; no overwrite. Review rotation procedure.")
names=["ARUM_APP_URL","ARUM_META_URL","ARUM_MIGRATOR_URL","ARUM_WORKER_URL","ARUM_AMQP_URL","ARUM_GOVERNOR_URL","ARUM_AUDITOR_URL"]
values={}
for line in source.read_text().splitlines():
 k,sep,v=line.partition("=")
 if sep and k in names:
  if k in values or not re.fullmatch(r"[a-zA-Z0-9_:/@.\-]+",v):raise SystemExit("Unexpected local secret format")
  values[k]=v
if set(values)!=set(names):raise SystemExit("Fresh Phase 1J .env required")
dest.mkdir(mode=0o700)
for k,v in values.items():
 p=dest/(k.lower())
 fd=os.open(p,os.O_CREAT|os.O_EXCL|os.O_WRONLY|os.O_NOFOLLOW,0o600)
 with os.fdopen(fd,"w") as f:f.write(v+"\n")
print("Private runtime files created. Configure only NAME_FILE in RustRover; do not load .env there.")
