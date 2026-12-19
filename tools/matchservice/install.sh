#!/bin/sh
# Faultline 2030 match service, in one command, on any Linux server with a
# public address (a $5 VPS, or a free one such as Oracle Cloud's free tier):
#
#   curl -fsSL https://raw.githubusercontent.com/smcconoughey/faultline-2030/main/tools/matchservice/install.sh | sudo sh
#
# It downloads the latest match service, runs it as a service that starts
# with the machine and restarts if it stops, and opens its port. Players put
# the address it prints into Multiplayer > Internet play > Match service
# (only the host needs to: the invite carries it).
#
# The service lists games, introduces players so they can connect straight to
# each other, and relays the game when their networks are too strict for
# that. PORT=443 runs the relay on 443 too, which gets through strict office
# and school firewalls (UDP stays on 20302).
set -eu
PORT=${PORT:-20302}
UDP_PORT=20302
[ "$(id -u)" = 0 ] || { echo "Run as root (sudo)."; exit 1; }
case "$(uname -m)" in
  x86_64|amd64) ARCH=x64 ;;
  aarch64|arm64) ARCH=arm64 ;;
  *) echo "Unsupported CPU: $(uname -m)"; exit 1 ;;
esac
URL="https://github.com/smcconoughey/faultline-2030/releases/download/desktop-latest/faultline-matchmaker-linux-$ARCH"
echo "Downloading the match service ($ARCH)..."
curl -fsSL "$URL" -o /usr/local/bin/faultline-matchmaker.new
chmod 755 /usr/local/bin/faultline-matchmaker.new
mv /usr/local/bin/faultline-matchmaker.new /usr/local/bin/faultline-matchmaker

if command -v systemctl >/dev/null 2>&1 && [ -d /run/systemd/system ]; then
  cat > /etc/systemd/system/faultline-matchmaker.service <<UNIT
[Unit]
Description=Faultline 2030 match service
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/faultline-matchmaker $UDP_PORT $PORT
Restart=always
RestartSec=2
DynamicUser=yes
AmbientCapabilities=CAP_NET_BIND_SERVICE
NoNewPrivileges=yes

[Install]
WantedBy=multi-user.target
UNIT
  systemctl daemon-reload
  systemctl enable --now faultline-matchmaker
  systemctl restart faultline-matchmaker
else
  echo "No systemd: starting it in the background (it won't come back after a reboot)."
  nohup /usr/local/bin/faultline-matchmaker "$UDP_PORT" "$PORT" >/var/log/faultline-matchmaker.log 2>&1 &
fi

# Open the ports on whatever firewall the machine uses.
if command -v ufw >/dev/null 2>&1 && ufw status | grep -q active; then
  ufw allow "$UDP_PORT/udp" >/dev/null; ufw allow "$PORT/tcp" >/dev/null
elif command -v firewall-cmd >/dev/null 2>&1 && firewall-cmd --state >/dev/null 2>&1; then
  firewall-cmd -q --permanent --add-port="$UDP_PORT/udp" --add-port="$PORT/tcp"; firewall-cmd -q --reload
elif command -v iptables >/dev/null 2>&1; then
  iptables -C INPUT -p udp --dport "$UDP_PORT" -j ACCEPT 2>/dev/null || iptables -I INPUT -p udp --dport "$UDP_PORT" -j ACCEPT
  iptables -C INPUT -p tcp --dport "$PORT" -j ACCEPT 2>/dev/null || iptables -I INPUT -p tcp --dport "$PORT" -j ACCEPT
  command -v netfilter-persistent >/dev/null 2>&1 && netfilter-persistent save >/dev/null 2>&1 || true
fi

IP=$(curl -fsS -4 https://api.ipify.org 2>/dev/null || hostname -I | awk '{print $1}')
echo
echo "Faultline match service is running."
if [ "$PORT" = 20302 ]; then
  echo "In the game: Multiplayer > Internet play > Match service:  $IP"
else
  echo "In the game: Multiplayer > Internet play > Match service:  $IP:$UDP_PORT  (relay on TCP $PORT)"
fi
echo "Cloud providers often have their own firewall too: allow UDP $UDP_PORT and TCP $PORT there."
