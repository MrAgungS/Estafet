#!/bin/sh
# Creates .env with random secrets. Will not overwrite an existing one.
set -eu
[ -e .env ] && { echo ".env already exists"; exit 1; }
cat > .env <<EOT
POSTGRES_PASSWORD=$(openssl rand -hex 16)
GARAGE_RPC_SECRET=$(openssl rand -hex 32)
GARAGE_ADMIN_TOKEN=$(openssl rand -hex 32)
S3_ACCESS_KEY=GK$(openssl rand -hex 16)
S3_SECRET_KEY=$(openssl rand -hex 32)
EOT
echo ".env created"
