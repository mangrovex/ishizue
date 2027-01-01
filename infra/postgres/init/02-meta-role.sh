#!/usr/bin/env bash
set -euo pipefail
psql -X -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" -v meta_pass="$ARUM_META_PASSWORD" <<'SQL'
CREATE ROLE arum_meta LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'meta_pass';
GRANT CONNECT ON DATABASE arum TO arum_meta;
SQL
