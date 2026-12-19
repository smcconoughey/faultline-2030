#!/usr/bin/env bash
# NAT traversal lab (Linux, root): two homes behind NAT routers with
# stateful host firewalls that drop all unsolicited inbound traffic, plus a
# match service on the "internet". Usage:
#   tools/natlab.sh <cone|symmetric|cgnat|pmp> [rust target dir]
#   P2P=1 tools/natlab.sh <mode>   no match service: the guest joins from an
#            invite through stand-in public boards and STUN on the internet
# cone:      both routers are Linux MASQUERADE (port-restricted cone)
# symmetric: both routers randomize ports per destination (punching fails,
#            the relay must carry the game)
# cgnat:     the host sits behind two NATs (home router + carrier NAT)
# pmp:       symmetric NATs, but the host's router speaks NAT-PMP and the
#            host's firewall allows the game (the guest should go direct)
set -euo pipefail
MODE=${1:-cone}
BIN=$(readlink -f "${2:-rust/target/release}")
NS="inet rtrA homeA rtrB homeB cgn"
cleanup() { for n in $NS; do ip netns del $n 2>/dev/null || true; done; }
cleanup; trap cleanup EXIT
for n in $NS; do ip netns add $n; ip -n $n link set lo up; done
x() { ip netns exec "$@"; }
x inet ip link add br0 type bridge; x inet ip link set br0 up
x inet ip addr add 203.0.113.10/24 dev br0           # match service
wan() { # router ns, wan ip
  ip link add w-$1 type veth peer name wan0 netns $1
  ip link set w-$1 netns inet; x inet ip link set w-$1 master br0 up
  x $1 ip addr add $2/24 dev wan0; x $1 ip link set wan0 up
}
lan() { # router ns, home ns, subnet prefix (10.x.0)
  ip link add l-$2 netns $1 type veth peer name eth0 netns $2
  x $1 ip addr add $3.1/24 dev l-$2; x $1 ip link set l-$2 up
  x $2 ip addr add $3.2/24 dev eth0; x $2 ip link set eth0 up
  x $2 ip route add default via $3.1
}
nat() { # router ns, wan dev, extra MASQUERADE flags
  x $1 sysctl -qw net.ipv4.ip_forward=1
  x $1 iptables -t nat -A POSTROUTING -o $2 -j MASQUERADE $3
  x $1 iptables -A FORWARD -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
  x $1 iptables -A FORWARD -i $2 -j DROP
  # like any home router: nothing unsolicited reaches the router itself
  x $1 iptables -A INPUT -i $2 -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
  x $1 iptables -A INPUT -i $2 -j DROP
}
hostfw() { # the machine's own firewall: nothing unsolicited gets in
  x $1 iptables -A INPUT -i lo -j ACCEPT
  x $1 iptables -A INPUT -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
  x $1 iptables -A INPUT -j DROP
}
FLAGS=""; [ "$MODE" = symmetric ] || [ "$MODE" = pmp ] && FLAGS="--random-fully"
wan rtrB 203.0.113.3; lan rtrB homeB 10.2.0; nat rtrB wan0 "$FLAGS"
if [ "$MODE" = cgnat ]; then
  # carrier NAT between the home router and the internet
  wan cgn 203.0.113.2
  ip link add c-rtrA netns cgn type veth peer name wan0 netns rtrA
  x cgn ip addr add 100.64.0.1/24 dev c-rtrA; x cgn ip link set c-rtrA up
  x rtrA ip addr add 100.64.0.2/24 dev wan0; x rtrA ip link set wan0 up
  x rtrA ip route add default via 100.64.0.1
  x cgn ip route add 10.1.0.0/24 via 100.64.0.2
  nat cgn wan0 ""
else
  wan rtrA 203.0.113.2
fi
lan rtrA homeA 10.1.0; nat rtrA wan0 "$FLAGS"
if [ "$MODE" = pmp ]; then
  x homeA iptables -A INPUT -p tcp --dport 20300 -j ACCEPT   # the firewall rule
  x rtrA python3 "${HERE:-$(dirname "$(readlink -f "$0")")}/natlab-pmp.py" 10.1.0.1 wan0 203.0.113.2 & PMP=$!
fi
hostfw homeA; hostfw homeB
LOG=$(mktemp -d)
if [ -n "${P2P:-}" ]; then
  export FL_SIGNAL=ntfy:203.0.113.10:80 FL_STUN=203.0.113.10:3478
  x inet "$BIN/examples/natlab" boards 203.0.113.10 >"$LOG/boards.log" 2>&1 </dev/null & SVC=$!
  sleep 0.5
  x homeA "$BIN/examples/natlab" host-invite "$LOG/invite" >"$LOG/host.log" 2>&1 </dev/null & HOST=$!
  for _ in $(seq 100); do [ -s "$LOG/invite" ] && break; sleep 0.1; done
  RESULT=$(x homeB timeout 45 "$BIN/examples/natlab" guest-invite "$(cat "$LOG/invite")" </dev/null 2>"$LOG/guest.log" || true)
  MODE="$MODE p2p"
else
x inet "$BIN/matchmaker" 20302 20302 >"$LOG/service.log" 2>&1 </dev/null & SVC=$!
sleep 0.5
x homeA "$BIN/examples/natlab" host 203.0.113.10:20302 "$LOG/room" >"$LOG/host.log" 2>&1 </dev/null & HOST=$!
for _ in $(seq 100); do [ -s "$LOG/room" ] && break; sleep 0.1; done
read -r ROOM CODE < "$LOG/room" || true
RESULT=$(x homeB timeout 45 "$BIN/examples/natlab" guest 203.0.113.10:20302 "$ROOM" "$CODE" </dev/null 2>"$LOG/guest.log" || true)
fi
echo "[$MODE] $RESULT"
kill $HOST $SVC ${PMP:-} 2>/dev/null || true
wait 2>/dev/null || true
case "$RESULT" in OK*) exit 0;; *) cat "$LOG"/*.log; exit 1;; esac
