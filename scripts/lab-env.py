#!/usr/bin/env python3
"""Create local lab secrets once, with restrictive permissions. Never print secrets."""
import os, secrets, sys
from pathlib import Path
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root))
from ops.release_images import OTEL_REFERENCE

p = root / ".env"
a, b, c, d, e, f, g, h, i = (secrets.token_hex(24) for _ in range(9))
release = os.environ.get("ISHIZUE_RELEASE_LAB") == "1"
project = "ishizue-release-lab" if release else "arumbral-phase2a-lab"
db_port, amqp_port = (55445, 5685) if release else (55442, 5682)
data = f"""COMPOSE_PROJECT_NAME={project}
ARUM_GRAFANA_PASSWORD={g}
ARUM_GOVERNOR_PASSWORD={h}
ARUM_AUDITOR_PASSWORD={i}
ARUM_GOVERNOR_URL=postgres://arum_governor:{h}@127.0.0.1:{db_port}/arum
ARUM_AUDITOR_URL=postgres://arum_auditor:{i}@127.0.0.1:{db_port}/arum
POSTGRES_PASSWORD={a}
ARUM_MIGRATOR_PASSWORD={b}
ARUM_APP_PASSWORD={c}
ARUM_META_PASSWORD={d}
ARUM_WORKER_PASSWORD={e}
ARUM_RABBIT_PASSWORD={f}
ARUM_AMQP_PORT={amqp_port}
ARUM_WORKER_URL=postgres://arum_worker:{e}@127.0.0.1:{db_port}/arum
ARUM_AMQP_URL=amqp://arum_worker:{f}@127.0.0.1:{amqp_port}/arum-lab
ARUM_DB_PORT={db_port}
ARUM_MIGRATOR_URL=postgres://arum_migrator:{b}@127.0.0.1:{db_port}/arum
ARUM_APP_URL=postgres://arum_app:{c}@127.0.0.1:{db_port}/arum
ARUM_META_URL=postgres://arum_meta:{d}@127.0.0.1:{db_port}/arum
"""
if not release:
    data += f"ARUM_IMAGE_OTEL={OTEL_REFERENCE}\n"
try:
    fd = os.open(p, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
except FileExistsError:
    raise SystemExit(".env already exists; preserved")
with os.fdopen(fd, "w") as f:
    f.write(data)
print("Local .env created (0600). Do not commit.")
