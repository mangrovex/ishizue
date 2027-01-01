from pathlib import Path
import sys, subprocess, hashlib, json, re, yaml, tomllib
r=Path(__file__).resolve().parents[1]
subprocess.run([sys.executable,str(r/"scripts/validate-1h.py")],check=True)
lines=(r/"docs/migrations-1h.sha256").read_text().splitlines();assert len(lines)==7
for line in lines:
 h,p=line.split(maxsplit=1);assert hashlib.sha256((r/p).read_bytes()).hexdigest()==h
for p in (r/"infra/observability").rglob("*.yaml"):yaml.safe_load(p.read_text())
compose=yaml.safe_load((r/"compose.observability.yaml").read_text())
assert set(compose["services"])=={"otel","jaeger","prometheus","alertmanager","grafana"}
assert all(p.startswith("127.0.0.1:") for s in compose["services"].values() for p in s.get("ports",[]))
rules=yaml.safe_load((r/"infra/observability/alerts.yaml").read_text())["groups"][0]["rules"]
from importlib.util import spec_from_file_location,module_from_spec
spec=spec_from_file_location("incidents",r/"ops/incidents.py");module=module_from_spec(spec);spec.loader.exec_module(module)
assert set(module.RULES)=={x["alert"] for x in rules}
d=json.loads((r/"infra/observability/grafana/dashboards/operations.json").read_text());assert len(d["panels"])==8
ci=(r/".github/workflows/ci.yml").read_text();yaml.safe_load(ci)
assert all(re.fullmatch("[a-f0-9]{40}",x) for x in re.findall(r"uses: [^@\n]+@([^\n ]+)",ci))
assert "contents: read" in ci and "pull_request_target" not in ci
assert "crates/arum-ops" in tomllib.loads((r/"Cargo.toml").read_text())["workspace"]["members"]
spec_paths = (
    r/"openspec/changes/platform-operations-reliability/specs/platform-operations/spec.md",
    r/"openspec/specs/platform-operations/spec.md",
)
assert any(path.is_file() for path in spec_paths), "Missing active or synchronized platform operations specification"
contract=yaml.safe_load((r/"contracts/api/openapi.yaml").read_text())
assert set(contract["paths"]["/health/ready"]["get"]["responses"])=={"200","503"}
assert contract["paths"]["/health/ready"]["get"]["security"]==[]
print("OK: seven migration checksums, observability YAML, local ports, alert ledger parity, 8 dashboard panels, CI SHA syntax, OpenSpec. Static only.")
