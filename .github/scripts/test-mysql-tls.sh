#!/usr/bin/env bash
set -euo pipefail

# Run only against the disposable MySQL 5.6 service after the normal DB tests.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
openssl req -x509 -newkey rsa:2048 -nodes -subj /CN=localhost -days 1 \
  -keyout "$tmp/key.pem" -out "$tmp/server.pem"
tar -C "$tmp" -cf - key.pem server.pem | docker exec -i "$MYSQL_CONTAINER" \
  sh -c 'cd /etc/mysql && tar -xf - && chown mysql:mysql key.pem server.pem'
docker exec -i "$MYSQL_CONTAINER" sh -c 'cat > /etc/mysql/conf.d/test-tls.cnf' <<'EOF'
[mysqld]
ssl-ca=/etc/mysql/server.pem
ssl-cert=/etc/mysql/server.pem
ssl-key=/etc/mysql/key.pem
EOF
docker restart "$MYSQL_CONTAINER"
docker exec "$MYSQL_CONTAINER" mysqladmin --protocol=tcp --wait=30 ping

# The stock 5.6.51 image can also negotiate TLS 1.2. Restrict the test client
# to one protocol at a time and check the server's actual session status.
for version in TLSv1 TLSv1.1; do
  cp data/openssl-legacy.cnf "$tmp/test.cnf"
  echo "Protocol = -ALL,$version" >> "$tmp/test.cnf"
  OPENSSL_CONF="$tmp/test.cnf" HITOKOTO_TEST_TLS_VERSION="$version" \
    cargo test --locked -p hitokoto-sentence-generator --test mysql_tls -- --ignored --nocapture
done
