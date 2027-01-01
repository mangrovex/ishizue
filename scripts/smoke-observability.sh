#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# With no API process running, exports synthetic metrics under API service.
ARUM_TELEMETRY=1 cargo run --locked -p arum-ops --example probe
python3 - <<'PY'
import urllib.request,urllib.parse,json,time,os
release = os.environ.get("ISHIZUE_RELEASE_LAB") == "1"
prometheus, jaeger = (29090, 36686) if release else (9090, 16686)
opener=urllib.request.build_opener(urllib.request.ProxyHandler({}))
for _ in range(12):
    try:
        q=urllib.parse.urlencode({'query':'arum_operations_total{service_name="arum-api",operation="http",outcome="ok"}'})
        with opener.open(f'http://127.0.0.1:{prometheus}/api/v1/query?'+q,timeout=3) as f: r=json.load(f)
        if r['status']=='success' and any(float(x['value'][1])>=3 for x in r['data']['result']):
            print('Prometheus OTLP smoke passed');break
    except (OSError,ValueError,KeyError): pass
    time.sleep(5)
else: raise SystemExit('Missing metrics; inspect collector and Prometheus')
for _ in range(12):
    try:
        with opener.open(f'http://127.0.0.1:{jaeger}/api/traces?service=arum-api&limit=10',timeout=3) as f: r=json.load(f)
        if r.get('data'):
            print('Jaeger trace smoke passed');break
    except (OSError,ValueError): pass
    time.sleep(5)
else: raise SystemExit('Missing traces; inspect collector and Jaeger')
PY
