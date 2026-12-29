#!/usr/bin/env bash
set -euo pipefail

if [[ $EUID -ne 0 || $# -ne 4 ]]; then
    echo "Usage: sudo bash install-aws.sh DOMAIN PUBLIC_IPV4 PRIVATE_IPV4 EMAIL" >&2
    exit 1
fi
domain=$1
public_ip=$2
private_ip=$3
email=$4
source_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
python_path=/opt/veil/signaling.py
if [[ ! $domain =~ ^[a-zA-Z0-9.-]+$ || ! $public_ip =~ ^[0-9.]+$ || ! $private_ip =~ ^[0-9.]+$ ]]; then
    echo "Enter a DNS name and IPv4 addresses." >&2
    exit 1
fi
if [[ -e /etc/veil/signaling.env ]]; then
    echo "Veil is already configured. Preserve existing credentials and update the service manually." >&2
    exit 1
fi

apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install -y coturn nginx certbot python3 openssl
systemctl stop nginx
certbot certonly --standalone --non-interactive --agree-tos --email "$email" -d "$domain"
install -d -m 0755 /opt/veil
install -d -m 0700 /etc/veil
install -m 0644 "$source_dir/signaling.py" "$python_path"
umask 077
access_token=$(openssl rand -hex 32)
turn_secret=$(openssl rand -hex 32)
cat >/etc/veil/signaling.env <<EOF
VEIL_ACCESS_TOKEN=$access_token
TURN_SHARED_SECRET=$turn_secret
TURN_HOST=$domain
EOF

install -d -o root -g turnserver -m 0750 /etc/veil-turn
install -o root -g turnserver -m 0640 "/etc/letsencrypt/live/$domain/fullchain.pem" /etc/veil-turn/cert.pem
install -o root -g turnserver -m 0640 "/etc/letsencrypt/live/$domain/privkey.pem" /etc/veil-turn/key.pem
cat >/etc/turnserver.conf <<EOF
listening-port=3478
tls-listening-port=5349
listening-ip=$private_ip
relay-ip=$private_ip
external-ip=$public_ip/$private_ip
min-port=49160
max-port=49259
realm=$domain
fingerprint
use-auth-secret
static-auth-secret=$turn_secret
cert=/etc/veil-turn/cert.pem
pkey=/etc/veil-turn/key.pem
no-tlsv1
no-tlsv1_1
no-cli
no-multicast-peers
no-tcp-relay
denied-peer-ip=0.0.0.0-0.255.255.255
denied-peer-ip=10.0.0.0-10.255.255.255
denied-peer-ip=127.0.0.0-127.255.255.255
denied-peer-ip=169.254.0.0-169.254.255.255
denied-peer-ip=172.16.0.0-172.31.255.255
denied-peer-ip=192.168.0.0-192.168.255.255
denied-peer-ip=100.64.0.0-100.127.255.255
user-quota=12
total-quota=64
max-bps=2097152
stale-nonce=600
EOF
chown root:turnserver /etc/turnserver.conf
chmod 0640 /etc/turnserver.conf

cat >/etc/systemd/system/veil-signaling.service <<'EOF'
[Unit]
Description=Veil authenticated WebRTC signaling
After=network-online.target
Wants=network-online.target
[Service]
Type=simple
DynamicUser=yes
EnvironmentFile=/etc/veil/signaling.env
ExecStart=/usr/bin/python3 -u /opt/veil/signaling.py
Restart=on-failure
NoNewPrivileges=yes
PrivateTmp=yes
ProtectSystem=strict
ProtectHome=yes
RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX
MemoryMax=192M
TasksMax=96
[Install]
WantedBy=multi-user.target
EOF

cat >/etc/nginx/sites-available/veil <<EOF
limit_conn_zone \$binary_remote_addr zone=veil_connections:10m;
limit_req_zone \$binary_remote_addr zone=veil_requests:10m rate=30r/s;
server {
    listen 80;
    server_name $domain;
    location / { return 301 https://\$host\$request_uri; }
}
server {
    listen 443 ssl;
    server_name $domain;
    ssl_certificate /etc/letsencrypt/live/$domain/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/$domain/privkey.pem;
    ssl_protocols TLSv1.2 TLSv1.3;
    client_max_body_size 128k;
    access_log off;
    location / {
        limit_conn veil_connections 20;
        limit_req zone=veil_requests burst=60 nodelay;
        proxy_pass http://127.0.0.1:8080;
        proxy_read_timeout 20s;
        proxy_set_header Host \$host;
    }
}
EOF
ln -s /etc/nginx/sites-available/veil /etc/nginx/sites-enabled/veil
nginx -t

# Use the webroot method for future renewals so nginx remains available.
install -d -m 0755 /var/www/veil-acme
sed -i 's|location / { return 301|location /.well-known/acme-challenge/ { root /var/www/veil-acme; }\n    location / { return 301|' /etc/nginx/sites-available/veil
cat >/etc/letsencrypt/renewal-hooks/deploy/veil-turn <<EOF
#!/bin/sh
set -eu
install -o root -g turnserver -m 0640 /etc/letsencrypt/live/$domain/fullchain.pem /etc/veil-turn/cert.pem
install -o root -g turnserver -m 0640 /etc/letsencrypt/live/$domain/privkey.pem /etc/veil-turn/key.pem
systemctl restart coturn
systemctl reload nginx
EOF
chmod 0755 /etc/letsencrypt/renewal-hooks/deploy/veil-turn
systemctl daemon-reload
systemctl enable --now veil-signaling coturn nginx
certbot reconfigure --cert-name "$domain" --webroot --webroot-path /var/www/veil-acme
systemctl enable --now certbot.timer
printf '\nVeil endpoint: https://%s\nAccess token: %s\n' "$domain" "$access_token"
echo 'Keep the access token private. Enter it on both Veil devices.'
