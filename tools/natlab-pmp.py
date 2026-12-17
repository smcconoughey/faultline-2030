#!/usr/bin/env python3
"""Minimal NAT-PMP server for tools/natlab.sh: answers TCP map requests on
the router's LAN address and forwards the port with iptables DNAT."""
import socket, struct, subprocess, sys, time
lan_ip, wan_dev, wan_ip = sys.argv[1], sys.argv[2], sys.argv[3]
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
s.bind((lan_ip, 5351))
epoch = time.time()
while True:
    data, (client, port) = s.recvfrom(64)
    secs = int(time.time() - epoch)
    if len(data) == 2 and data[1] == 0:
        s.sendto(struct.pack(">BBHI4s", 0, 128, 0, secs, socket.inet_aton(wan_ip)), (client, port))
    elif len(data) == 12 and data[1] == 2:
        _, _, _, internal, external, life = struct.unpack(">BBHHHI", data)
        if life:
            for rule in (["-t", "nat", "-A", "PREROUTING", "-i", wan_dev, "-p", "tcp", "--dport", str(internal), "-j", "DNAT", "--to", f"{client}:{internal}"],
                         ["-I", "FORWARD", "-p", "tcp", "-d", client, "--dport", str(internal), "-j", "ACCEPT"]):
                subprocess.run(["iptables"] + rule, check=False)
        s.sendto(struct.pack(">BBHIHHI", 0, 130, 0, secs, internal, internal, life), (client, port))
