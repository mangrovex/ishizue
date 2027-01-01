#!/usr/bin/env bash
set -euo pipefail
psql -X -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" -v worker_pass="$ARUM_WORKER_PASSWORD" <<'SQL'
CREATE ROLE arum_worker LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'worker_pass';
GRANT CONNECT ON DATABASE arum TO arum_worker;
SQL
