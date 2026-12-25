"""Six battle scores. All sit on the game's grid (108 bpm, forty bars,
centred on D like the endgame themes), each in three layers that play
together: calm, tension over it, battle over both. What tells the factions
apart is mode, pulse and colour, never a quoted anthem or folk tune.

  us       metal in D, minor third and flat fifth against a hook with a major
           third: guitars, bass, kit, boots and machines (band.py)
  china    machine metal on D E G A C, once on B: chords and tune in fourths,
           sixteenths with exact holes that count to seven against the four,
           sequenced bass before the guitars, motors, relays and a press
  ashfall  D minor in twelve-eight; frame drum, cajon, struck scrap, solo cello
  uk       dry metal in D dorian, 3+3+2 in everything: a riff that will not
           move over a bass that walks, two lead guitars in thirds, rope drum
           beside the kit, a limping diesel, an organ far behind
  russia   D minor at half time; low strings, wordless voices, deep brass, and
           the heaviest floor of all: sub, growling bass, great drums, steel
  nkorea   D with lowered second and raised fourth; one strict machine pulse
"""
import numpy as np

import band
import engine as E
import players as P
from engine import Song
from players import (DRUMS, INST, bassline, beat, blare, chords, dig, drum, figure, floor, gone, growl, hold, line, pads,
                     riff, rise, span)

ALL = span(1, 40)


def seq_(**k):
    return lambda m, d: E.seq(m, d, **k)


def kit(s, layer="battle", low=-19.0, room=0.12):
    """Tracks every battle layer has: the weight at the bottom."""
    return s.track(layer, "sub hits", low - 3.5, stage=0.05, fx="hp:30 lp:160"), \
        s.track(layer, "ensemble drums", low + 1.5, stage=0.22, rm=room, fx="hp:45 peak:350:-3:0.9 shelf:2500:5", comp=(5, 2.5, 0.02, 0.12), sat=5)


# --------------------------------------------------------------------------

def us():
    """Groove metal by the clock. The riff leans on the seventh and the
    twelfth sixteenth, on C, F and G, and falls back to D; everything else,
    also the calm layer, is made from its rhythm.

      1-8    riff A, with a turn at the end      21-28  riff B, off the beat
      9-16   under the hook                      29-34  half time; the last bar stops
      17-20  boots, bass and steel alone         35-40  the hook again, all in"""
    s = Song(40, "United States")
    # Only the hardest hits reach these.
    s.top = {"calm": 0.4, "tension": 0.5, "battle": 0.55}
    A = "D = = d . d C = d d . F = . d d | D = = d . d C = . d G/ = = F = d"
    turn = "D = = d . d C = d d . F = . G Ab | G = = g . g F = . f C = c . c c"
    H = ("D = = d . d D = d d . d D = d d | D = = d . d C = c c . c C = c c | F = = f . f F = g g . g G/ = g g | D = = d . d D = d . d d A = = = |"
         "D = = d . d D = d d . d D = d d | D = = d . d C = c c . c F/ = f f | Ab = = ab . ab G = g g . g F = f f | D~& = = = = = = = . . . . . . . .")
    B = ("d d D/ = d d d G = d d d Ab = d d | d d D/ = d d d C^ = d d d A = G = | d d D/ = d d d G = d d d Ab = d d | d d D/ = d d d F^ = d d d C^ = A = |"
         "bb bb Bb/ = bb bb bb D^ = bb bb bb C^ = bb bb | bb bb Bb/ = bb bb bb F^ = bb bb bb D^ = C^ = | c c C/ = c c c G = c c c F = c c | c c C/ = c c c Bb = c A = G = E =")
    HALF = ("D/~& = = = = = = = = = = = = . d d | F~ = = = = = = = C~ = = = = = = = | G/~ = = = = = = = = = = = = . g g |"
            "Bb~ = = = = = = = C^~ = = = = = = = | D~ = = = = = = = = = = = = = = = | . . . . . . . . . . . . . . . .")
    R = ("D = = d d d D = d d d d D = d d | D = = d d d C = c c c c C = c c | F = = f f f F = g g g g G/ = g g | D = = d d d D = d d d d A = = = |"
         "Ab = = ab ab ab G = g g g g F = f f | C = = c . c C = Eb/ = = = . . . .")
    STOP = " | ".join(["." + " ." * 15] * 4)
    song = " | ".join([A, A, A, turn, H, STOP, B, HALF, R])
    riff_ = band.tab(song)
    low = band.tab(song, low="C1") + band.tab(
        "D = = . . . d d . . D\\ = . . d . | D = = . . . F/ = . . E = . . d . | D = = . . . d d . . G/ = . . F = | D~ = = = = . . . . . . . . . . .", 16, "C1")
    low.sort(key=lambda h: h.at)
    hook = band.melody("A4:1.5 G4:.5 F#4:1/ D4:1 | C4:.5 D4:1.5 r:.5 D4:.5 F4:.5 G4:.5 | A4:1.5 C5:.5 B4:1 G4:1 | A4:3~ r:1 |"
                       "A4:1.5 G4:.5 F#4:1/ D4:1 | C4:.5 D4:1.5 r:.5 D4:.5 F4:.5 A4:.5 | C5:1.5 B4:1.5 A4:1 | D5:2~ r:2", 8)
    call = band.melody("r:.5 F4:.5 F4:.5 D4:2.5 | r:.5 F4:.5 G4:.5 Bb4:2.5 | r:.5 G4:.5 G4:.5 E4:2.5 | r:.5 G4:.5 Bb4:.5 C5:1.5 B4:.5 G4:.5", 24)
    wide = band.melody("A4:3~ G4:1 | A4:2 G4:1 E4:1 | B4:3~ A4:1 | D5:2 C5:2 | D5:4~", 28)
    back = band.melody("A4:1.5 G4:.5 F#4:1/ D4:1 | C4:.5 D4:1.5 r:.5 D4:.5 F4:.5 G4:.5 | A4:1.5 C5:.5 B4:1 G4:1 | A4:3~ r:1 | C5:1.5 B4:1.5 A4:1 | G4:1.5 E4:.5 Eb4:1/ r:1", 34)
    n = s.n
    roots = "D D D D D D D G D C F D D C Ab D D D D D D D D D Bb Bb C C D F G Bb D D D C F D Ab C".split()

    def lay(t, x, at, g=1.0):
        """`x` ends up with its loudest 50 ms at `g`."""
        p = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
        t.add((x / p * 0.1 * g).astype(np.float32), at)

    # ---- calm: the machine idling. The riff's own rhythm, a long way down.
    t = s.track("calm", "idle pulse", -22.5, rm=0.06, stage=0.05, fx="hp:34 peak:250:-2")
    skel = band.tab(" | ".join([A.lower(), A.lower(), A.lower(), turn.lower(), H.lower().replace("~", ""), STOP, B.lower(), HALF.lower().replace("~", ""), R.lower()]))
    skel += band.tab("d . . d . d . . d d . . . . d . | d . . d . d . . d d . f . . d . | d . . d . d . . d d . . . . d . | d . . d . d . . . . . . . . . .", 16)
    skel = [h for h in skel if h.at < 112 or h.at >= 136] + band.tab(
        "d! . . d . d d . . . d . . . d d | f! . . f . f f . c! . . c . c c . | g! . . g . g g . . . g . . . g g | bb! . . bb . bb bb . c! . . c . c c . | d! . . d . d d . . . d . . . d d | d! . . . . . . . d . . . . . . .", 28)
    for h in skel:
        h.marks = h.marks.replace("/", "") + ("!" if h.at * 4 % 16 in (0, 6, 11) else "")
        h.dur = 0.25
    sweep = s.curve([(0, -4), (8, 1), (16, 4), (20, -2), (28, 5), (34, -5), (36, 1)])
    y = band.acid(n, skel, 1.15 * sweep, 2.6, 0.08, 1.8, 2.2, 0.45, 0.7)
    z = band.acid(n, skel, 0.7, 0.4, 0.09, 0.0, 1.0, 0.0, 0.85, up=-12)
    # Half of it through the bass player's amplifier.
    g = band.amp(y, "grind", 0.6, gated=False, noise=-90, dyn=0.3, cab=5)
    y = y + 0.45 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y + 0.6 * z, y + 0.6 * z], 1)
    t = s.track("calm", "column far off", -26.5, stage=0.3, hall=0.18, fx="hp:50")
    beat(t, "boots far", "x...o...x...o...", span(1, 8), 0.8)
    beat(t, "boots far", "x...x...x...x...", span(9, 40), 0.85)
    t.ride = s.curve([(0, -5), (8, -1), (16, 3), (20, 0), (28, -4), (33, 3), (34, -2), (39, -3)])
    t = s.track("calm", "shop floor", -30.5, stage=0.15, rm=0.1, fx="hp:120 lp:7500:1 peak:2400:-3:0.7")
    beat(t, "hat machine", "o.-.o.-.o.-.o.--", span(1, 16) + span(21, 28) + span(35, 40), 0.7, 0.4)
    beat(t, "clank", "....o.......x...", span(5, 16) + span(21, 28) + span(35, 40), 0.6, -0.25, choke=0.3)
    beat(t, "clank", "........x.......", span(29, 33), 0.6, -0.25)
    beat(t, "pipe", "..........-...-.", span(9, 16) + span(35, 40), 0.6, 0.5)
    t = s.track("calm", "guitar through a wall", -24.5, stage=0.18, hall=0.12, pan=-0.12, width=1.3, fx="hp:230 lp:1500:2 peak:700:3:0.8")

    def figure_(tk):
        for h in band.only(riff_, (1, 8), (21, 28)):
            if not h.mute:
                tk.string(h.root + 12, h.at, h.dur + 0.2, 0.7, 0.4, s=1)
            elif h.at * 2 % 1 == 0:
                tk.string(h.root + 12, h.at, 0.2, 0.4, 2.5, s=0)
        band.sing(tk, [q for q in hook if q[0] >= 48] + call[8:] + back[:-6], 0.6)
        for b, r in ((28, 50), (29, 53), (29.5, 48), (30, 55), (31, 58), (31.5, 60), (32, 62)):
            tk.tremolo(r, b * 4, 2 if b % 1 or b in (29, 31) else 4, 0.45, 4, (0, 7))
        for b in (16, 18):
            for i, m in enumerate((62, 60, 53, 55)):
                tk.string(m, b * 4 + i * 1.5 + 0.5, 1.4, 0.5, 0.0, s=2)
    band.players_(t, figure_, [(0, 71, "clean", 5, 0.0)], drive=1.3, dyn=0.2, noise=-55)
    band.echo(t, 0.75, 0.42, 5, 1500)
    t = s.track("calm", "plant", -31, width=1.3, hall=0.15, fx="hp:45 lp:5000:1")
    t.buf += E.bed(n, 90, 2600, 4, 4.5) * 0.6
    x = np.arange(n) / E.SR
    q = 2 * np.pi * np.round(E.hz(38) * n / E.SR) / n * np.arange(n)
    hum = (np.sin(q) + 0.5 * np.sin(2 * q + 1) + 0.35 * np.sin(3 * q) + 0.2 * np.sin(5 * q + 2) + 0.12 * np.sin(7 * q)) * (1 + 0.25 * np.sin(2 * np.pi * np.arange(n) / E.BEAT))
    t.buf += (hum * 0.35)[:, None].astype(np.float32)
    t.ride = s.curve([(0, 0), (16, 4), (20, -2), (32, 2), (34, 0)])
    t = s.track("calm", "steel and air", -28.5, hall=0.4, stage=0.25, width=1.2, fx="hp:150 lp:6500:1 peak:2200:-3:0.7")
    for b, k, p in ((1, "rail", -.5), (3, "pipe", .5), (6, "rail", .3), (10, "pipe", -.4), (12, "rail", .5), (16, "rail", 0), (17, "pipe", .5), (18, "rail", -.5), (19, "pipe", .2),
                    (22, "pipe", -.6), (25, "rail", .5), (28, "rail", -.3), (30, "pipe", .4), (33, "rail", 0), (36, "pipe", -.5), (38, "rail", .4)):
        P.drum(k).play(t, b * 4 + (1.5 if b % 2 else 2.75), 0.55, p)
    for b, d, k in ((4, 0.9, 1), (11, 0.7, 2), (15, 1.3, 3), (19, 0.9, 4), (26, 0.8, 5), (31, 1.2, 6), (37, 0.8, 7)):
        lay(t, band.hydraulic(d, k, k % 2), b * 4 + 2, 0.5)
    t = s.track("calm", "empty channel", -34, pan=0.35, stage=0.2, fx="hp:500 lp:2100")
    for i, (b, d) in enumerate(((2, 1.5), (7, 1.0), (13, 2.0), (22, 1.2), (26, 1.6), (29, 2.4), (38, 1.3))):
        lay(t, band.radio(d, i), b * 4 + (i % 3), 0.6)
    t = s.track("calm", "swells", -29.5, hall=0.3, fx="hp:200 lp:5500:1")
    for b, d in ((8, 4), (16, 3), (20, 2), (28, 4), (34, 2), (40, 3)):
        lay(t, band.backwards(P.drum("china").xs[3], d), b * 4 - d, 0.8)

    # ---- tension: the rhythm section
    body = span(1, 16) + span(21, 28) + span(35, 39)
    t = s.track("tension", "kick", -22, fx="hp:34 peak:3800:4:0.8", bus="drums")
    beat(t, "kick", "X..x..X.x..X..x.|X..x..X...X..x.x", span(1, 8), 0.95)
    beat(t, "kick", "X..x..X.x..x..x.", span(9, 15), 0.95)
    beat(t, "kick", "X.......X.......|X.......X.....x.", span(16, 20), 0.95, gaps={15: 2, 19: 2})
    beat(t, "kick", "X.x.X..xX.x.X..x", span(21, 28), 0.95)
    beat(t, "kick", "X.........x.....|X.......x.......", span(29, 34), 1.0)
    beat(t, "kick", "X..xx.X.x..xx.x.", span(35, 39), 0.95)
    beat(t, "kick", "X..x..X.X.......", [39], 1.0)
    t = s.track("tension", "snare", -25.5, rm=0.12, pan=-0.04, fx="hp:120", bus="drums")
    beat(t, "dry snare", "....X.......X...", body, 0.9)
    beat(t, "dry snare", "........X.......", span(29, 33), 0.95)
    beat(t, "dry snare", ".......-.-.....-|.........-....--", span(9, 15) + span(21, 28), 0.7)
    beat(t, "dry snare", "............xxxX", [7, 27, 39], 0.9)
    t.ride = s.curve([(0, 0), (28, 0), (28.2, 2.5), (33, 2.5), (33.2, 0)])
    t = s.track("tension", "hats", -30.5, pan=0.28, fx="hp:3500 shelf:9000:-2", rm=0.05)
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", span(1, 8) + span(35, 39), 0.8)
    beat(t, "hat machine", "x-o-x-o-x-o-x-ox", span(9, 16) + span(21, 28), 0.8, gaps={15: 2})
    beat(t, "hat loose", "x...x...x...x...", span(29, 33), 0.7, choke=0.25)
    t = s.track("tension", "column", -27, stage=0.12, fx="hp:55 peak:2500:-2")
    beat(t, "boots left", "x.......x.......", span(1, 40), 0.9, -0.15)
    beat(t, "boots right", "....x.......x...", span(1, 40), 0.9, 0.15)
    t.ride = s.curve([(0, -4), (15.9, -4), (16, 4), (20, 4), (20.1, -4), (28, -4), (28.1, 0), (33, 1), (33.1, 5), (34, 5), (34.1, -4)])
    t = s.track("tension", "bass guitar", -21, fx="hp:30:3", bus="low")
    band.bassist(t, low, 11, 0.72)
    s.bus("tension", "low", drive=0, press=0.2, duck=7.0)
    t = s.track("tension", "chugs", -22.3, rm=0.05, fx="hp:95 peak:170:-2:1 peak:2200:-2:0.8")
    under = [band.Hit(h.at, min(h.dur, 0.5), h.root - (12 if h.root > 46 else 0), True, h.marks + ("" if h.mute else "!")) for h in riff_]
    band.players_(t, lambda tk: tk.play(under, 0.8, 2.3), [(-1, 21, "knife", 1, 1.0), (1, 22, "knife", 2, -1.0)])
    t = s.track("tension", "sequence", -27, pan=0.0, stage=0.08, fx="hp:180 lp:4500:1")
    seq16 = band.moved(band.tab(" | ".join(["d d^ d, d! d^ d, f/ d d! d^/ d, d c^ d! d, d^"] * 40)), roots)
    seq16 = band.only(seq16, (9, 15), (21, 28), (35, 39))
    y = band.acid(n, seq16, s.curve([(8, -4), (15, 5), (20, -3), (28, 7), (34, -2), (39, 4)]), 3.2, 0.10, 2.6, 2.6, 0.0, 0.55, up=12)
    t.buf += np.stack([y, np.roll(y, 420) * 0.8], 1)
    t.ride = s.curve([(8, -4), (15, 1), (20, -3), (28, 2), (34, -1), (39, 1)])
    t = s.track("tension", "steelwork", -28, stage=0.25, rm=0.12, fx="hp:90 peak:2400:-3:0.7")
    beat(t, "pipe", "......x.........|..........x..o..", span(17, 20), 0.8, 0.35, gaps={19: 2})
    beat(t, "clank", "....x.......x...", span(17, 20), 0.8, -0.2, gaps={19: 2})
    beat(t, "rail", "x...............", [8, 20, 28, 34], 0.8, 0.2)
    beat(t, "pipe", "....o.......o...", span(9, 15) + span(35, 39), 0.6, 0.4)
    t = s.track("tension", "low toms", -26, rm=0.1, fx="hp:45", bus="drums")
    beat(t, "tom 22", "........x..xx.xx", [15], 0.9)
    beat(t, "tom 22", "x......x........", span(29, 33), 0.8)
    beat(t, "tom 18", "........o.x.x.xx", [19], 0.9)
    t = s.track("tension", "air", -30.5, stage=0.15, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((8, 4), (20, 4), (28, 4), (34, 2)):
        t.add(E.riser(d, 300, 6000, b), b * 4 - d)
    for b, d, k in ((16, 0.9, 11), (18, 0.7, 12), (33, 1.0, 13)):
        lay(t, band.hydraulic(d, k), b * 4 + 2, 0.7)

    # ---- battle: the wall
    s.bus("battle", "drums", drive=2.4, mix=0.5)
    t = s.track("battle", "wall", -21.3, rm=0.03, fx="hp:85 peak:165:-2.5:1.1 peak:2100:-1.5:0.8")
    full = [h for h in riff_]
    band.players_(t, lambda tk: tk.play(full, 0.92, 2.6), [(-1, 31, "wall", 3, 1.5), (1, 32, "wall", 4, -1.0)])
    t.ride = s.curve([(0, 0), (28, 0), (28.2, -1.5), (33, -1.5), (33.2, 0)])
    t = s.track("battle", "second pair", -24, rm=0.04, fx="hp:110 peak:2100:-1:0.8")

    def second(tk):
        tk.play(full, 0.85, 2.4)
        tk.tremolo(50, 128, 4, 0.7, 8, (0, 7))
        tk.scrape(66 if tk.push > 0 else 78, 2, 0.6)
        tk.scrape(134.5, 1.5, 0.8, False)
        for b in (4, 4.5, 5, 6, 6.5):
            tk.dead(b * 4 + 1, 0.45)
    band.players_(t, second, [(-0.85, 33, "knife", 6, -2.0), (0.85, 34, "knife", 7, 2.0)], chord=(0, 7, 12, 19))
    t.ride = s.curve([(0, 0), (28, 0), (28.2, -1.5), (33, -1.5), (33.2, 0)])
    t = s.track("battle", "hook", -23.5, stage=0.16, rm=0.1, width=0.8, fx="hp:220 lp:2600:2 peak:1800:-3:0.8")
    tune = hook + call + wide + back
    band.players_(t, lambda tk: band.sing(tk, tune, 0.85), [(-0.35, 41, "lead", 8, 0.0), (0.35, 42, "lead", 9, 3.0)], dyn=0.15)
    t = s.track("battle", "hook synth", -26.5, stage=0.14, fx="hp:120 lp:2200:2")
    t.buf += band.lead_synth(n, tune, 1100)
    t = s.track("battle", "big kick", -23, fx="hp:32 peak:3200:3:0.8", bus="drums")
    beat(t, "kick big", "X...o...X...o...", span(1, 8), 0.95)
    beat(t, "kick big", "X.......X.......", span(9, 16) + span(21, 28), 0.95, gaps={15: 2})
    beat(t, "kick big", "X...x...X...x...", span(17, 20), 1.0, gaps={19: 2})
    beat(t, "kick big", "X.........x.....", span(29, 33), 1.0)
    beat(t, "kick big", "X.......X.......", [33], 1.0)
    beat(t, "kick long", "X.ooX.ooX.ooX.oo", span(35, 38), 0.8)
    beat(t, "kick big", "X..x..X.X.X.....", [39], 1.0)
    t = s.track("battle", "gated snare", -21.8, rm=0.06, fx="hp:110 peak:2600:-1.5:0.8", bus="drums")
    beat(t, "rim snare", "....X.......X...", body, 1.0)
    beat(t, "rim snare", "........X.......", span(29, 33), 1.0)
    beat(t, "rim snare", "............xxXX", [7, 27, 39], 0.95)
    t.ride = s.curve([(0, 0), (28, 0), (28.2, 3), (33, 3), (33.2, 0)])
    t = s.track("battle", "toms", -23.5, rm=0.08, fx="hp:42", bus="drums")
    beat(t, "tom 18", "........X.xx....", [15, 39], 0.95, -0.35)
    beat(t, "tom 22", "............X.xX", [15], 1.0, 0.3)
    beat(t, "tom 22", "X.....x.X.....xx", span(17, 19), 0.9, 0.2)
    beat(t, "tom 22", "X.....x.X...x.x.", span(29, 33), 0.8, 0.25)
    beat(t, "tom 18", "..x..xx...x..x..", span(21, 28), 0.55, -0.3)
    t = s.track("battle", "trash", -26.3, stage=0.1, fx="hp:450 peak:2200:-4:0.6 shelf:7000:1")
    beat(t, "china", "x...............", [0, 8, 20, 28, 34], 0.95, 0.3)
    beat(t, "china", "x...............", [4, 12, 24, 30, 32, 38], 0.7, -0.35)
    beat(t, "trash", "x...x...x...x...", span(1, 8) + span(21, 28), 0.6, 0.4, choke=0.3)
    beat(t, "trash", "x.x.x.x.x.x.x.x.", span(35, 39), 0.62, 0.4, choke=0.2)
    beat(t, "hat loose", "x...x...x...x...", span(9, 15), 0.7, 0.35, choke=0.22)
    t = s.track("battle", "column beside the road", -24.5, stage=0.1, fx="hp:50")
    beat(t, "boots left", "X.......X.......", span(1, 40), 0.95, -0.3)
    beat(t, "boots right", "....X.......X...", span(1, 40), 0.95, 0.3)
    beat(t, "clapping", "....x.......x...", span(17, 20) + span(33, 34), 0.8)
    t.ride = s.curve([(0, -8), (15.9, -8), (16, 3), (20, 3), (20.1, -8), (28, -8), (28.1, -3), (33, -2), (33.1, 4), (34, 4), (34.1, -8)])
    t = s.track("battle", "forge", -26, rm=0.15, stage=0.12, fx="hp:100 peak:2500:-3:0.7")
    beat(t, "forge", "....X.......X...", span(17, 20), 0.9, -0.15, gaps={19: 2})
    beat(t, "clank", "....x.......x...", span(9, 15) + span(35, 39), 0.7, -0.3)
    beat(t, "anvil", "..x...x...x...x.", span(21, 28), 0.5, 0.45)
    beat(t, "rail", "x...............", [0, 20, 34], 0.9)
    t = s.track("battle", "stabs", -26.5, rm=0.05, fx="hp:180 lp:3500:1")
    for h in band.only(riff_, (3, 4), (7, 8), (25, 28)):
        if not h.mute:
            t.add(band.stab(h.root + 12 if h.root < 46 else h.root, 0.3, (0, 7, 12), 1700, 3) * 0.5, h.at)
    for b in (8, 20, 28, 34):
        t.add(band.stab(38, 0.7, (0, 12, 19, 24), 2000, 5) * 0.8, b * 4)
    t = s.track("battle", "siren and voices", -29.5, vast=0.25, stage=0.2, fx="hp:250 lp:2400:2")
    lay(t, band.siren(16, 196, 392, 2.0), 116, 1.0)
    for b, d, m in ((28, 4, 50), (28, 4, 57), (29, 2, 53), (29.5, 2, 52), (30, 4, 55), (30, 4, 59), (31, 2, 58), (31.5, 2, 60), (32, 4, 50), (32, 4, 57)):
        t.add(E.choir(m, d, "oh", 0.3, 0.6) * 0.16, b * 4)
    t = s.track("battle", "drops", -25, fx="hp:28 lp:120", bus="drums")
    for b in (0, 8, 16, 20, 28, 34):
        P.drum("sub").play(t, b * 4, 1.0)
    t = s.track("battle", "air", -29.5, stage=0.1, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((8, 2), (20, 2), (28, 3), (34, 1), (40, 1.5)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), b * 4 - d, 1.0)
    return s


# --------------------------------------------------------------------------

DRUMS.update({
    "cn kick": lambda: P.Stack(("cn kick dry", 1.0, 1.0), heavy=0.7),
    "cn kick dry": lambda: P.Made(*band.kicks(55, 0.075, 3.4, 2.4, 230, real=0.4, long=0.19)),
    "cn snare": lambda: P.Made(*band.snares(1.12, 215, 1.1, 0.16, 0.10, 2.4, rattle=0.9, seed=21)),
    "cn snare gated": lambda: P.Made(*band.snares(1.0, 196, 1.0, 0.8, 0.17, 2.7, rattle=0.8, seed=22)),
    "cn snare machine": lambda: P.Made(*band.machine_snare()),
    # One step of a column that has drilled it for months.
    "drill left": lambda: P.Made(*[band.boots(70, 0.0045, 1.0, 0, i + 40, 0.35) for i in range(4)], lead=0.06),
    "drill right": lambda: P.Made(*[band.boots(70, 0.0045, 1.0, 1, i + 40, 0.35) for i in range(4)], lead=0.06),
    "drill far": lambda: P.Made(*[band.boots(70, 0.007, 0.12, i % 2, i + 60) for i in range(4)], lead=0.06),
})


def china():
    """A sequencer that counts to seven while the column counts to four:
    bursts of sixteenths with exact holes, even again every two bars. The
    chords climb by fourths, D G C, and fall, A E; nothing in the scale is
    major or minor. The hook falls and rises in the same fourths.

      1-4    riff A, in sevens              25-32  the hook again, the holes
      5-12   the hook over it, once in B           filled, and up to the top
      13-20  riff B, square, rising         33-36  half time, B D G A
      21-24  stamp and boots alone          37-38  the count alone
                                            39-40  riff A"""
    s = Song(40, "China")
    s.top = {"calm": 0.4, "tension": 0.5, "battle": 0.55}
    n = s.n
    A = "D = d . d d . G = d . d d . C^ = | d . d d . A = d . d d . E = d d"
    Ab = "B = b . b b . E = b . b b . A = | b . b b . F# = b . b b . C# = b b"
    UP = "E = e . e e . A = e . e e . G = | g . g g . A = g . C^ = . D^ = d d"
    B = ("B = . b b b b . b b E . . b b . | B = . b b b b . b b A . . b b . | B = . b b b b . b b E . . b b . | B = . b b b b . F# = B^ = A = F# = |"
         "D = . d d d d . d d G . . d d . | D = . d d d d . d d C^ . . d d . | E = . e e e e . e e A . . e e . | G = . g g g g . G = A = C^ = D^ =")
    rest = "." + " ." * 15
    HALF = "D/~ = = = = = = = = = = = . . d d | B~ = = = = = = = = = = = . . b b | G/~ = = = = = = = = = = = . . g g | A~ = = = = = = = = . a . a a a a"
    song = " | ".join([A, A, A, A, Ab, A, B, "D = " + "." + " ." * 13, rest, rest, rest, A, A, Ab, UP, HALF, "D = " + "." + " ." * 13, rest, A])
    riff_ = band.tab(song, low="B1")
    low = band.tab(song, low="B0")

    # What the sequencer makes of it: the holes are filled an octave up, so
    # that nothing is left but the count.
    def stream(text):
        out = []
        for bar in text.split("|"):
            toks = bar.split()
            home = next((q for q in toks if q[0].islower()), "d")
            row = []
            for q in toks:
                if q == ".":
                    row.append(home + "^,")
                elif q == "=":
                    row.append(row[-1].strip("!"))
                else:
                    a, up, down, _ = band.TOKEN.fullmatch(q).groups()
                    row.append(a.lower() + up + down + ("!" if a[0].isupper() else ""))
            out.append(" ".join(row))
        return " | ".join(out)

    seven = "d! d d d^, d d d^, d! d d d^, d d d^, d! d | d d^, d d d^, d! d d d^, d d d^, d! d d d"
    count = band.tab(" | ".join([stream(" | ".join([A, A, A, A, Ab, A, B])), seven, seven, stream(" | ".join([A, A, Ab, UP])), seven, seven, seven, stream(A)]), low="B1")
    count = [h for h in count if not 128 <= h.at < 144] + band.moved(band.only(count, (33, 36)), "D B G A".split() * 10)
    count.sort(key=lambda h: h.at)
    for h in count:
        h.dur = 0.25

    fall = "D5:.5 A4:1 C5:.5 G4:2 | A4:.5 E4:1 G4:.5 D4:2"
    climb = "D4:.5 G4:1 E4:.5 A4:2 | G4:.5 C5:1 A4:.5 D5:2"
    dark = "B4:.5 F#4:1 A4:.5 E4:2 | F#4:.5 C#4:1 E4:.5 B3:2"
    calls = "r:4 | r:2 E4:.5 A4:1.5 | r:4 | r:2 F#4:.5 B4:1.5 | r:4 | r:2 G4:.5 C5:1.5 | r:4 | r:2 A4:.5 D5:1.5"
    hook = band.melody(" | ".join([fall, climb, dark, climb]), 4)
    call = band.melody(calls, 12)
    again = band.melody(" | ".join([fall, climb, dark, climb]), 24)
    wide = band.melody("D5:3 A4:1 | B4:3 F#4:1 | C5:3 G4:1 | A4:1.5 D5:2.5", 32)
    last = band.melody(fall, 38)
    tune = hook + call + again + wide + last

    def lay(t, x, at, g=1.0):
        """`x` ends up with its loudest 50 ms at `g`."""
        p = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
        t.add((x / p * 0.1 * g).astype(np.float32), at)

    # ---- calm: the count, an assembly line, a column far off.
    t = s.track("calm", "count", -22, rm=0.04, fx="hp:34 peak:260:-2")
    sweep = s.curve([(0, -3), (4, 0), (12, 4), (20, 2), (21, -5), (24, 3), (32, -2), (36, -6), (38, -2)])
    y = band.acid(n, count, 1.05 * sweep, 2.4, 0.06, 2.0, 2.2, 0.5, 0.55)
    z = band.acid(n, count, 0.7, 0.4, 0.09, 0.0, 1.0, 0.0, 0.8, up=-12)
    g = band.amp(y, "grind", 0.5, gated=False, noise=-90, dyn=0.3, cab=5)
    y = y + 0.35 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y + 0.6 * z, y + 0.6 * z], 1)
    t.ride = s.curve([(0, 0), (20, 0), (20.1, -5), (23.5, -2), (24, 0), (36, 0), (36.1, -4), (38, -1)])
    t = s.track("calm", "column far off", -27, stage=0.25, hall=0.12, fx="hp:50")
    beat(t, "drill far", "x...x...x...x...", ALL, 0.85)
    t.ride = s.curve([(0, -3), (12, 0), (20, 3), (24, -3), (32, -2), (36, 3), (38, -3)])
    t = s.track("calm", "relays", -31, rm=0.08, fx="hp:300 lp:8000:1 peak:2400:-3:0.7")
    beat(t, "hat machine", "x-o-x-o-x-o-x-o-", span(1, 20) + span(25, 36) + span(39, 40), 0.6, 0.35)
    beat(t, "pipe", "...o......o.....|.o......o.......", span(1, 12) + span(25, 32), 0.5, -0.4, choke=0.12)
    beat(t, "pipe", "..o..........o..", span(13, 20), 0.5, -0.4, choke=0.12)
    t = s.track("calm", "arms", -32, stage=0.2, width=1.2, fx="hp:200 lp:3600:2")
    for b in range(0, 40, 2):
        r = {8: -3, 28: -3, 12: -3, 14: -3}.get(b, 0)
        for at, d, m, back in ((1.5, 0.42, 57, False), (3.0, 0.30, 62, True), (5.25, 0.42, 64, False), (6.5, 0.5, 57, True)):
            t.add(band.servo(d, m + r, b + int(at), back) * 0.3, b * 4 + at)
    t = s.track("calm", "guitar through a wall", -26, stage=0.2, hall=0.12, pan=0.1, width=1.3, fx="hp:260 lp:1700:2 peak:700:2:0.8")

    def figure_(tk):
        for h in band.only(riff_, (1, 4), (13, 20), (31, 32)):
            if not h.mute:
                for i, k in enumerate((12, 17)):
                    tk.string(h.root + k, h.at, 0.7, 0.6, 0.5, s=1 + i, off=0.004 * i)
        band.sing(tk, [q for q in call if q[1] > 1] + again[:16] + wide, 0.55)
    band.players_(t, figure_, [(0, 171, "clean", 5, 0.0)], drive=1.2, dyn=0.2, noise=-55, loose=0.8)
    band.echo(t, 0.75, 0.42, 5, 1600)
    t = s.track("calm", "hall", -32, width=1.3, hall=0.1, fx="hp:45 lp:4500:1")
    t.buf += E.bed(n, 100, 2400, 14, 4.2) * 0.6
    x = np.arange(n)
    q = 2 * np.pi * np.round(E.hz(38) * n / E.SR) / n * x
    hum = (0.5 * np.sin(2 * q) + 0.4 * np.sin(3 * q + 1) + 0.3 * np.sin(4 * q) + 0.15 * np.sin(6 * q + 2) + 0.1 * np.sin(9 * q))
    t.buf += (hum * 0.05)[:, None].astype(np.float32)
    t = s.track("calm", "press far off", -29, hall=0.3, stage=0.3, fx="hp:60 lp:4500:1 peak:2200:-3:0.7")
    for b in range(1, 40, 2):
        lay(t, band.hydraulic(0.55, b % 4, True), b * 4 + 2, 0.35)
        P.drum("clank").play(t, b * 4 + 3, 0.55, 0.2, 0.75)
    t = s.track("calm", "swells", -31, hall=0.3, fx="hp:200 lp:5500:1")
    for b, d in ((4, 2), (12, 4), (24, 4), (32, 2), (38, 4)):
        lay(t, band.backwards(P.drum("china").xs[2], d), b * 4 - d, 0.8)

    # ---- tension: the sequencer to the front, the band cut to the count
    loud_ = span(1, 20) + span(25, 32) + span(39, 40)
    sevens = span(1, 12) + span(25, 32) + span(39, 40)
    t = s.track("tension", "kick", -22, fx="hp:34 peak:3800:4:0.8", bus="drums")
    beat(t, "cn kick", "X.x....X.x....X.|X.x..X..X.x.....", span(1, 12) + span(39, 40), 0.95)
    beat(t, "cn kick", "X..x..x.X.X..x..", span(13, 20), 0.95)
    beat(t, "cn kick", "X.......X.......", span(21, 24) + span(37, 38), 0.95, gaps={23: 3})
    beat(t, "cn kick", "X.xx..xX.xx..xX.|x.xx.X.xX.xx..x.", span(25, 32), 0.95)
    beat(t, "cn kick", "X.....x...x.....", span(33, 36), 1.0)
    t = s.track("tension", "snare", -24, rm=0.06, pan=0.04, fx="hp:130 peak:215:-5:1.2 peak:1500:3:0.7", bus="drums")
    beat(t, "cn snare", "....X.......X...", loud_, 0.9)
    beat(t, "cn snare", "........X.......", span(33, 36), 0.95)
    beat(t, "cn snare", "............x.xx", [11, 19, 31], 0.8)
    beat(t, "cn snare", "..........x.xxxx", [39], 0.85)
    t = s.track("tension", "machine hats", -27, pan=0.25, fx="hp:3500 shelf:8000:2")
    beat(t, "hat machine", "xoooxoooxoooxooo", loud_ + span(33, 36), 0.85)
    beat(t, "hat tight", "..x...x...x...x.", loud_, 0.7, -0.4)
    beat(t, "hat machine", "x...x...x...x...", span(21, 24), 0.7, gaps={23: 3})
    t = s.track("tension", "column", -26, stage=0.06, fx="hp:55 shelf:1800:3")
    beat(t, "drill left", "X.......X.......", ALL, 0.95, -0.12)
    beat(t, "drill right", "....X.......X...", ALL, 0.95, 0.12)
    t.ride = s.curve([(0, 1), (19.9, 1), (20, 4), (24, 4), (24.1, 1), (32, 1), (35.9, 1), (36, 5), (38, 5), (38.1, 1)])
    t = s.track("tension", "sequence", -20, fx="hp:38:2 peak:330:-2:0.8 peak:2200:-2.5:0.7 lp:5200:1", bus="low")
    run = band.only(count, (1, 20), (25, 36), (39, 40)) + [h for h in band.only(count, (23, 24)) if h.at < 95]
    run.sort(key=lambda h: h.at)
    move = s.curve([(0, 0), (4, 3), (12, 5), (12.1, 0), (20, 7), (21, -9), (22, -9), (23.7, 7), (24, 2), (32, 7), (32.1, -4), (36, 2), (38, 1)])
    y = band.acid(n, run, 1.25 * move, 3.6, 0.075, 2.7, 3.0, 0.5, 0.6)
    g = band.amp(y, "grind", 0.9, gated=False, noise=-90, dyn=0.45, cab=5)
    y = y + 0.8 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y, y], 1)
    t.ride = s.curve([(0, 0), (22, 0), (22.1, -6), (24, 0)])
    t = s.track("tension", "bass guitar", -22.5, fx="hp:28:3", bus="low")
    band.bassist(t, low, 111, 0.74, mute=1.4, length=0.8)
    s.bus("tension", "low", drive=0, press=0.2, duck=5.5)
    t = s.track("tension", "chugs", -23, fx="hp:105 peak:180:-2:1 peak:2200:-2:0.8")
    under = [band.Hit(h.at, min(h.dur, 0.5), h.root - (12 if h.root > 46 else 0), True, h.marks + ("" if h.mute else "!")) for h in riff_]
    band.players_(t, lambda tk: tk.play(under, 0.8, 3.0, 0.62, (0, 5)), [(-1, 121, "knife", 11, 0.5), (1, 122, "knife", 12, -0.5)], loose=0.9, chord=(0, 5, 12), drive=1.2)
    t = s.track("tension", "metal in the holes", -28.5, stage=0.1, rm=0.08, fx="hp:180 peak:2400:-3:0.7")
    beat(t, "pipe", "...x..o...x..o..|.x..o...x..o....", sevens, 0.7, -0.45, choke=0.10)
    beat(t, "pipe", "..x....o.....x..", span(13, 20), 0.7, -0.45, choke=0.10)
    beat(t, "clank", "X......X......X.|.....X......X...", span(37, 38), 0.9, 0.2, choke=0.2)
    beat(t, "rail", "x...............", [0, 12, 20, 24, 32, 36, 38], 0.8, 0.3)
    t = s.track("tension", "stamp", -25.5, stage=0.15, rm=0.1, fx="hp:45 peak:2400:-3:0.7")
    for b in (20, 21, 22, 23):
        for k in (0, 2):
            lay(t, band.hydraulic(0.42, b + k, True), b * 4 + k + 0.25, 0.4)
            if b * 4 + k < 94:
                P.drum("forge").play(t, b * 4 + k + 1, 0.9, 0.1, 0.85)
    t = s.track("tension", "hook hammered", -28, stage=0.08, pan=-0.1, fx="hp:260 lp:2800:2")
    ham = []
    for at, d, m, _ in hook + again:
        for i in range(int(round(d * 4))):
            ham.append(band.Hit(at + i / 4, 0.25, m, True, "!" if i == 0 else "" if i % 2 == 0 else ","))
    ham.sort(key=lambda h: h.at)
    y = band.acid(n, ham, s.curve([(4, 3), (12, 8), (24, 5), (32, 10)]), 2.4, 0.05, 1.6, 2.0, 0.25, 0.5)
    t.buf += np.stack([y, np.roll(y, 300) * 0.85], 1)
    t = s.track("tension", "air", -31, stage=0.12, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((4, 2), (12, 4), (24, 2), (32, 2), (38, 4)):
        t.add(E.riser(d, 300, 6000, b), b * 4 - d)

    # ---- battle: the wall, and the tune on top
    s.bus("battle", "drums", drive=2.4, mix=0.5)
    more = s.curve([(0, -0.5), (12, -0.5), (12.1, 0), (20, 0), (24, 1), (32, 1), (32.1, -2.5), (36, -2.5), (38, 1), (39.9, 1)])
    t = s.track("battle", "wall", -21.6, fx="hp:95 peak:165:-2.5:1.1 peak:2100:-1.5:0.8")
    band.players_(t, lambda tk: tk.play(riff_, 0.92, 3.2, 0.62, (0, 5)), [(-1, 131, "wall", 13, 0.6), (1, 132, "wall", 14, -0.6)], loose=0.9, chord=(0, 5, 12), drive=1.1)
    t.ride = more
    t = s.track("battle", "second pair", -24.5, fx="hp:120 peak:2100:-1:0.8")

    def second(tk):
        # The return has no holes left.
        tk.play(riff_, 0.85, 3.0, 0.62, (0, 5))
        for h in band.tab(" | ".join(["d . . d . . d . . . d . . d . . | . d . . d . . . d . . d . . . ."] * 4), 24, "B1"):
            tk.play([h], 0.8, 3.4, 0.55, (0, 12))
        tk.scrape(150, 2, 0.7, False)
        for b in (12, 16):
            tk.scrape(b * 4 - 1, 1, 0.5)
    band.players_(t, second, [(-0.85, 133, "knife", 16, -0.8), (0.85, 134, "knife", 17, 0.8)], loose=0.9, chord=(0, 5, 12, 17))
    t.ride = more
    t = s.track("battle", "hook", -23, stage=0.1, rm=0.06, width=0.8, fx="hp:200 lp:2700:2 peak:2000:-3:0.8")
    for i, (at, d, m, _) in enumerate(tune):
        t.add(band.sync(m, d * 0.96, seed=i, bend=-0.5) * 0.3, at)
    t = s.track("battle", "hook below", -26, stage=0.08, fx="hp:110 lp:2000:2")
    band.players_(t, lambda tk: band.sing(tk, [(a, d, m - 12, k) for a, d, m, k in tune], 0.85), [(0, 141, "lead", 18, 0.0)], dyn=0.15, loose=1.0)
    t = s.track("battle", "big kick", -22.5, fx="hp:32 peak:3200:3:0.8", bus="drums")
    beat(t, "kick big", "X......X......X.|X....X..X.......", span(1, 12) + span(39, 40), 0.95)
    beat(t, "kick big", "X.......o.X.....", span(13, 20), 0.95)
    beat(t, "kick big", "X...x...X...x...", span(21, 24) + span(37, 38), 1.0, gaps={23: 2})
    beat(t, "kick big", "X......X......X.|X....X..X.......", span(25, 32), 0.95)
    beat(t, "kick big", "X.........x.....", span(33, 36), 1.0)
    t = s.track("battle", "gated snare", -20.3, rm=0.05, fx="hp:120 peak:196:-5:1.2 peak:1300:3:0.7", bus="drums")
    beat(t, "cn snare gated", "....X.......X...", loud_, 1.0)
    beat(t, "cn snare machine", "....X.......X...", loud_, 0.75)
    beat(t, "cn snare gated", "........X.......", span(33, 36), 1.0)
    beat(t, "cn snare machine", "........X.......", span(33, 36), 0.85)
    beat(t, "cn snare machine", "............x.xx", [11, 19, 31], 0.8)
    beat(t, "cn snare machine", "........xxxxxxxx", [39], 0.75)
    t.ride = s.curve([(0, 0.5), (24, 0.5), (24.1, 1.2), (32, 1.2), (32.1, 4), (36, 4), (36.1, 1)])
    t = s.track("battle", "toms", -25, rm=0.04, fx="hp:42", bus="drums")
    beat(t, "tom 18", "..........X..x..", span(13, 20), 0.8, -0.35, 1.12)
    beat(t, "tom 22", "............x.xx", [11, 31, 39], 0.95, 0.3, 1.1)
    beat(t, "tom 22", "X.....x.X...x...", span(21, 23) + span(33, 36), 0.85, 0.2, 1.05)
    beat(t, "tom 22", "X......X......X.|.....X......X...", span(37, 38), 0.9, -0.2, 1.05)
    t = s.track("battle", "trash", -25.5, stage=0.08, fx="hp:450 peak:2200:-4:0.6 shelf:7000:2.5")
    beat(t, "china", "x...............", [0, 4, 12, 20, 24, 32, 36, 38], 0.95, 0.3)
    beat(t, "china", "x...............", [8, 16, 28, 34], 0.75, -0.35)
    beat(t, "hat loose", "x...x...x...x...", span(1, 12) + span(33, 36), 0.65, 0.4, choke=0.10)
    beat(t, "trash", "x...x...x...x...", span(13, 20) + span(25, 32) + span(39, 40), 0.65, 0.4, choke=0.16)
    t = s.track("battle", "column beside the road", -24, stage=0.06, fx="hp:50 shelf:1800:4")
    beat(t, "drill left", "X.......X.......", ALL, 0.95, -0.3)
    beat(t, "drill right", "....X.......X...", ALL, 0.95, 0.3)
    t.ride = s.curve([(0, -1), (19.9, -1), (20, 2.5), (24, 2.5), (24.1, -1), (32, -1), (35.9, -1), (36, 3.5), (38, 3.5), (38.1, -1)])
    t = s.track("battle", "stamp", -25, rm=0.12, stage=0.12, fx="hp:60 peak:2500:-3:0.7")
    beat(t, "forge", "....X.......X...", span(21, 24) + span(37, 38), 0.95, -0.1, 0.8, gaps={23: 2})
    beat(t, "clank", "X...............", span(13, 20), 0.8, -0.3, 0.8)
    beat(t, "rail", "x...............", [12, 20, 36, 38], 0.9, 0.2)
    t = s.track("battle", "stabs", -26, rm=0.04, fx="hp:200 lp:3800:1")
    for h in band.only(riff_, (3, 4), (11, 12), (13, 20), (31, 32)):
        if not h.mute:
            t.add(band.stab(h.root + (12 if h.root < 47 else 0), 0.24, (0, 5, 12), 2100, 7, 0.12) * 0.5, h.at)
    for b, m in ((20, 38), (32, 38), (33, 35), (34, 43), (35, 45), (36, 38)):
        t.add(band.stab(m, 0.6, (0, 5, 12, 17), 2000, 9) * 0.7, b * 4)
    t = s.track("battle", "drops", -25.5, fx="hp:28 lp:120", bus="drums")
    for b in (0, 12, 20, 24, 32, 36, 38):
        P.drum("sub").play(t, b * 4, 1.0)
    t = s.track("battle", "air", -30, stage=0.1, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((4, 1), (12, 2), (24, 2), (32, 2), (38, 2), (40, 1)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), b * 4 - d, 1.0)
    return s


# --------------------------------------------------------------------------

def ashfall():
    s = Song(40, "Ashfall Front")
    A = "Dm*4 Bb*2 Gm*2 Dm*2 F*2 C*2 Dm*2"
    B = "Bb*2 C*2 Gm*2 Dm*2 Bb C Dm F Gm*2 A5*2"
    C = "Dm*4 Bb*2 C*2"
    p = chords(" ".join((A, B, C)))

    t = s.track("calm", "burnt drone", -24, hall=0.3, vast=0.15, fx="hp:40 lp:2200")
    for b in range(0, 40, 4):
        for m, g in ((38, 1.0), (45, 0.6), (50, 0.4)):
            t.add(E.pad(m, 16, cut=420, voices=5, spread=14, a=2.5, r=3, res=0.9, move=0.6, seed=b) * g, b * 4)
    t = s.track("calm", "metal air", -30, vast=0.6, pan=0.25, fx="hp:300 lp:6000")
    from players import samples, I
    bow = [np.load(samples.CACHE + "/" + q["file"]) for q in samples.index(I + "Brake Drum") if "Bowed" in q["name"]]
    for i, b in enumerate((1, 9, 14, 22, 27, 34)):
        t.hit(bow[i % 2], b * 4 + 1.0, 1.0 / np.abs(bow[i % 2]).max(), 0.5 if i % 3 else 0.75, pan=0.5 * (-1) ** i)
    t = s.track("calm", "strings bed", -26.5, hall=0.4, fx="hp:100 shelf:4000:-3")
    hold(t, "cellos", p, 43, 57, 2, 0.35)
    hold(t, "violas", p, 53, 67, 2, 0.3, bars=[b for b in ALL if b >= 8])
    tuneA = ("r:4 | A3:2.67 G3:1.33 | F3:2 E3:1 D3:1 | D3:4 | D4:2.67 C4:.67 Bb3:.66 | F3:4 | G3:1.33 A3:1.33 Bb3:1.34 | Bb3:2 G3:2 |"
             "F3:2.67 G3:1.33 | A3:4 | C4:2.67 A3:1.33 | F3:4 | E3:1.33 F3:1.33 G3:1.34 | C4:2.67 Bb3:1.33 | A3:2 F3:1 E3:1 | D3:4")
    tuneB = ("D4:2.67 Eb4:1.33 | D4:2 Bb3:2 | C4:1.33 D4:1.33 E4:1.34 | G4:4 | F4:2.67 D4:1.33 | Bb3:2 D4:2 | A3:2.67 G3:.67 F3:.66 | A3:4 |"
             "D4:1.33 F4:1.33 Bb4:1.34 | G4:2.67 E4:1.33 | F4:2.67 E4:.67 D4:.66 | C4:4 | Bb3:1.33 D4:1.33 G4:1.34 | F4:2 D4:2 | E4:4 | A3:4")
    t = s.track("calm", "cello alone", -22, pan=-0.08, hall=0.35, stage=0.25, fx="hp:70 shelf:5000:-1")
    line(t, "cellos", tuneA, 0, 0.5, loose=0.012)
    line(t, "cellos", tuneB, 16, 0.55, loose=0.012)
    t = s.track("calm", "plucks", -26, pan=0.3, stage=0.3, hall=0.2, fx="hp:120 lp:6500")
    figure(t, "strumstick", p, "0 . . 2 . 1 . . 3 . . .|. . 2 . . . 1 . . . 0 .", 50, v=0.45, length=3)
    t = s.track("calm", "frame drum", -28, stage=0.4, fx="hp:45")
    beat(t, "frame drum", "x.........o.", ALL, 0.5)

    t = s.track("tension", "frame drums", -20.5, stage=0.25, rm=0.15, fx="hp:50 peak:300:-2", sat=4)
    beat(t, "frame drum", "X..o.oX..x.o|X..o.oX.xx.x", ALL, 0.8, -0.1)
    beat(t, "frame muted", "..o..x..o.xo|.oo..x.oo.xx", ALL, 0.55, 0.2)
    t = s.track("tension", "cajon", -23, stage=0.12, rm=0.25, pan=0.25, fx="hp:60", sat=4)
    beat(t, "cajon low", "x.....o..o..", ALL, 0.7)
    beat(t, "cajon slap", "...x..-..x.-|...x.--..x-o", ALL, 0.6)
    t = s.track("tension", "shaker", -30, stage=0.15, pan=-0.35, fx="hp:3000")
    beat(t, "shaker down", "x.-x.-x.-x.-", ALL, 0.7)
    beat(t, "shaker up", ".o..o..o..o.", ALL, 0.6)
    t = s.track("tension", "scrap", -29, stage=0.4, pan=0.4, fx="hp:500 lp:7000")
    beat(t, "brake drum", "..........o.|....o.....o-", ALL, 0.5, 0, 0.75)
    t = s.track("tension", "low riff", -21, stage=0.1, fx="hp:36 lp:2400")
    bassline(t, seq_(cut=300, amt=2.6, dec=0.16, res=1.2, sub=0.6, drive=2.6), p, "X=.x.xX=.x.^|X=.x.xX=xx.x", 38, v=0.85, length=0.9)
    t = s.track("tension", "strum", -23.5, pan=-0.3, stage=0.25, fx="hp:130")
    figure(t, "strumstick", p, "0! . 2 1 . 2 0! . 2 3 . 2", 50, v=0.6, length=1.2)
    t = s.track("tension", "cello riff", -23, stage=0.25, pan=0.1, fx="hp:60")
    figure(t, "cellos spic", p, "0! . 0 1 . 0 2! . 1 0 . 1", 43, [b for b in ALL if b >= 8], 0.7, 0.8)
    t = s.track("tension", "trembling", -27, hall=0.35, pan=-0.2, fx="hp:200")
    hold(t, "violins trem", p, 62, 77, 2, 0.4, bars=span(17, 32), most=2)

    sub, ens = kit(s)
    body = span(1, 16) + span(19, 40)
    beat(sub, "sub", "X.....X.....|X.....X..x..", body, 0.9)
    beat(ens, "ensemble", "X..x.xX..x.x|X..x.xX.xx.x", body, 0.85, spread=0.2)
    beat(ens, "ensemble sticks", "..o..xo.o.xo|.oo.oxo.ooxx", body, 0.65, spread=0.4)
    t = s.track("battle", "clap and slap", -21.5, stage=0.2, rm=0.3, fx="hp:180", sat=6)
    beat(t, "claps", "...X.....X..|...X.....X.x", body, 0.8)
    beat(t, "cajon slap", "...X.....X..", body, 0.9)
    t = s.track("battle", "scrap yard", -24, stage=0.35, rm=0.15, fx="hp:350 lp:8000 peak:1050:-3:2", sat=6)
    beat(t, "brake drum", "x....x..x...|x..x....x.x.", body, 0.75, 0.4, 0.7)
    beat(t, "anvil", "......x.....", span(2, 40, 2), 0.6, -0.4, 0.6)
    beat(t, "brake ring", "X...........", span(1, 40, 8), 0.8, 0, 0.55)
    t = s.track("battle", "frame drums hard", -21.5, stage=0.25, rm=0.2, fx="hp:60 shelf:2500:4", sat=7)
    beat(t, "frame drum", "X.xx.xX.xx.x|X.xx.xXxxxxx", body, 0.95, 0.15)
    t = s.track("battle", "dirt bass", -19.5, stage=0.08, fx="hp:38 lp:3800")
    bassline(t, seq_(cut=700, amt=2.4, dec=0.2, res=1.5, sub=0.8, drive=4.5), p, "X=.x.xX=.x.^|X=.xx.X=xx.x", 38, v=0.9, length=0.95)
    t.buf = E.dirt(t.buf, 3.0, 3200)
    t = s.track("battle", "low strings riff", -20.5, stage=0.25, pan=0.1, fx="hp:60 peak:2000:2")
    figure(t, "cellos spic", p, "0! 0 1 0! 0 2 1! 0 1 2! 1 0", 43, v=0.85, length=0.85)
    figure(t, "violas spic", p, "0! 0 1 0! 0 2 1! 0 1 2! 1 0", 55, v=0.85, length=0.85)
    bassline(t, "bass spic", p, "X..x..X..x..", 28, v=0.9)
    t = s.track("battle", "tune", -19.5, stage=0.3, hall=0.15, pan=-0.1, fx="hp:160 peak:2600:2")
    line(t, "violas", tuneA, 0, 0.85, up=12)
    line(t, "violins", tuneB, 16, 0.85, up=12)
    line(t, "violas", tuneB, 16, 0.85)
    line(t, "violins", "A4:2.67 G4:1.33 | F4:2 E4:1 D4:1 | A4:4 | D5:4 | D5:2.67 C5:.67 Bb4:.66 | F5:4 | E5:2.67 D5:1.33 | C5:4", 32, 0.85)
    line(t, "violas", "A3:2.67 G3:1.33 | F3:2 E3:1 D3:1 | A3:4 | D4:4 | D4:2.67 C4:.67 Bb3:.66 | F4:4 | E4:2.67 D4:1.33 | C4:4", 32, 0.85)
    t = s.track("battle", "horns and trombones", -22, stage=0.35, pan=0.15, fx="hp:70 peak:1800:2")
    figure(t, "horns", p, "1! . . . . . 2! . . . . .|1! . . . . . 0! . . 1 . .", 50, v=0.8, length=2.8)
    figure(t, "trombones stac", p, "0! . . 0 . 0 0! . . 0 . .", 45, v=0.85)
    t = s.track("battle", "crashes", -29, stage=0.3, fx="hp:350")
    beat(t, "crash", "x...........", [0, 8, 16, 24, 32], 0.7)
    for b in (16, 32, 40):
        rise(t, b, "2s", 0.6)
    return s


# --------------------------------------------------------------------------

DRUMS.update({
    "uk kick": lambda: P.Stack(("uk kick dry", 1.0, 1.0), heavy=0.8),
    "uk kick dry": lambda: P.Made(*band.kicks(55, 0.10, 2.2, 2.0, 190, real=0.85, long=0.24)),
    # Wood and wire in a dead room.
    "uk snare": lambda: P.Made(*band.snares(1.06, 205, 1.25, 0.08, 0.09, 1.9, rattle=0.45, seed=31)),
    "uk snare big": lambda: P.Made(*band.snares(0.95, 188, 1.2, 0.26, 0.13, 2.3, rattle=0.55, seed=32)),
    "engine": lambda: P.Made(*[band.knock(68 + 3 * i, i) for i in range(4)]),
})


def uk():
    """Three, three and two, and it will not be moved: the guitars hammer
    one figure, D D E, D D G, D D E, C C A, whatever the bass walks to
    beneath them. Dry, close and in the middle of the ear; the sixth of the
    dorian mode is in the tune and in the bass. The tune goes in threes and
    two as well, at half the speed. A rope drum plays beside the kit.

      1-8    the riff                       23-26  one guitar, then the other
      9-12   single strings, crawling       27-30  both, climbing
      13-20  the tune, the bass walks       31-34  half time, organ far behind
      21-22  rope drum and boots alone      35     boots alone
                                            36-40  the tune again, a turn"""
    s = Song(40, "United Kingdom")
    s.top = {"calm": 0.4, "tension": 0.5, "battle": 0.55}
    n = s.n
    A1, A2 = "D . d D . d E = D . d D . d G =", "D . d D . d E = C . c C . c A ="
    A = A1 + " | " + A2
    turn = "A^ = . G = . E = F = . E . c C ="
    C1, C2 = "D' . d' B' . b' C' . c' A' . a' B' . G' =", "A' . a' C' . c' B' . b' D' . d' C' . E' ="
    C3 = "A' . a' C' . c' B' . b' D' . d' E' = G' ="
    CLIMB = "E . e E . e G = E . e E . e A^ = | E . e E . e G = D . d D . d B^ = | F . f F . f A^ = F . f F . f C^ = | G . g G . g A^ = G . g A^ . a^ B^ ="
    HALF = "D~ = = = = = = = = = = = . d d d | G~ = = = = = = = = = = = . g g g | C~ = = = = = = = = = = = . c c c | A~ = = = = = = = = = = = . . . ."
    rest = "." + " ." * 15
    off = " ." * 8
    hit = "D = ." + " ." * 13
    one, two = "D . d D . d E =", "D . d D . d G ="
    left = " | ".join([one + off, two + off, one + off, one + off])
    right = " | ".join([rest, rest, (off + " " + two).strip(), (off + " C . c C . c A =").strip()])
    head = " | ".join([A, A, A, A1, turn, C1, C2, C1, C3, A, A, A, A, hit, rest])
    tail = " | ".join([CLIMB, HALF, rest, "D . d D . d E = D . d D . d G =", A2, A, turn])
    L, R = (band.tab(" | ".join([head, q, tail]), low="A1") for q in (left, right))
    low = band.tab(" | ".join([A, A, A, A1, turn.replace("^", ""), C1, C2, C1, C3, A, "F . f F . f E = C . c C . c G =", A2,
                               "B_ . b_ B_ . b_ B_ = B_ . b_ B_ . b_ B_ =", "C . c C . c C = C . c C . c C =",
                               "G . g G . g G = G . g G . g G =", "A . a A . a A = A . a A . a A =", hit, rest, rest, rest, A, CLIMB.replace("^", ""), HALF, rest,
                               A1, "C . c C . c C = C . c C . c C =", "G . g G . g G = G . g G . g G =", "A . a A . a A = A . a A . a A =", turn.replace("^", "")]), low="C1")
    P1 = "A4:1.5 B4:1.5 G4:1 | A4:3~ E4:1 | F4:1.5 G4:1.5 E4:1 | D4:3~ r:1"
    P2 = "A4:1.5 B4:1.5 G4:1 | A4:2 C5:2 | D5:1.5 B4:1.5 G4:1 | A4:3~ r:1"
    under1 = "F4:1.5 G4:1.5 E4:1 | F4:3~ C4:1 | D4:1.5 E4:1.5 C4:1 | A3:3~ r:1"
    under2 = "D4:1.5 G4:1.5 E4:1 | E4:2 A4:2 | B4:1.5 G4:1.5 D4:1 | E4:3~ r:1"
    wide = band.melody("A4:3~ B4:1 | D5:3~ B4:1 | C5:2 G4:2 | A4:4~", 30)
    tune = band.melody(P1 + " | " + P2, 12) + wide + band.melody(P2, 35)
    second = band.melody(under1 + " | " + under2, 12) + band.melody("F4:3~ G4:1 | B4:3~ G4:1 | G4:2 E4:2 | E4:4~", 30) + band.melody(under2, 35)
    p = chords("Dm*8 Dm*4 Dm*2 F Dm G C G Am Dm*10 Dm G C Am Dm Dm C G Am Dm")

    def lay(t, x, at, g=1.0):
        """`x` ends up with its loudest 50 ms at `g`."""
        q = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
        t.add((x / q * 0.1 * g).astype(np.float32), at)

    # The rope drum, thirty-seconds to a bar.
    h1, h2, h3, h4 = "X.-.o.X.-.o.X.-.", "X.-.o.X.--..X-o-", "X.--x.--X.--x.--", "x---x---X-o-X-X-"

    # ---- calm: an engine that limps in threes and two, the bass over it
    t = s.track("calm", "engine", -24.5, rm=0.05, stage=0.05, fx="hp:36 lp:5000:1 peak:2400:-3:0.7")
    beat(t, "engine", "X..x..o.X..x..o.|X..x..o.X..x..oo", ALL, 0.8)
    t.ride = s.curve([(0, 0), (12, -2), (20, 3), (26, 0), (34, 3), (35, 0)])
    t = s.track("calm", "bass, softly", -22.5, fx="hp:32:3 lp:1600:2")
    soft = [band.Hit(h.at, min(h.dur, 0.5), h.root, True, h.marks.replace("~", "")) for h in low if not h.mute]
    soft += band.tab("D . . D . . D = . . . . . . . . | D . . D . . D = . . . . . . . . | D . . D . . E = . . . . . . . . | D . . D . . G = . . . . . . . .", 21, "C1")
    soft += band.tab("D . . D . . D = D . . D . . E = | G . . G . . G = G . . G . . B = | C . . C . . C = C . . C . . G = | A . . A . . A = . . . . . . . .", 30, "C1")
    soft = sorted([h for h in soft if not (120 <= h.at < 136 and h.dur > 0.5)], key=lambda h: h.at)
    band.bassist(t, soft, 211, 0.80, v=0.7, mute=1.2, length=1.3, drive=0.35)
    t = s.track("calm", "column far off", -28, stage=0.3, hall=0.15, fx="hp:50")
    beat(t, "boots far", "x...x...x...x...", ALL, 0.85)
    t.ride = s.curve([(0, -4), (12, 0), (20, 4), (22, 0), (30, -2), (34, 4), (35, -2)])
    t = s.track("calm", "rope drum far off", -31, stage=0.35, hall=0.1, pan=0.25, fx="hp:140 lp:4200:1")
    beat(t, "field drum", f"{h1}{h1}|{h1}{h2}", span(1, 8) + span(13, 22) + span(27, 30) + span(36, 40), 0.5)
    beat(t, "field drum", "X.....X.....X...................", span(23, 26) + span(31, 34), 0.5)
    t = s.track("calm", "guitar through a wall", -25, stage=0.15, hall=0.1, pan=-0.15, width=1.3, fx="hp:230 lp:1800:2 peak:800:3:0.8")

    def figure_(tk):
        for h in band.only(L, (3, 12), (23, 30)):
            tk.string(h.root + 12, h.at, 0.2 if h.mute else min(h.dur, 0.5), 0.35 if h.mute else 0.6, 2.4 if h.mute else 0.8, s=1)
        band.sing(tk, [q for q in tune if q[0] < 144], 0.55)
    band.players_(t, figure_, [(0, 271, "clean", 21, 0.0)], drive=1.2, dyn=0.2, noise=-55, loose=3.0)
    band.echo(t, 0.75, 0.38, 4, 1500)
    t = s.track("calm", "organ far off", -31, hall=0.4, fx="hp:90 lp:1100:2")
    hold(t, "organ", p, 50, 64, 2, 0.5, bars=span(9, 20) + span(31, 34) + span(37, 39), most=4)
    t = s.track("calm", "yard", -31.5, width=1.3, hall=0.1, fx="hp:45 lp:5000:1")
    t.buf += E.bed(n, 110, 2200, 24, 4.0) * 0.6
    t = s.track("calm", "steel and steam", -30, hall=0.35, stage=0.25, width=1.2, fx="hp:140 lp:5500:1 peak:2200:-3:0.7")
    for b, k, q in ((2, "rail", .4), (5, "clank", -.5), (8, "rail", -.3), (11, "clank", .5), (15, "rail", .4), (18, "clank", -.4), (20, "rail", 0), (24, "clank", .4), (27, "rail", -.4), (32, "clank", -.4), (34, "rail", .2), (38, "clank", .5)):
        P.drum(k).play(t, b * 4 + (1.5 if b % 2 else 2.75), 0.5, q, 0.8)
    for i, b in enumerate(range(1, 40, 4)):
        lay(t, band.hydraulic(0.9 + 0.2 * (i % 3), i, i % 2), b * 4 + (0 if i % 2 else 2), 0.45)
    t = s.track("calm", "swells", -31, hall=0.3, fx="hp:200 lp:5000:1")
    for b, d in ((12, 4), (20, 2), (30, 4), (35, 2)):
        lay(t, band.backwards(P.drum("china").xs[2], d), b * 4 - d, 0.8)

    # ---- tension: rope drum, dry kit, the riff under the palm
    body = span(1, 20) + span(27, 30) + span(36, 40)
    t = s.track("tension", "kick", -22, fx="hp:34 peak:3600:3:0.8", bus="drums")
    beat(t, "uk kick", "X..x..X.X..x..X.|X..x..X.X..x..Xx", span(1, 8) + span(13, 20), 0.95)
    beat(t, "uk kick", "X..X..X..X..X.X.", span(9, 12), 0.95)
    beat(t, "uk kick", "X.......X.......", span(21, 26) + [34], 0.95, gaps={21: 3, 34: 3})
    beat(t, "uk kick", "X..x..X.X..x..X.", span(27, 30), 0.95)
    beat(t, "uk kick", "X.....x...x.....", span(31, 34), 1.0)
    beat(t, "uk kick", "X.xx.xX.X.xx.xX.", span(36, 39), 0.92)
    beat(t, "uk kick", "X..X..X.X..X....", [39], 1.0)
    t = s.track("tension", "snare", -23, pan=-0.05, fx="hp:130 peak:207:-5:1.2 peak:1500:2.5:0.7", bus="drums")
    beat(t, "uk snare", "....X.......X...", span(1, 20) + span(27, 28) + span(36, 40), 0.95)
    beat(t, "uk snare", "....X...X...X.X.", span(29, 30), 0.9)
    beat(t, "uk snare", "........X.......", span(31, 34), 1.0)
    beat(t, "uk snare", ".-....-..-....-.", span(1, 20), 0.6)
    t = s.track("tension", "rope drum", -24.5, stage=0.05, rm=0.05, pan=0.18, fx="hp:110 peak:420:2:0.9 shelf:3000:3", sat=4)
    beat(t, "field drum", f"{h1}{h1}|{h1}{h2}|{h1}{h1}|{h1}{h3}", span(1, 8), 0.62)
    beat(t, "field drum", f"{h1}{h1}|{h1}{h2}", span(13, 20) + span(36, 39), 0.62)
    beat(t, "field drum", f"{h1}{h2}|{h3}{h4}", span(21, 22), 0.92)
    beat(t, "field drum", f"................{h2}|................{h4}", span(23, 24), 0.9)
    beat(t, "field drum", "X.....X.....X...X.....X.....X...", span(25, 26), 0.7)
    beat(t, "field drum", f"{h1}{h2}|{h1}{h2}|{h3}{h3}|{h3}{h4}", span(27, 30), 0.8)
    beat(t, "field drum", f"{h1}{h2}", span(35, 35), 0.95)
    beat(t, "field drum", f"{h3}{h4}", [39], 0.9)
    t.ride = s.curve([(0, 0), (19.9, 0), (20, 3.5), (24, 3), (24.1, 0), (30, 1), (34, 1), (34.1, 3.5), (35, 3.5), (35.1, 0)])
    t = s.track("tension", "hats", -30.5, pan=0.3, fx="hp:3000 shelf:9000:-2")
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", span(1, 8) + span(13, 20) + span(27, 30), 0.8)
    beat(t, "hat tight", "x..x..x..x..x.x.", span(9, 12), 0.8)
    beat(t, "hat loose", "x...x...x...x...", span(31, 34) + span(36, 40), 0.7, choke=0.16)
    t = s.track("tension", "column", -26, stage=0.08, fx="hp:55 shelf:1800:3")
    beat(t, "boots left", "X.......X.......", ALL, 0.95, -0.15)
    beat(t, "boots right", "....X.......X...", ALL, 0.95, 0.15)
    t.ride = s.curve([(0, -1), (19.9, -1), (20, 4), (22, 4), (26, 2), (26.1, -1), (30, 0), (33.9, 0), (34, 5), (35, 5), (35.1, -1)])
    t = s.track("tension", "bass guitar", -20.8, fx="hp:30:3 peak:900:2:0.8", bus="low")
    band.bassist(t, low, 212, 0.66, mute=1.2, length=0.9, drive=1.1)
    s.bus("tension", "low", drive=0, press=0.2, duck=6.5)
    t = s.track("tension", "chugs", -22, fx="hp:105 peak:180:-2:1 peak:900:2.5:0.8 peak:2400:-1.5:0.8")
    for side, hits, seed, cab in ((-0.92, L, 221, 22), (0.92, R, 222, 23)):
        under = [band.Hit(h.at, min(h.dur, 0.5), h.root - (12 if h.root > 46 else 0), True, h.marks.replace("~", "") + ("" if h.mute else "!")) for h in hits]
        band.players_(t, lambda tk: tk.play(under, 0.8, 2.5, 0.66), [(side, seed, "knife", cab, side)], drive=0.75, dyn=0.55, loose=2.8)
    t = s.track("tension", "low toms", -26, rm=0.06, fx="hp:45", bus="drums")
    beat(t, "tom 22", "........x..x..xx", [11, 19], 0.9)
    beat(t, "tom 22", "x..x..x.x..x..x.", span(27, 30), 0.7, 0.2)
    beat(t, "tom 22", "x.....x.........", span(31, 34), 0.8)
    t = s.track("tension", "steelwork", -28.5, stage=0.15, rm=0.08, fx="hp:90 peak:2400:-3:0.7")
    beat(t, "clank", "....x.......x...", span(21, 26) + [34], 0.8, -0.2, 0.85)
    beat(t, "engine", "X..x..X.X..x..X.", span(21, 26) + span(35, 35), 0.9)
    beat(t, "rail", "x...............", [8, 12, 20, 30, 35], 0.8, 0.2)
    t = s.track("tension", "air", -31, stage=0.12, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((12, 4), (20, 2), (30, 4), (35, 1.5)):
        t.add(E.riser(d, 300, 5000, b), b * 4 - d)

    # ---- battle: the knife over the wall
    s.bus("battle", "drums", drive=2.2, mix=0.45)
    more = s.curve([(0, -0.5), (12, -0.5), (12.1, 0), (22, 0), (26, 0), (26.1, 0.8), (30, 0.8), (30.1, -1), (34, -1), (34.1, 1.2), (39.9, 1.2)])
    t = s.track("battle", "knife", -20.8, fx="hp:100 peak:170:-2:1.1 peak:950:3:0.8 peak:3000:-1:0.8")
    for side, hits, seed, cab in ((-1, L, 231, 24), (1, R, 232, 25)):
        band.players_(t, lambda tk: tk.play(hits, 0.92, 2.6, 0.7), [(side, seed, "knife", cab, 1.2 * side)], drive=0.85, dyn=0.55, loose=2.8)
    t.ride = more
    t = s.track("battle", "wall", -24.8, fx="hp:85 peak:165:-2:1.1 peak:2100:-1.5:0.8")
    for side, hits, seed, cab in ((-0.8, L, 233, 26), (0.8, R, 234, 27)):
        band.players_(t, lambda tk: tk.play(band.only(hits, (1, 20), (25, 40)), 0.88, 2.5), [(side, seed, "wall", cab, -1.5 * side)], loose=2.8)
    t.ride = more
    t = s.track("battle", "noise", -27.5, fx="hp:200 peak:2100:-2:0.8")

    def noise_(tk):
        for b in (12, 26):
            tk.scrape(b * 4 - 1.5, 1.5, 0.7, tk.push > 0)
        tk.scrape(136, 4, 0.8, False)
        for b in (20, 21, 34):
            for q in (0, 0.75, 1.5):
                tk.dead(b * 4 + 2 + q, 0.4)
        # A last word at the top of the climb.
        tk.string(74 if tk.push > 0 else 71, 119, 1, 0.8, 0.0, [(0, 0), (0.5, 0), (1, -2)], 6)
    band.players_(t, noise_, [(-0.7, 235, "knife", 28, -1.0), (0.7, 236, "knife", 29, 1.0)])
    t = s.track("battle", "tune", -22.6, stage=0.05, rm=0.05, fx="hp:230 lp:3000:2 peak:1800:-2:0.8")
    band.players_(t, lambda tk: band.sing(tk, tune, 0.88), [(-0.3, 241, "lead", 30, 0.0)], dyn=0.15, loose=2.5)
    t = s.track("battle", "second voice", -25.6, stage=0.05, rm=0.05, fx="hp:210 lp:2800:2 peak:1800:-2:0.8")
    band.players_(t, lambda tk: band.sing(tk, second, 0.85), [(0.4, 242, "lead", 31, 2.0)], dyn=0.15, loose=2.5)
    t = s.track("battle", "big kick", -23, fx="hp:32 peak:3200:3:0.8", bus="drums")
    beat(t, "kick big", "X.....X.X.....X.", span(1, 8) + span(13, 20) + span(27, 30) + span(36, 39), 0.95)
    beat(t, "kick big", "X.....X.....X...", span(9, 12), 0.95)
    beat(t, "kick big", "X...x...X...x...", span(21, 26) + [34], 1.0, gaps={21: 3, 34: 3})
    beat(t, "kick big", "X.....x...x.....", span(31, 34), 1.0)
    beat(t, "kick big", "X..X..X.X..X....", [39], 1.0)
    t = s.track("battle", "big snare", -18.4, rm=0.03, fx="hp:120 peak:190:-4.5:1.2 peak:1300:2.5:0.7", bus="drums")
    beat(t, "uk snare big", "....X.......X...", span(1, 20) + span(27, 28) + span(36, 39), 1.0)
    beat(t, "uk snare big", "....X...X...X.X.", span(29, 30), 0.95)
    beat(t, "uk snare big", "........X.......", span(31, 34), 1.0)
    beat(t, "uk snare big", "....X.......XxXX", [39], 0.95)
    t.ride = s.curve([(0, 0), (30, 0.5), (30.1, 2), (34, 2), (34.1, 0.7), (39.9, 0.7)])
    t = s.track("battle", "rope drum beside it", -24.5, rm=0.05, pan=0.3, fx="hp:120 peak:420:2:0.9 shelf:3000:3", sat=5)
    beat(t, "field drum", "X.....X.....X...X.....X.....X...", body, 0.85)
    beat(t, "field drum", f"{h1}{h2}|{h3}{h4}", span(21, 22), 0.95, step=0.94)
    beat(t, "field drum", f"{h1}{h2}", [34], 0.95, step=0.94)
    t.ride = s.curve([(0, 0), (19.9, 0), (20, 3), (22, 3), (22.1, 0), (33.9, 0), (34, 3), (35, 3), (35.1, 0)])
    t = s.track("battle", "toms", -24, rm=0.05, fx="hp:42", bus="drums")
    beat(t, "tom 18", "x..x..x..x..x.x.", span(9, 12), 0.7, -0.3)
    beat(t, "tom 22", "........X..X..XX", [11, 19], 0.95, 0.3)
    beat(t, "tom 22", "X..x..X.X..x..X.", span(21, 22) + span(29, 30) + [34], 0.85, 0.25, gaps={21: 3, 34: 3})
    beat(t, "tom 18", "..xx.xx...xx.xx.", span(29, 30), 0.65, -0.3)
    beat(t, "tom 22", "X.....x...x.....", span(31, 34), 0.8, 0.2)
    t = s.track("battle", "cymbals", -26.5, stage=0.06, fx="hp:450 peak:2200:-4:0.6 shelf:7000:1")
    beat(t, "china", "x...............", [0, 12, 26, 30, 35], 0.95, 0.3)
    beat(t, "china", "x...............", [8, 16, 28, 31, 32, 33, 37], 0.75, -0.35)
    beat(t, "hat loose", "x...x...x...x...", span(1, 8) + span(27, 30), 0.7, 0.35, choke=0.2)
    beat(t, "trash", "x...x...x...x...", span(13, 20) + span(36, 39), 0.65, 0.4, choke=0.25)
    beat(t, "trash", "x..x..x..x..x.x.", span(9, 12), 0.6, 0.4, choke=0.12)
    t = s.track("battle", "column beside the road", -24.5, stage=0.06, fx="hp:50 shelf:1800:4")
    beat(t, "boots left", "X.......X.......", ALL, 0.95, -0.3)
    beat(t, "boots right", "....X.......X...", ALL, 0.95, 0.3)
    t.ride = s.curve([(0, -3), (19.9, -3), (20, 2.5), (22, 2.5), (22.1, 0.5), (26, 0.5), (26.1, -3), (30, -2), (33.9, -2), (34, 3.5), (35, 3.5), (35.1, -3)])
    t = s.track("battle", "forge", -26.5, rm=0.1, stage=0.08, fx="hp:90 peak:2500:-3:0.7")
    beat(t, "forge", "....X.......X...", span(21, 26) + [34], 0.9, -0.15, 0.9)
    beat(t, "clank", "x.....x.....x...", span(9, 12), 0.7, -0.3)
    beat(t, "rail", "x...............", [0, 20, 35], 0.9)
    t = s.track("battle", "organ far behind", -28.5, hall=0.25, stage=0.1, fx="hp:90 lp:2400:2 peak:1500:-2:0.8")
    hold(t, "organ", p, 50, 69, 3, 0.8, bars=span(13, 20) + span(31, 34) + span(36, 39), most=1)
    t = s.track("battle", "drops", -25.5, fx="hp:28 lp:120", bus="drums")
    for b in (0, 12, 20, 26, 30, 35):
        P.drum("sub").play(t, b * 4, 1.0)
    t = s.track("battle", "air", -30, stage=0.1, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((12, 2), (26, 2), (30, 2), (35, 1), (40, 1)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), b * 4 - d, 1.0)
    return s


# --------------------------------------------------------------------------

def russia():
    s = Song(40, "Russia")
    A = "Dm*2 Dm/C*2 Bb*2 Gm A Dm*2 F C Gm Bb Asus A"
    B = "Bb*2 F*2 C*2 Gm*2 Dm/F Gm Dm/A Bb Eb*2 Asus A"
    C = "Dm*2 Gm/D*2 Bb/D*2 Asus A"
    p = chords(" ".join((A, B, C)))
    # The bottom holds its breath before the big downbeats: {bar: beat}.
    gaps = {7: 3.25, 15: 2.5, 23: 3.25, 31: 2.5, 39: 3.25}

    # calm: a dark floor under the voices
    t = s.track("calm", "floor", -27.5, fx="hp:28", bus="low")
    floor(t, p, 26, h2=0.5)
    t.ride = s.curve([(0, 0), (6, 1), (15, -2), (20, 0), (31, 1), (35, -1)])
    t = s.track("calm", "rumble", -36, vast=0.1)
    t.buf += E.bed(s.n, 38, 120, seed=5)
    t.ride = s.curve([(0, -3), (5, 2), (9, -3), (14, 3), (19, -4), (26, 2), (31, -2), (36, 3)])
    t = s.track("calm", "black pad", -27, hall=0.15, fx="hp:55 lp:900", bus="low")
    pads(t, p, 38, 50, 1, cut=230, voices=5, spread=9, a=1.8, r=2.2, res=0.7, move=0.5, oct_=0.35)
    t = s.track("calm", "far drum", -33, stage=0.3, vast=0.35, fx="hp:34 lp:900", bus="low")
    beat(t, "mega", "x.........-.....|................", ALL, 0.5)
    beat(t, "gong", "x...............", [0, 16, 32], 0.4)
    t = s.track("calm", "voices", -24.5, vast=0.28, hall=0.3, fx="hp:110 lp:7000")
    pads(t, p, 50, 65, 3, synth=E.choir, vowel="oo", a=1.2, r=1.8)
    t.ride = s.curve([(0, -4), (8, 0), (16, 0), (24, 1), (32, -3)])
    t = s.track("calm", "low strings", -22.5, hall=0.3, fx="hp:45 shelf:4000:-2 low:140:2")
    hold(t, "cellos", p, 38, 53, 2, 0.45)
    bassline(t, "bass hard", p, "x===============", 26, v=0.62, att=0.2)
    tuneA = ("A3:4 | D4:2 C4:1 Bb3:1 | A3:3 G3:1 | F3:4 | D4:3 C4:1 | Bb3:2 F3:2 | G3:2 Bb3:2 | A3:4 |"
             "F4:3 E4:1 | D4:2 A3:2 | C4:3 A3:1 | G3:4 | Bb3:2 D4:2 | F4:2 E4:1 D4:1 | D4:4 | C#4:4")
    tuneB = ("D4:2 F4:2 | Bb4:4 | A4:3 G4:1 | F4:4 | E4:2 G4:2 | C5:3 Bb4:1 | Bb4:2 A4:1 G4:1 | D4:4 |"
             "A4:3 F4:1 | G4:2 Bb4:2 | A4:3 D4:1 | F4:4 | Eb4:2 G4:2 | Bb4:3 G4:1 | A4:4 | C#4:2 E4:2")
    t = s.track("calm", "tune", -21.5, hall=0.35, stage=0.2, pan=-0.05, fx="hp:70 shelf:5000:-1")
    line(t, "cellos", tuneA, 0, 0.5)
    line(t, "violas", tuneB, 16, 0.48)
    t = s.track("calm", "piano", -25.5, hall=0.5, vast=0.2, fx="hp:30 lp:5000")
    figure(t, "piano", p, "0 . . . . . . . 2 . . . . . . .|3 . . . . . . . . . . . 1 . . .", 50, v=0.4, length=8)
    bassline(t, "piano", p, "x===============", 26, v=0.55)
    t = s.track("calm", "winter air", -31, vast=0.5, fx="hp:700")
    line(t, "bowed vibes", "D6:8 A5:8 | G5:8 D6:8 | A5:4 Bb5:4 A5:4 Bb5:4 | G5:8 E6:8", 16, 0.4)
    line(t, "glasses", "D6:24 E6:8", 32, 0.4)

    # tension: long, short short, hole, short short into the next
    march = "0! . 0 0 . . 0 0 0! . 0 0 . . 0, 0"
    s.bus("tension", "low", drive=2.8, mix=0.6, tone=3800, duck=6, press=0.15)
    t = s.track("tension", "sub", -16.8, bus="low")
    riff(t, gone(E.sub), p, "0! = . 0 = . 0 = 0! = . 0 = . 0 =", 26, v=0.8, length=0.9, gaps=gaps)
    t = s.track("tension", "engine", -18.8, stage=0.06, fx="lp:4000", bus="low")
    riff(t, growl(cut=300, snap=1.6, yaw=0.3, rate=0.25, drive=2.6, rasp=0.4), p, march, 33, v=0.72, length=0.85, gaps=gaps)
    t.ride = s.curve([(0, -3), (8, -1), (15, 1), (16, -1), (31, 2), (32, -3), (39, 1)])
    t = s.track("tension", "low strings", -19.5, stage=0.25, fx="hp:60 peak:180:2:0.8", sat=3, bus="low")
    dig(t, p, "0! . 0 0 . . 0 0 0! . 0 0 . . 2 1|0! . 0 0 . . 0 0 0! . 0 0 . . 0 -1", 36, 0.85, gaps=gaps)
    t = s.track("tension", "piano low", -23, stage=0.2, fx="hp:32 lp:4500", bus="low")
    bassline(t, "piano", p, "X.......x.......", 26, v=0.85, length=1.5)
    bassline(t, "piano", p, "X.......x.......", 38, v=0.7, length=1.5)
    t = s.track("tension", "violas", -25, stage=0.3, pan=-0.2, fx="hp:130")
    figure(t, "violas spic", p, "0! . 1 0 . 1 2 . 0! . 1 0 . 1 2 1", 53, v=0.65, length=0.85)
    t = s.track("tension", "drums", -16.3, stage=0.25, rm=0.1, fx="hp:34", bus="drums")
    beat(t, "mega", "X...............|X.........o.....", ALL, 0.8, gaps=gaps)
    beat(t, "low tom", "....oo......o.-.|....oo......o-oo", ALL, 0.65, gaps=gaps)
    beat(t, "timp D", "x.......o.......", [b for b in ALL if p[b].bass == 2], 0.6)
    t = s.track("tension", "steel", -33, stage=0.35, rm=0.15, pan=0.2, fx="hp:220 lp:5000")
    beat(t, "forge", "............x...|................", span(9, 40), 0.55, gaps=gaps)
    t = s.track("tension", "bassoons", -27, stage=0.35, pan=0.25, fx="hp:60")
    figure(t, "bassoon stac", p, ". . 1 . . . 2 . . . 1 . . . 2 .", 45, [b for b in ALL if b >= 8], 0.6)
    t = s.track("tension", "trembling", -27.5, hall=0.35, pan=-0.3, fx="hp:180")
    hold(t, "violas trem", p, 60, 76, 2, 0.42, bars=span(17, 40))

    # battle: a riff of heavy steps and holes, answered by snare and steel
    step = ("0! = = . . . 0 0 0! = . . 2! = 1 =|0! = = . . . 0 0 0! = . -1 0! = . .|"
            "0! = = . . . 0 0 0! = . . 2! = 1 =|0! = = . . . 0 0 4! = 2 . 1! = -1 .")
    hang = "0! = = = = = = = = = = = = = = =|0! = = = 0! = = = 0! = . . . . . ."
    push = ("0! . 0 0 . 0 0 . 0! . 0 0 2! . 1 .|0! . 0 0 . 0 0 . 0! . 0 0 4! 2 1 -1|"
            "0! . 0 0 . 0 0 . 0! . 0 0 2! . 1 .|0! . 0 0 . 0 0 0 0! . 2! . 1! . 0 -1")
    wide = "0! = = = = = . . . . . . 0 0 0 0|0! = = = = = . . 0! = . -1 0! = . ."
    one, two, three = span(1, 14), span(17, 32), span(33, 40)
    parts = ((step, one), (hang, [14, 15]), (push, two), (wide, three))
    body = one + two + three
    s.bus("battle", "low", drive=3.4, mix=0.65, tone=4500, duck=7, press=0.15)
    s.bus("battle", "drums", drive=1.8, mix=0.4, press=0.3)
    t = s.track("battle", "sub", -15.8, bus="low")
    for pat, bars in parts:
        riff(t, gone(E.sub), p, pat, 26, bars, v=0.85, length=0.85, gaps=gaps)
    t = s.track("battle", "growl", -16.7, stage=0.05, fx="lp:6000 shelf:900:3", bus="low")
    snarl = growl(cut=430, snap=2.4, yaw=0.45, rate=0.5, drive=3.4, rasp=0.6)
    for pat, bars in parts:
        riff(t, snarl, p, pat, 33, bars, v=0.88, length=0.85, gaps=gaps)
    t = s.track("battle", "low strings", -21, stage=0.25, pan=0.05, fx="hp:60 peak:200:2:0.8", sat=4, bus="low")
    for pat, bars in parts:
        dig(t, p, pat, 36, 0.95, bars=bars, gaps=gaps)
    t = s.track("battle", "low brass", -21, stage=0.3, hall=0.08, fx="hp:50 peak:1500:1.5", sat=3, bus="low")
    blare(t, p, step, 34, 0.9, bars=one, gaps=gaps)
    blare(t, p, hang, 34, 0.9, bars=[14, 15], gaps=gaps)
    blare(t, p, "0! = = = . . . . 0! = . . 2! = 1 =|0! = = = . . . . 0! = = . 4! = 1 =", 34, 0.9, bars=two, gaps=gaps)
    blare(t, p, wide, 34, 0.95, bars=three, gaps=gaps)
    t = s.track("battle", "great drums", -11.5, stage=0.2, rm=0.12, fx="hp:32", bus="drums")
    beat(t, "mega", "X.......X.......|X.......X...x...", one, 0.95, gaps=gaps)
    beat(t, "mega", "X.......X.......|X.......X.....x.", two, 0.95, gaps=gaps)
    beat(t, "mega", "X...............|X.......X...X...", three, 1.0, gaps=gaps)
    beat(t, "mega tight", "......xx....x.x.|......xx...xx...", one, 0.8, gaps=gaps)
    beat(t, "mega tight", "..xx.xx...xx..x.|..xx.xx...xxx.xx", two, 0.75, gaps=gaps)
    beat(t, "mega tight", "............xxxx|...........x....", three, 0.8, gaps=gaps)
    t = s.track("battle", "ensemble drums", -23.5, stage=0.22, rm=0.15, fx="hp:60 peak:350:-3:0.9 shelf:2500:4", sat=5, bus="drums")
    beat(t, "ensemble", "X...x.xxX...x.x.|X...x.xxX..xx.xx", body, 0.85, spread=0.12, gaps=gaps)
    beat(t, "ensemble sticks", "..oo..oo..oo..oo", body, 0.6, spread=0.35, gaps=gaps)
    beat(t, "bass drum", "X...............", span(1, 40, 2), 0.95)
    t = s.track("battle", "snare", -23.5, stage=0.35, rm=0.2, fx="hp:110 peak:200:2", sat=6)
    beat(t, "snare", "....X.......X...|....X.......X.xx", body, 0.9, gaps=gaps)
    beat(t, "field drum", "....X.......X...", body, 0.95, gaps=gaps)
    beat(t, "low tom stick", "....X.......X...", body, 0.8, gaps=gaps)
    t = s.track("battle", "steel", -25.5, stage=0.35, rm=0.15, pan=0.15, fx="hp:130 lp:6500", sat=4)
    beat(t, "forge", "....x...........|....x.......X...", body, 0.8, gaps=gaps)
    t = s.track("battle", "timpani", -26, stage=0.35, fx="hp:38")
    beat(t, "timp D", "X...x.x.X...x.x.", [b for b in ALL if p[b].bass == 2], 0.85, gaps=gaps)
    beat(t, "timp A", "X...x.x.X...x.x.", [b for b in ALL if p[b].bass == 9], 0.85, gaps=gaps)
    t = s.track("battle", "tune", -20.3, stage=0.3, hall=0.2, pan=-0.1, fx="hp:130 peak:2600:1")
    line(t, "violins", tuneA, 0, 0.85, up=12)
    line(t, "violas", tuneA, 0, 0.8)
    line(t, "horns", tuneA, 0, 0.75)
    line(t, "violins", tuneB, 16, 0.9, up=12)
    line(t, "violas", tuneB, 16, 0.85)
    line(t, "horns", tuneB, 16, 0.85)
    last = "D4:4 | A4:2 F4:2 | G4:3 F4:1 | D4:4 | F4:3 D4:1 | Bb4:4 | A4:4 | C#5:2 E5:2"
    line(t, "violins", last, 32, 0.88, up=12)
    line(t, "horns", last, 32, 0.85)
    t = s.track("battle", "voices", -26, vast=0.12, hall=0.3, fx="hp:120 peak:1100:1")
    pads(t, p, 57, 74, 3, synth=E.choir, vowel="ah", a=0.25, r=0.9, bars=ALL)
    # Basses down on the root, the darkest colour a choir has.
    t = s.track("battle", "deep voices", -26, hall=0.25, fx="hp:60 lp:4000 peak:240:2")
    for b, ch in enumerate(p):
        for i, m in enumerate((ch.low(36), ch.low(36) + 7 if (ch.bass + 7) % 12 in ch.pcs else ch.low(36) + 12)):
            t.add(E.choir(m, 3.8, "oh", 0.06, 0.4, seed=i + b), b * 4)
    t = s.track("battle", "running strings", -25.5, stage=0.3, pan=0.25, fx="hp:110")
    figure(t, "violas spic", p, "0! 0 1 1 0! 0 2 2 0! 0 1 1 2! 2 1 1", 53, v=0.78, length=0.8)
    t = s.track("battle", "crashes", -28.5, stage=0.35, fx="hp:300")
    beat(t, "crash", "X...............", [0, 8, 16, 24, 32], 0.8)
    for b in (8, 16, 24, 32, 40):
        rise(t, b, "4s", 0.6)
    return s


# --------------------------------------------------------------------------

def nkorea():
    s = Song(40, "North Korea")
    # Two-note harmony over a pedal that hardly ever moves.
    A = "D5*4 Eb/D*2 D5*2 D5*4 Gm/D*2 Eb/D D5"
    B = "F5*2 G5*2 Ab5*2 G5*2 F5*2 Eb*2 Dm*2 A5*2"
    C = "D5*4 Eb/D*2 D5*2"
    p = chords(" ".join((A, B, C)))

    t = s.track("calm", "cold drone", -24.5, hall=0.3, vast=0.15, fx="hp:38 lp:1800")
    for b in range(0, 40, 4):
        for m, g in ((38, 1.0), (50, 0.5), (57, 0.35)):
            t.add(E.pad(m, 16, cut=520, voices=3, spread=4, a=2, r=2.5, res=0.7, move=0.25, shape=0.5, seed=b) * g, b * 4)
    t = s.track("calm", "clock", -30, stage=0.35, pan=0.25, fx="hp:500")
    beat(t, "claves", "o...-...o...-...", ALL, 0.5)
    beat(t, "wood", "..-...-...-...-.", span(9, 40), 0.45, -0.5)
    tuneA = ("D4:3 F4:1 | E4:2 D4:2 | A4:3 G#4:1 | A4:4 | Bb4:3 A4:1 | G4:2 Eb4:2 | F4:3 E4:1 | D4:4 |"
             "D4:3 F4:1 | A4:2 D5:2 | C5:3 A4:1 | A4:4 | Bb4:2 G4:2 | D5:3 Bb4:1 | Bb4:2 G4:2 | A4:4")
    tuneB = ("C5:2 A4:2 | F4:4 | D5:2 B4:2 | G4:4 | Eb5:2 C5:2 | Ab4:4 | D5:3 C5:1 | B4:2 G4:2 |"
             "C5:3 A4:1 | F4:2 A4:2 | Bb4:3 G4:1 | Eb4:2 G4:2 | F4:2 A4:2 | D5:4 | E5:4 | A4:4")
    t = s.track("calm", "tune", -22.5, hall=0.35, stage=0.25, pan=-0.1, fx="hp:120")
    line(t, "clarinet", tuneA, 0, 0.45)
    line(t, "bassoon", tuneB, 16, 0.42, up=-12)
    line(t, "clarinet", tuneB, 16, 0.36)
    t = s.track("calm", "high line", -28, hall=0.5, pan=0.2, fx="hp:300 shelf:4500:-3")
    line(t, "violins", "A5:16 | G5:8 A5:8 | D6:16 | Bb5:12 A5:4", 0, 0.32)
    line(t, "violins", "C6:8 B5:8 Eb6:8 D6:8 C6:8 Bb5:8 A5:8 E5:8", 16, 0.34)
    t = s.track("calm", "bells", -28, hall=0.5, pan=0.3)
    figure(t, "hand chimes", p, "0 . . . . . . . . . . . . . . .|. . . . . . . . 2 . . . . . . .", 62, v=0.5, length=8)
    t = s.track("calm", "bass", -26, stage=0.2, fx="hp:32 lp:800")
    bassline(t, "bass", p, "x===============", 26, v=0.5)

    t = s.track("tension", "machine", -21, stage=0.12, pan=-0.05, fx="hp:60")
    figure(t, seq_(cut=520, amt=2.2, dec=0.06, res=1.3, shape=0.5, sub=0.25, width=0.4), p, "0! 0 0 1 0 0 1 0 0! 0 0 1 0 0 2 1", 50, v=0.7, length=0.45)
    t.ride = s.curve([(0, -2), (12, 0), (16, -1), (31, 2), (32, -2), (39, 0)])
    t = s.track("tension", "low pulse", -21, stage=0.08, fx="hp:34 lp:1200")
    bassline(t, seq_(cut=220, amt=1.6, dec=0.1, res=0.8, sub=0.8), p, "X...X...X...X.x.", 38, v=0.9, length=1.1)
    t = s.track("tension", "march drum", -24.5, stage=0.4, pan=0.05, fx="hp:120 shelf:3500:2", sat=4)
    beat(t, "snare", "x.--x.--x.--xoxo|x.--x.--x.--x.--", ALL, 0.58)
    t = s.track("tension", "low strings", -22, stage=0.25, pan=0.1, fx="hp:45")
    bassline(t, "cellos pizz", p, "X...x...X...x...", 38, v=0.8)
    bassline(t, "bass spic", p, "X...x...X...x.x.", 26, v=0.8, length=0.8)
    t = s.track("tension", "bassoon and tuba", -24.5, stage=0.35, pan=0.2, fx="hp:55")
    figure(t, "bassoon stac", p, "0! . . . 1 . . . 0! . . . 1 . 1 .", 45, v=0.65)
    t = s.track("tension", "violas", -24.5, stage=0.3, pan=-0.3, fx="hp:140")
    figure(t, "violas spic", p, "0! 0 0 0 1! 1 1 1 0! 0 0 0 2! 2 1 1", 57, [b for b in ALL if b >= 8], 0.6, 0.7)
    t = s.track("tension", "ticks", -31, stage=0.2, pan=0.35, fx="hp:2500")
    beat(t, "hat", "x-o-x-o-x-o-x-o-", ALL, 0.5, choke=0.05)

    sub, ens = kit(s)
    body = span(1, 16) + span(19, 40)
    beat(sub, "sub", "X...x...X...x...", body, 0.85)
    beat(ens, "ensemble", "X...X...X...X...|X...X...X...X.X.", body, 0.85)
    beat(ens, "ensemble sticks", "..oo..oo..oo.xxx|..oo..oo..oo..oo", body, 0.65, spread=0.4)
    t = s.track("battle", "massed snares", -20.5, stage=0.35, rm=0.2, fx="hp:140 shelf:4000:2", sat=7)
    beat(t, "snare", "X.ooX.ooX.ooXxXx|X.ooX.ooX.ooX.oo", body, 0.88, -0.25)
    beat(t, "field drum", "X...X...X...X...", body, 0.9, 0.2)
    t = s.track("battle", "metal", -27, stage=0.4, pan=0.2, fx="hp:600 lp:9000")
    beat(t, "anvil", "....x.......x...", body, 0.6, 0.3, 0.8)
    beat(t, "brake drum", "x...............", span(1, 40, 4), 0.8, -0.3, 0.6)
    t = s.track("battle", "synth bass", -20.5, stage=0.05, fx="hp:36 lp:3500")
    bassline(t, seq_(cut=420, amt=3, dec=0.07, res=1.5, shape=0.5, sub=0.7, drive=2.6), p, "XxxxXxxxXxxxXxx^", 38, v=0.88, length=0.6)
    t = s.track("battle", "brass tune", -18.5, stage=0.35, hall=0.12, fx="hp:80 peak:2500:2")
    line(t, "trombones", tuneA, 0, 0.85, up=-12)
    line(t, "trumpets", tuneA, 0, 0.62)
    line(t, "horns", tuneA, 0, 0.8)
    line(t, "trombones", tuneB, 16, 0.9, up=-12)
    line(t, "trumpets", tuneB, 16, 0.7)
    line(t, "horns", tuneB, 16, 0.85)
    last = "A4:3 G#4:1 | A4:4 | D5:3 C5:1 | A4:4 | Bb4:2 G4:2 | Eb4:4 | F4:3 E4:1 | D4:4"
    line(t, "horns", last, 32, 0.85)
    line(t, "trombones", last, 32, 0.85, up=-12)
    t = s.track("battle", "low brass", -22, stage=0.35, fx="hp:45")
    bassline(t, "tuba stac", p, "X...X...X...X.X.", 34, v=0.9)
    bassline(t, "trombones stac", p, "X...X...X...X.X.", 38, v=0.85)
    t = s.track("battle", "string machine", -22, stage=0.28, pan=-0.2, fx="hp:130")
    figure(t, "violins spic", p, "0! 0 1 1 0! 0 1 1 0! 0 1 1 2! 2 1 1", 62, v=0.8, length=0.7)
    figure(t, "violas spic", p, "0! 0 1 1 0! 0 1 1 0! 0 1 1 2! 2 1 1", 50, v=0.8, length=0.7)
    t = s.track("battle", "crashes", -28.5, stage=0.3, fx="hp:350")
    beat(t, "crash", "X...............", [0, 8, 16, 24, 32], 0.75)
    for b in (16, 32, 40):
        rise(t, b, "2s", 0.55)
    return s


FACTIONS = {"us": us, "china": china, "ashfall": ashfall, "uk": uk, "russia": russia, "nkorea": nkorea}
