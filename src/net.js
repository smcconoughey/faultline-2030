// Peer-to-peer sessions over WebRTC data channels. No server: the host and each guest swap two text codes by hand.
// Topology is a star; the host relays guest input to the other guests.
const ICE = { iceServers: [{ urls: 'stun:stun.l.google.com:19302' }] };
const enc = o => btoa(unescape(encodeURIComponent(JSON.stringify(o)))), dec = s => JSON.parse(decodeURIComponent(escape(atob(s.trim().replace(/\s+/g, '')))));
const gathered = pc => new Promise(res => {
  if (pc.iceGatheringState === 'complete') return res();
  const t = setTimeout(res, 3000); pc.addEventListener('icegatheringstatechange', () => { if (pc.iceGatheringState === 'complete') { clearTimeout(t); res(); } });
});

export function createNet(on) {
  const peers = new Map(); let role = null, nid = 1, pending = null, hostCh = null, hostPc = null;
  const wire = (ch, id) => {
    ch.onmessage = e => { let m; try { m = JSON.parse(e.data); } catch (x) { return; } on.msg(id, m); };
    ch.onclose = () => { if (id === 0) { if (hostCh === ch) { hostCh = null; on.close(0); } } else if (peers.get(id) && peers.get(id).ch === ch) { peers.delete(id); on.close(id); } };
  };
  // an abrupt exit never closes the channel cleanly, so watch the connection state as well
  const watch = (pc, drop) => { pc.onconnectionstatechange = () => { const st = pc.connectionState; if (st === 'failed' || st === 'closed') drop(); else if (st === 'disconnected') setTimeout(() => { if (pc.connectionState !== 'connected') drop(); }, 4000); }; };
  const N = {
    get role() { return role; }, peers,
    // host: step 1, make an invite code
    async invite() {
      role = 'host'; if (pending) pending.pc.close();
      const pc = new RTCPeerConnection(ICE), ch = pc.createDataChannel('g'), id = nid++;
      pending = { pc, ch, id };
      ch.onopen = () => { peers.set(id, { pc, ch, name: 'Player', f: 'random', gen: 'random' }); wire(ch, id); if (pending && pending.id === id) pending = null; on.open(id); };
      watch(pc, () => { if (peers.get(id) && peers.get(id).ch === ch) { peers.delete(id); pc.close(); on.close(id); } });
      await pc.setLocalDescription(await pc.createOffer()); await gathered(pc);
      return enc({ o: pc.localDescription.sdp });
    },
    // host: step 3, accept the guest's reply code
    async accept(code) { if (!pending) throw new Error('Create an invite first.'); await pending.pc.setRemoteDescription({ type: 'answer', sdp: dec(code).a }); },
    // guest: step 2, turn an invite into a reply code
    async join(code) {
      role = 'guest'; if (hostPc) hostPc.close();
      const pc = hostPc = new RTCPeerConnection(ICE);
      pc.ondatachannel = e => { hostCh = e.channel; wire(hostCh, 0); hostCh.onopen = () => on.open(0); if (hostCh.readyState === 'open') on.open(0); };
      watch(pc, () => { if (hostPc === pc && hostCh) { hostCh.onclose = null; hostCh = null; pc.close(); on.close(0); } });
      await pc.setRemoteDescription({ type: 'offer', sdp: dec(code).o });
      await pc.setLocalDescription(await pc.createAnswer()); await gathered(pc);
      return enc({ a: pc.localDescription.sdp });
    },
    send(id, m) { const ch = id === 0 ? hostCh : peers.get(id) && peers.get(id).ch; if (ch && ch.readyState === 'open') ch.send(JSON.stringify(m)); },
    all(m, except) { const s = JSON.stringify(m); for (const [id, p] of peers) if (id !== except && p.ch.readyState === 'open') p.ch.send(s); },
    leave() {
      for (const p of peers.values()) { p.ch.onclose = null; p.pc.close(); } peers.clear();
      if (pending) { pending.pc.close(); pending = null; }
      if (hostPc) { if (hostCh) hostCh.onclose = null; hostPc.close(); hostPc = hostCh = null; }
      role = null;
    },
  };
  return N;
}
