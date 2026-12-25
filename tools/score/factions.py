"""Six battle scores. All sit on the game's grid (108 bpm, forty bars,
centred on D like the endgame themes), each in three layers that play
together: calm, tension over it, battle over both. What tells the factions
apart is mode, pulse and colour, never a quoted anthem or folk tune.

  us       metal in D, minor third and flat fifth against a hook with a major
           third: guitars, bass, kit, boots and machines (band.py)
  china    D and B pentatonic in stacked fourths; interlocking mallets and glass
  ashfall  salvage metal in twelve-eight, limping 3+3+2+2+2; D minor with C sharp
           pushing up into it; dragged strings, bottleneck, oil drums (scrap.py)
  uk       D dorian, 3+3+2; piano, organ, low brass chorale, rope drum
  russia   D minor at half time; low strings, wordless voices, deep brass, and
           the heaviest floor of all: sub, growling bass, great drums, steel
  nkorea   D with lowered second and raised fourth; one strict machine pulse
"""
import numpy as np

import band
import engine as E
import players as P
import scrap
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

def china():
    s = Song(40, "China")
    A = "Dsus*2 Em7*2 G6*2 Asus*2 Bm7*2 G69*2 Em7*2 Asus*2"
    B = "G69*2 Dsus*2 Em7*2 Bm7*2 G69*2 A7sus*2 Bm7*2 Asus*2"
    C = "Fadd9*2 Cadd9*2 G69*2 Asus*2"
    p = chords(" ".join((A, B, C)))

    t = s.track("calm", "glass pad", -24, hall=0.45, fx="hp:140 shelf:4000:-1")
    pads(t, p, 55, 74, 4, cut=1100, spread=7, a=1.4, r=1.8, shape=0.5)
    t = s.track("calm", "strings bed", -26, hall=0.4, fx="hp:120")
    hold(t, "violas", p, 52, 69, 2, 0.35)
    hold(t, "cellos", p, 43, 55, 1, 0.4)
    t = s.track("calm", "bass", -27, stage=0.2, fx="hp:32 lp:700")
    bassline(t, "bass", p, "x===============", 28, v=0.5)
    t = s.track("calm", "vibes", -24.5, pan=0.2, hall=0.45, fx="hp:180")
    figure(t, "vibes", p, "0 . . 2 . . 3 . . 1 . . 4 . . . | . . 3 . . 2 . . 4 . . . 1 . . .", 62, v=0.42, length=4)
    t = s.track("calm", "harp", -26, pan=-0.3, hall=0.4)
    figure(t, "folk harp", p, "0 . . . . . 4 . . . 2 . . . . . | . . 1 . . . . . 3 . . . 5 . . .", 50, v=0.45, length=5)
    tuneA = ("E5:1 G5:1 A5:2 | B5:3 A5:1 | G5:1.5 A5:.5 B5:2 | E5:4 | D5:2 B4:1 D5:1 | G5:3 A5:1 | E5:1 G5:1 A5:2 | D5:4 |"
             "F#5:1.5 E5:.5 D5:2 | B4:4 | D5:1 E5:1 G5:2 | A5:3 G5:1 | E5:1.5 D5:.5 E5:1 G5:1 | B5:4 | A5:2 E5:1 D5:1 | E5:4")
    tuneB = ("B5:3 A5:1 | G5:2 D5:2 | E5:1 G5:1 A5:1 D6:1 | A5:4 | B5:1.5 A5:.5 G5:1 E5:1 | G5:4 | F#5:1 A5:1 B5:2 | D6:4 |"
             "D6:1.5 B5:.5 A5:1 G5:1 | B5:4 | A5:1 G5:1 E5:1 G5:1 | D5:4 | F#5:2 A5:1 B5:1 | D6:3 B5:1 | A5:4 | E5:4")
    t = s.track("calm", "tune", -23.5, pan=-0.05, hall=0.5, stage=0.15, fx="hp:220 shelf:5000:-2")
    line(t, "flute", tuneA, 0, 0.5, up=0)
    line(t, "violins", tuneB, 16, 0.4)
    t = s.track("calm", "glass", -29, pan=0.35, hall=0.6, fx="hp:500")
    figure(t, lambda m, d: E.glass(m, 4, 3.5, 1.1, 1.6), p, ". . . . . . 3 . . . . . 5 . . . | . . . . 4 . . . . . . . . . . .", 74, v=0.6)

    t = s.track("tension", "marimba one", -22, pan=-0.45, stage=0.3, fx="hp:120")
    figure(t, "marimba", p, "0! 2 . 1! 2 . 0! 2 . 1! 2 . 3! . 2 .", 57, v=0.62, length=1.5)
    t = s.track("tension", "marimba two", -23, pan=0.45, stage=0.3, fx="hp:120")
    figure(t, "marimba", p, ". . 3! . . 4 . . 3! . . 4 . 2! . 3", 57, v=0.6, length=1.5)
    t = s.track("tension", "sequencer", -24, pan=0.1, stage=0.2, fx="hp:90")
    figure(t, seq_(cut=600, amt=2.6, dec=0.08, res=1.2, shape=0.35, sub=0.15), p, "0 1 2 3 1 2 3 4 2 1 3 2 4 3 2 1", 50, v=0.6, length=0.55)
    t.ride = s.curve([(0, -3), (8, 0), (15, 1), (16, -1), (31, 2), (32, -3), (39, 1)])
    t = s.track("tension", "low pulse", -21, stage=0.1, fx="hp:34 lp:1500")
    bassline(t, seq_(cut=240, amt=2.0, dec=0.14, res=0.6, sub=0.7), p, "X..x..x..x..x.x.", 38, v=0.85, length=1.2)
    t = s.track("tension", "pizzicato", -25, pan=-0.15, stage=0.35, fx="hp:70")
    bassline(t, "cellos pizz", p, "X..x..X..x..X.x.", 38, v=0.75)
    figure(t, "violins pizz", p, "3! . . 4 . . 3! . . 4 . . 5! . 4 .", 62, [b for b in ALL if b >= 8], 0.6)
    t = s.track("tension", "light percussion", -27.5, stage=0.25, pan=0.2, fx="hp:300")
    beat(t, "wood", "x..o..x..o..x.o.", ALL, 0.5, 0.3)
    beat(t, "shaker down", "x-o-x-o-x-o-x-o-", ALL, 0.6, -0.3)
    t = s.track("tension", "hand drums", -24, stage=0.3, fx="hp:55", sat=4)
    beat(t, "ensemble hand", "x.....o..-..o...|x.....o..-..o.oo", ALL, 0.6)

    sub, ens = kit(s)
    body = span(1, 32) + span(35, 40)
    beat(sub, "sub", "X.....x.....x...", body, 0.9)
    beat(ens, "ensemble", "X..x..X..x..X.x.|X..x..X..x..XxXx", body, 0.85, spread=0.2)
    beat(ens, "ensemble sticks", "oooxooxooxooxoxo|oooxooxooxxoxxxx", body, 0.62, spread=0.45)
    t = s.track("battle", "tight toms", -23, stage=0.3, rm=0.2, fx="hp:70 shelf:3000:3", sat=6)
    beat(t, "tom stick", "..x..x..x..x..xx", span(9, 40), 0.75, 0.4)
    beat(t, "low tom stick", "x.....x.....x...", span(9, 40), 0.8, -0.35)
    t = s.track("battle", "snare", -23.5, stage=0.35, rm=0.2, fx="hp:160", sat=6)
    beat(t, "snare", "........X.....x.|........X..x..xx", body, 0.85)
    t = s.track("battle", "metal", -31, stage=0.4, pan=0.3, fx="hp:1500")
    beat(t, "anvil", "x...............", span(1, 40, 4), 0.55)
    beat(t, "hat", "x.oxx.oxx.oxx.ox", body, 0.6, -0.3, choke=0.08)
    t = s.track("battle", "crashes", -28, stage=0.3, fx="hp:350")
    beat(t, "crash", "x...............", [0, 8, 16, 24, 32], 0.75)
    for b in (8, 16, 24, 32, 40):
        rise(t, b, "2s", 0.6)
    t = s.track("battle", "strings tune", -18.5, stage=0.3, hall=0.2, pan=-0.15, fx="hp:180 peak:2800:1.5")
    line(t, "violins", tuneA, 0, 0.8)
    line(t, "violas", tuneA, 0, 0.75, up=-12)
    line(t, "violins", tuneB, 16, 0.85)
    line(t, "violas", tuneB, 16, 0.8, up=-12)
    line(t, "violins", "A5:3 G5:1 | C6:4 | G5:3 E5:1 | G5:4 | D6:2 B5:2 | A5:4 | B5:1 A5:1 G5:1 E5:1 | A5:4", 32, 0.85)
    line(t, "violas", "A4:3 G4:1 | C5:4 | G4:3 E4:1 | G4:4 | D5:2 B4:2 | A4:4 | B4:1 A4:1 G4:1 E4:1 | A4:4", 32, 0.8)
    t = s.track("battle", "running strings", -23.5, pan=0.25, stage=0.3, fx="hp:120")
    figure(t, "violas spic", p, "0! 1 2 3! 2 1 0! 1 2 3! 2 1 4! 3 2 1", 57, v=0.75, length=0.8)
    figure(t, "cellos spic", p, "0! 0 1 0! 0 1 0! 0 1 0! 0 1 0! 0 1 0", 43, v=0.75, length=0.8)
    t = s.track("battle", "brass fourths", -21.5, stage=0.35, hall=0.1, fx="hp:70 peak:2500:2")
    hold(t, "trombones", p, 45, 62, 3, 0.62, most=2)
    figure(t, "horns stac", p, "2! . . 2 . . 2! . . . . . 3! . 3! .", 50, v=0.85)
    figure(t, "trombones stac", p, "0! . . 0 . . 0! . . . . . 1! . 1! .", 45, v=0.85)
    bassline(t, "tuba stac", p, "X..x..X.....X.X.", 34, v=0.85)
    t = s.track("battle", "synth bass", -21, stage=0.05, fx="hp:36 lp:4000")
    bassline(t, seq_(cut=380, amt=4, dec=0.09, res=1.3, sub=0.7, drive=2.0), p, "X.xx.xX.xx.xX^x^", 38, v=0.85, length=0.7)
    return s


# --------------------------------------------------------------------------

def ashfall():
    """Salvage in twelve-eight. The groove limps: two long drags and three
    short kicks, 3+3+2+2+2, over a column that goes on in threes; the kicks
    climb C, C sharp into the D. Guitars down to A, one string at a time,
    dragged from note to note. The clock is an old one-cylinder engine.

      1-8    the limp                            23-28  half time, dragged
      9-16   the hook climbs D, F, G, A          29-32  scrap and boots; the engine
      17-20  fours across the threes                    dies and is cranked again
      21-22  stop: oil drums                     33-40  the hook, all in

    The break starts from the boots alone and gathers scrap as it goes."""
    s = Song(40, "Ashfall Front")
    s.top = {"calm": 0.4, "tension": 0.5, "battle": 0.55}
    limp = "D' = d F'/ = . D! . C! . C#! . | D' = d F'/ = d D! . A! . C! . | D' = d F'/ = . D! . C! . C#! . |"
    A = limp + " D' = d G'/ = = F' = d D d d | " + limp + " F! . F! . G! . G! . A^! . C#! ."
    H = ("D' = d F'/ = . D! . C! . C#! . | D' = d F'/ = d D! . C! . C#! . | D' = d F'/ = . D! . C! . C#! . | D' = d F'/ = d D! . Eb! . E! . |"
         "F' = f G'/ = . F! . Eb! . E! . | F' = f G'/ = f F! . F! . F#! . | G' = g Bb^'/ = . A^! . A^! . C#^! . |")
    B = ("D! = d . F! = d . G! = d . | D! = d . C! = d . A! = d . | D! = d . F! = d . G! = d . | G! = d . A^! = d . C^! = C#^! = |"
         "D! . . . . . . . . . . . | . . . . . . . . . . . .")
    C = ("D'~ = = = = = . . . A'/ = C'/ | D'~ = = = = = . . d F'/ = = | G'~/ = = = = = . . . F'/ = G' | F'~ = = = = = . . f C'/ = C#' |"
         "D'~ = = = = = . . . A'/ = C'/ | Bb'~/ = = = = = A' = = C#'/ = = |")
    X = "D! . . . . . . . . . . . | . . . . . . . . . . . . | . . . . . . . . . . . . | . . . . . . . . . . . . |"
    song = " | ".join(q.strip(" |") for q in (A, H + " D! = = = . . . . C! . C#! .", B, C, X, H + " F! . F! . G! . G! . A^! . C#! ."))
    riff_ = band.tab(song, low="A1", per=12)
    low = band.tab(song, low="C1", per=12)
    low += band.tab("D = = . . . D . C . C# . | D = = F/ = = D . A . C . | D = = . . . . . . . . .", 29, "C1", 12)
    low.sort(key=lambda h: h.at)
    # Every phrase starts from the note the kicks have just climbed to.
    up = ("D4:2 A4:4/ C5:2 A4:1 G4:3 | F4:3/ D4:3 r:2 C4:2 C#4:2 | D4:2 A4:4/ C5:2 D5:1/ A4:3 | G4:2 A4:4~/ r:2 Eb4:2 E4:2 |"
          "F4:2 C5:4/ D5:2 C5:1 A4:3 | C5:3/ A4:3 r:2 F4:2 F#4:2 | G4:2 D5:4/ C#5:6~ |")
    hook = scrap.tune(up + " D5:6~\\ r:2 C4:2 C#4:2", 8)
    wide = scrap.tune("A4:9~ C5:3/ | A4:3/ G4:3 F4:6~/ | G4:3 Bb4:6~/ C5:3/ | A4:9~\\ r:3 | A4:3 D5:9~/ | D5:6~ C#5:6~/", 22)
    back = scrap.tune(up + " F4:4 G4:4 A4:2 C#5:2/", 32)
    n = s.n

    def lay(t, x, at, g=1.0):
        """`x` ends up with its loudest 50 ms at `g`."""
        p = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
        t.add((x / p * 0.1 * g).astype(np.float32), at)

    # ---- calm: the engine in the yard, and the riff through a bad speaker
    t = s.track("calm", "engine", -25, rm=0.08, stage=0.05, pan=-0.12, width=1.4, fx="hp:40 lp:3200:1", sat=6)
    run = span(1, 30) + span(33, 40)
    beat(t, "fire", "X..x..x.x.x.|X..x.-x.x.x.", run, 0.85, gaps={7: 2, 28: 3})
    beat(t, "miss", ".oo.oo.o.o.o|.oo.o-.o.o.o", run, 0.7, 0.15, gaps={28: 3})
    beat(t, "fire", "x..o........|............", [30, 31], 0.6)
    beat(t, "miss", "..o..o..o...|............", [30, 31], 0.6)
    lay(t, scrap.crank(2.33), 124, 0.35)
    t.ride = s.curve([(0, 0), (8, -1.5), (20, 0), (22, -2), (28, 2), (32, 2), (33, -1), (39, 0)])
    t = s.track("calm", "bad speaker", -21.2, stage=0.05, fx="hp:36 peak:260:-2 lp:1500:2")
    skel = [band.Hit(h.at, min(h.dur, 0.6), h.root, True, h.marks.replace("/", "").replace("'", "") + ("," if h.mute else "")) for h in low]
    skel = band.only(skel, (1, 22), (29, 40)) + band.tab(
        "D . . D . . d . . A . C | D . . D . . d . . F . . | G . . G . . g . . F . G | F . . F . . f . . C . C# | D . . D . . d . . A . C | Bb . . Bb . . A . . C# . .", 22, "C1", 12)
    for h in skel:
        h.mute, h.dur = True, min(h.dur, 0.6)
    band.bassist(t, sorted(skel, key=lambda h: h.at), 51, 0.74, 0.75, 1.5, 0.95, drive=0.55)
    t = s.track("calm", "column in the ash", -27, stage=0.3, hall=0.15, fx="hp:60", sat=6)
    beat(t, "boots yard", "x..x..x..x..", ALL, 0.8)
    t.ride = s.curve([(0, -4), (8, -2), (20, 1), (22, -1), (28, 1.5), (32, 1.5), (32.2, -3), (39, -4)])
    t = s.track("calm", "yard", -29.5, stage=0.2, rm=0.08, fx="hp:90 lp:6500:1 peak:2500:-4:0.7")
    beat(t, "barrel far", "......x.....|......x...-.", span(1, 28) + span(33, 40), 0.7, -0.35)
    beat(t, "links", "..o..-..o..-", span(5, 20) + span(33, 40), 0.55, 0.4)
    beat(t, "drum iron", "............|.........o..|............|....-....o..", span(3, 20) + span(33, 40), 0.55, 0.3, 0.6)
    beat(t, "barrel far", "X..x..x.x.x.", span(30, 31), 0.6, -0.2)
    for b, p in ((3, .5), (7, -.6), (12, .4), (15, -.5), (19, .6), (24, -.4), (27, .5), (30, -.6), (36, .5), (39, -.3)):
        P.drum("links far").play(t, b * 4 + 2.2, 0.7, p)
    for b, p in ((1, -.4), (10, .5), (18, -.5), (25, .3), (31, -.3), (37, .5)):
        P.drum("roof").play(t, b * 4 + 3.0, 0.45, p, 0.8)
    t = s.track("calm", "pipe on the strings", -24.5, stage=0.2, hall=0.12, pan=0.12, width=1.3, fx="hp:230 lp:1700:2 peak:750:3:0.8")

    def far(tk):
        for h in band.only(riff_, (1, 8), (17, 20)):
            if not h.mute and (h.at * 3 % 12 < 5 or h.at >= 64):
                scrap.bottleneck(tk, [(h.at, h.dur + 0.3, h.root + 12, "")], 0.6, 2.2)
        scrap.bottleneck(tk, [q for q in hook if q[0] >= 40] + wide + back[:-3], 0.55)
    band.players_(t, far, [(0, 71, "clean", 5, 4.0)], drive=2.2, dyn=0.2, noise=-55, loose=6)
    band.echo(t, 4 / 3, 0.40, 4, 1500)
    t = s.track("calm", "wind and wire", -29.5, width=1.3, hall=0.25, fx="hp:60 lp:4200:1")
    t.buf += E.bed(n, 120, 2300, 6, 4.0) * s.curve([(0, -3), (5, 2), (11, -4), (16, 1), (22, 3), (27, -3), (31, 4), (35, -3)])[:, None] * 0.6
    bow = [np.load(P.samples.CACHE + "/" + q["file"]) for q in P.samples.index(P.I + "Brake Drum") if "Bowed" in q["name"]]
    for i, b in enumerate((4, 13, 20, 26, 30, 37)):
        x = bow[i % 2]
        t.hit(x, b * 4 + 1.0, 0.5 / np.abs(x).max(), 0.5 if i % 3 else 0.67, pan=0.6 * (-1) ** i)

    # ---- tension: the band in the yard
    body = span(1, 8) + span(9, 20) + span(33, 40)
    six = [7, 39]
    t = s.track("tension", "can", -21.5, fx="hp:34 peak:3000:3:0.8", bus="drums")
    beat(t, "can", "X.x...X.x.X.|X....xX.x.X.", [b for b in span(1, 16) + span(33, 40) if b not in six + [15]], 0.95)
    beat(t, "can", "X.x.X.x.X.x.", six, 0.95)
    beat(t, "can", "X.......X.X.", [15], 1.0)
    beat(t, "can", "X...X...X...", span(17, 20), 1.0)
    beat(t, "can", "X...........", [20, 28], 1.0)
    beat(t, "can", "X....x...xx.", span(23, 28), 1.0)
    beat(t, "can", "x..o..x..o..", [29], 0.9)
    t = s.track("tension", "door", -22.5, rm=0.12, pan=-0.04, fx="hp:130", bus="drums")
    beat(t, "door dry", "...X.....X..", [b for b in body if b not in six + [15]], 0.95)
    beat(t, "door dry", ".x.X.X.x.XxX", six, 0.85)
    beat(t, "door dry", ".....-.....-|.-...-.-...-", span(9, 14) + span(33, 38), 0.7)
    beat(t, "door dry", "......X.....", span(23, 28), 1.0)
    beat(t, "door dry", ".........xxX", [15, 27], 0.9)
    beat(t, "door dry", "........xxXX", [31], 0.95)
    t = s.track("tension", "chain", -28.5, pan=0.25, fx="hp:1800 peak:4500:-2:0.7", rm=0.06)
    beat(t, "links", "x.ox.ox.ox.o", span(1, 8) + span(17, 20), 0.8)
    beat(t, "links", "x.oxo-x.oxo-", span(9, 15) + span(33, 40), 0.8)
    beat(t, "hat loose", "x..x..x..x..", span(9, 15) + span(33, 40), 0.5, -0.5, choke=0.16)
    beat(t, "hat loose", "x.....x.....", span(23, 28), 0.7, -0.5, choke=0.3)
    beat(t, "links", "x..x..x..x..", span(30, 31), 0.8)
    t = s.track("tension", "column", -25.5, stage=0.12, fx="hp:55 shelf:1800:2")
    beat(t, "boots loose", "x.....x.....", ALL, 0.9, -0.2)
    beat(t, "boots loose", "...x.....x..", ALL, 0.9, 0.2, 1.06)
    t.ride = s.curve([(0, -1), (20, -1), (20.1, 3), (22, 3), (22.1, 0), (28, 0), (28.1, 2.5), (32, 2.5), (32.1, -1), (39.9, -1)])
    t = s.track("tension", "bass guitar", -20.5, fx="hp:30:3", bus="low")
    band.bassist(t, low, 52, 0.70, drive=1.4)
    # The kick is on every note of the riff: too deep a dip would hide the bass.
    s.bus("tension", "low", drive=0, press=0.2, duck=3.5)
    t = s.track("tension", "riff under the hand", -22, rm=0.05, fx="hp:95 peak:180:-2:1 peak:2300:-2:0.8")
    under = [band.Hit(h.at, min(h.dur, 0.62), h.root, True, h.marks + ("" if h.mute or "!" in h.marks else "!")) for h in riff_]
    drags = [h for h in riff_ if "/" in h.marks]
    under = [h for h in under if "/" not in h.marks]

    def quiet(tk):
        tk.play(under, 0.8, 2.0)
        scrap.drag(tk, drags, 0.6)
    band.players_(t, quiet, [(-1, 53, "knife", 1, 2.0), (1, 54, "knife", 2, -2.0)], loose=5, drive=1.1)
    t = s.track("tension", "oil drums", -24.5, stage=0.1, rm=0.08, fx="hp:45 peak:2500:-2:0.7", bus="drums")
    beat(t, "barrel high", "......x.x.x.", span(5, 7), 0.6, -0.35)
    beat(t, "barrel", "..o..x.....x", span(9, 15) + span(33, 38), 0.6, 0.35)
    beat(t, "barrel low", "X...x...x...", span(17, 20), 0.85, -0.2)
    beat(t, "barrel high", "..x...x...x.", span(17, 20), 0.6, 0.4)
    beat(t, "barrel low", "X..x..x.x.x.|X..x..x.xxxx", span(21, 22), 1.0, -0.25)
    beat(t, "barrel", "..xoxx.x.x.x|.xxoxx.x.xxx", span(21, 22), 0.85, 0.3)
    beat(t, "barrel low", "x.....o..o..", span(23, 28), 0.7, -0.2)
    beat(t, "barrel low", "X..x..x.x.x.", span(30, 31), 0.95, -0.3)
    beat(t, "barrel", "..x..o.x.x.x|..xoxo.x.xxx", span(30, 31), 0.8, 0.35, gaps={30: 2.6})
    t.ride = s.curve([(0, 0), (20, 0), (20.1, -2), (22, -2), (22.1, 0), (28, 0), (28.1, -2.5), (32, -2.5), (32.1, 0)])
    t = s.track("tension", "scrap", -27, stage=0.2, rm=0.1, fx="hp:220 lp:8000 peak:2600:-4:0.7")
    beat(t, "drum iron", "........x.x.|.....o..x.x.", span(1, 8), 0.7, 0.45, 0.8)
    beat(t, "drum iron", "x...x...x...", span(17, 20), 0.8, 0.4, 0.7)
    beat(t, "hatch", "..o..o......|....o......o", span(9, 15) + span(33, 40), 0.6, -0.5)
    beat(t, "drum iron", "......X.....", span(23, 28), 0.7, 0.3, 0.55)
    beat(t, "hatch", "...x.....x..|...x.x...x.x", span(21, 22) + span(30, 31), 0.85, -0.35)
    beat(t, "drum iron", "x..o..x.x.x.", span(21, 22) + span(30, 31), 0.8, 0.45, 0.8)
    beat(t, "roof", "x...........", [8, 16, 22, 32], 0.7, -0.2)
    t = s.track("tension", "engine room", -27, stage=0.08, pan=0.05, fx="hp:70 lp:4500:1 peak:2400:-3:0.7")
    for b, d, k in ((8, 2, 1), (20, 2, 2), (28, 2, 3), (32, 1.33, 4), (40, 2, 5)):
        lay(t, scrap.rev(d, seed=k), b * 4 - d, 1.0)
    lay(t, scrap.crank(2.33), 124, 0.9)

    # ---- battle: all of them at once
    s.bus("battle", "drums", drive=2.6, mix=0.55)
    t = s.track("battle", "riff", -20.8, rm=0.03, fx="hp:80 peak:170:-2:1.1 peak:2400:-1.5:0.8")
    more = s.curve([(0, -1), (8, -1), (8.1, -0.3), (16, -0.3), (16.1, 0.5), (22, 0.5), (22.1, -1), (28, -1), (32, 1.2), (39.9, 1.2)])
    band.players_(t, lambda tk: scrap.drag(tk, riff_, 0.95, 2.4), [(-1, 61, "knife", 3, 4.0), (1, 62, "knife", 4, -3.0)], loose=5, drive=1.7)
    t.ride = more
    t = s.track("battle", "second pair", -23, rm=0.04, fx="hp:105 peak:2300:-1:0.8")

    def second(tk):
        scrap.drag(tk, riff_, 0.88, 2.2)
        tk.tremolo(38, 128 - 1.34, 1.34, 0.8, 6, (0, 7))
        tk.scrape(82.5 if tk.push > 0 else 84.5, 2.5, 0.7)
        tk.scrape(118 if tk.push > 0 else 116.5, 1.5, 0.6)
        for b in (20, 21, 28, 29, 30):
            tk.dead(b * 4 + 3, 0.5)
            tk.dead(b * 4 + 3.33, 0.35)
    band.players_(t, second, [(-0.8, 63, "knife", 6, -5.0), (0.8, 64, "knife", 7, 5.0)], loose=6, chord=(0, 7, 12), drive=1.3)
    t.ride = more
    t = s.track("battle", "bottleneck", -21.2, stage=0.14, rm=0.1, width=0.8, fx="hp:230 lp:3000:2 peak:1900:-3:0.8")
    line_ = hook + wide + back
    band.players_(t, lambda tk: scrap.bottleneck(tk, line_, 0.9), [(-0.4, 65, "knife", 8, 0.0), (0.35, 66, "knife", 9, 7.0)], dyn=0.12, loose=5, drive=1.6)
    t = s.track("battle", "bottleneck low", -26, stage=0.1, pan=0.05, fx="hp:130 lp:1500:2")
    band.players_(t, lambda tk: scrap.bottleneck(tk, [(a, d, m - 12, k) for a, d, m, k in line_], 0.9), [(0, 67, "knife", 5, 3.0)], dyn=0.12, loose=5)
    t = s.track("battle", "big can", -22.5, fx="hp:32 peak:3000:3:0.8", bus="drums")
    beat(t, "can big", "X.....X.x.X.", [b for b in span(1, 15) if b != 7], 0.95)
    beat(t, "can big", "X.x.X.x.X.x.", six, 1.0)
    beat(t, "can deep", "X...X...X...", span(17, 20), 1.0)
    beat(t, "can deep", "X...........", [20, 28], 1.0)
    beat(t, "can big", "X.......X.X.", [15], 1.0)
    beat(t, "can deep", "X....x...xx.", span(23, 28), 1.0)
    beat(t, "can big", "X.oXooX.oXoo|X.oX.oX.xXx.", span(33, 39), 0.9)
    t = s.track("battle", "door", -19.2, rm=0.06, fx="hp:115 peak:2600:-1.5:0.8", bus="drums")
    beat(t, "door", "...X.....X..", [b for b in body if b not in six + [15]], 1.0)
    beat(t, "door", ".....x...x.X", six, 0.95)
    beat(t, "door", "......X.....", span(23, 28), 1.0)
    beat(t, "door", ".........xXX", [15, 27, 31], 0.95)
    t.ride = s.curve([(0, 0), (8, 0), (8.1, 0.8), (20, 0.8), (22.1, 2.5), (28, 2.5), (28.1, 1), (39.9, 1)])
    t = s.track("battle", "oil drums", -22.8, stage=0.08, rm=0.1, fx="hp:42 peak:2500:-2:0.7", bus="drums")
    beat(t, "barrel low", "X..x..x.x.x.|X..x..x.xxxx", span(21, 22), 1.0, 0.3)
    beat(t, "barrel high", "..x..x.x.x.x|.x.xx..x.x.x", span(21, 22) + span(30, 31), 0.9, -0.45, gaps={30: 2.6})
    beat(t, "barrel low", "X..x..x.x.x.", span(30, 31), 1.0, 0.3)
    beat(t, "barrel", "........xxxx", [31], 1.0, -0.1)
    beat(t, "barrel", ".........xxx", [3, 11, 35], 0.9, -0.35)
    beat(t, "barrel low", ".........xxx", [7, 19], 0.95, 0.35)
    beat(t, "barrel high", "X.....x.x.x.", span(33, 39), 0.65, 0.35)
    t.ride = s.curve([(0, 0), (20, 0), (20.1, -2.5), (22, -2.5), (22.1, 0), (28, 0), (28.1, -3), (31, -3), (31.4, 0)])
    beat(t, "barrel low", "X..o..x..xx.", span(23, 28), 0.85, 0.25)
    t = s.track("battle", "tin", -25.3, stage=0.1, fx="hp:380 peak:2400:-4:0.6 shelf:7000:1")
    beat(t, "roof", "X...........", [0, 8, 16, 20, 22, 28, 32], 0.95, 0.25)
    beat(t, "roof", "x...........", [4, 12, 24, 26, 36], 0.7, -0.35, 1.2)
    beat(t, "trash", "x..x..x..x..", span(1, 8) + span(17, 20), 0.6, 0.45, choke=0.25)
    beat(t, "trash", "x.xx.xx.xx.x", span(33, 40), 0.62, 0.45, choke=0.18)
    beat(t, "hatch", "x..x..x..x..", span(9, 15), 0.6, 0.45, 1.5)
    beat(t, "trash", "x.....x.....", span(23, 28), 0.75, 0.4, choke=0.5)
    t = s.track("battle", "column beside the road", -24.5, stage=0.1, fx="hp:50 shelf:1800:3")
    beat(t, "boots loose", "X.....X.....", ALL, 0.95, -0.35)
    beat(t, "boots loose", "...X.....X..", ALL, 0.95, 0.35, 1.06)
    beat(t, "clapping", "...x.....x..", span(21, 22) + span(29, 32), 0.7)
    t.ride = s.curve([(0, -3), (20, -3), (20.1, 2), (22, 2), (22.1, -1.5), (28, -1.5), (28.1, 2), (32, 2), (32.1, -3), (39.9, -3)])
    t = s.track("battle", "yard", -25.5, rm=0.12, stage=0.12, fx="hp:120 lp:8500 peak:2600:-4:0.7")
    beat(t, "forge", "........x.x.", span(1, 8) + span(33, 39), 0.75, -0.35, 1.1)
    beat(t, "drum iron", "X...X...X...", span(17, 20), 0.9, -0.4, 0.6)
    beat(t, "forge", "...X.....X..", span(21, 22) + span(30, 31), 0.95, -0.15)
    beat(t, "anvil", "..x...x...x.", [21, 30], 0.55, 0.5, 0.8)
    beat(t, "drum iron", "..x.x..x.x.x", span(9, 15), 0.55, -0.5, 1.2)
    beat(t, "forge", "......X.....", span(23, 28), 0.85, 0.2, 0.8)
    t = s.track("battle", "engines", -25.5, stage=0.1, fx="hp:60 lp:5000:1 peak:2400:-3:0.7")
    for b, d, k in ((8, 2.67, 11), (16, 2, 12), (22, 2.67, 13), (28, 2, 14), (32, 1.33, 15), (40, 2.67, 16)):
        lay(t, scrap.rev(d, 18, 88, seed=k, drive=4.0), b * 4 - d, 1.0)
    for b, d, k in ((24, 4, 1), (27, 3, 2)):
        lay(t, scrap.grinder(d, 300 + 14 * k, k), b * 4 + 1, 0.4)
    t = s.track("battle", "drops", -25, fx="hp:28 lp:120", bus="drums")
    for b in (0, 8, 16, 20, 22, 28, 32):
        P.drum("sub").play(t, b * 4, 1.0)
    return s


# --------------------------------------------------------------------------

def uk():
    s = Song(40, "United Kingdom")
    A = "Dm9*2 F*2 C*2 G*2 Dm C/E F G Bb F/A Gsus G"
    B = "F C/E Dm*2 Bb F C*2 Bb F/A Gm Dm/F Bb C Dsus D"
    C = "Bb*2 C*2 Dm9*2 Gsus G"
    p = chords(" ".join((A, B, C)))

    t = s.track("calm", "piano", -22.5, hall=0.35, stage=0.15, pan=0.08, fx="hp:70 lp:8000")
    figure(t, "piano", p, "0! . . 2 . . 3 . 0 . . 2 . . 4 .|0! . . 2 . . 3 . 1 . . 2 . . 3 .", 50, v=0.4, length=2.5)
    bassline(t, "piano", p, "x=======o=======", 33, v=0.42)
    t = s.track("calm", "organ", -27, hall=0.4, fx="hp:80 lp:3500")
    hold(t, "organ", p, 50, 69, 3, 0.5, most=4)
    t = s.track("calm", "strings bed", -25, hall=0.4, fx="hp:100 shelf:4500:-2")
    hold(t, "violas", p, 52, 69, 2, 0.35)
    hold(t, "cellos", p, 43, 55, 1, 0.4)
    t = s.track("calm", "bass", -27, stage=0.2, fx="hp:32 lp:800")
    bassline(t, "bass", p, "x===============", 28, v=0.5)
    tuneA = ("A4:3 G4:1 | F4:1.5 G4:.5 A4:2 | C5:3 A4:1 | F4:4 | G4:1.5 E4:.5 C4:2 | E4:2 G4:2 | D5:3 B4:1 | G4:4 |"
             "F4:1.5 E4:.5 D4:2 | G4:2 C5:2 | A4:1.5 Bb4:.5 C5:2 | B4:2 D5:2 | D5:1.5 C5:.5 Bb4:1 F4:1 | A4:3 F4:1 | G4:2 C5:2 | B4:4")
    tuneB = ("C5:3 D5:1 | E5:2 C5:2 | D5:1.5 C5:.5 A4:1 F4:1 | D5:4 | F5:3 D5:1 | C5:2 A4:2 | G4:1.5 A4:.5 G4:1 E4:1 | C5:4 |"
             "D5:1.5 C5:.5 Bb4:2 | C5:2 F5:2 | D5:1.5 C5:.5 Bb4:1 G4:1 | A4:3 D5:1 | F5:3 D5:1 | E5:2 G5:2 | G5:3 D5:1 | F#5:4")
    t = s.track("calm", "tune", -23, hall=0.4, stage=0.2, pan=-0.12, fx="hp:90 shelf:5000:-1")
    line(t, "cellos", tuneA, 0, 0.45, up=-12)
    line(t, "horns", tuneB.split("|D5:1.5 C5:.5 Bb4:2")[0], 16, 0.42, up=-12)
    line(t, "oboe", "r:32 | D5:1.5 C5:.5 Bb4:2 | C5:2 F5:2 | D5:1.5 C5:.5 Bb4:1 G4:1 | A4:3 D5:1 | F5:3 D5:1 | E5:2 G5:2 | G5:4 | F#5:4", 16, 0.42)

    t = s.track("tension", "gallop", -21.5, stage=0.3, pan=-0.1, fx="hp:120")
    figure(t, "violas spic", p, "0! . 0 1! . 1 2! . 0! . 0 1! . 1 2! 1", 57, v=0.65, length=0.8)
    t = s.track("tension", "low strings", -21.5, stage=0.25, pan=0.15, fx="hp:55")
    bassline(t, "cellos spic", p, "X..x..x.X..x..x^", 38, v=0.78, length=0.8)
    bassline(t, "bass spic", p, "X.......x.......", 28, v=0.8)
    t = s.track("tension", "piano octaves", -24, stage=0.2, pan=0.1, fx="hp:50 lp:5000")
    bassline(t, "piano", p, "X..x..x.x..x..x.", 26, v=0.6)
    t = s.track("tension", "pulse", -23, stage=0.1, fx="hp:36 lp:1800")
    bassline(t, seq_(cut=260, amt=2.2, dec=0.1, res=0.7, sub=0.6), p, "X.xx.xx.X.xx.xx.", 38, v=0.8, length=0.7)
    t = s.track("tension", "rope drum", -24.5, stage=0.4, pan=0.05, fx="hp:60 shelf:3000:3", sat=4)
    beat(t, "field drum", "x..o..o.x..o.-oo|x..o..o.x.-o.ooo", ALL, 0.6)
    beat(t, "snare", "....-..o....-.o-", span(9, 40), 0.5)
    t = s.track("tension", "shaker", -31, stage=0.15, pan=0.35, fx="hp:3500")
    beat(t, "shaker down", "x.o.x.o.x.o.x.o.", ALL, 0.6)
    t = s.track("tension", "violins", -26, hall=0.3, pan=-0.35, fx="hp:220")
    hold(t, "violins trem", p, 65, 81, 2, 0.35, bars=span(17, 40))
    figure(t, "violins pizz", p, "2! . . 3 . . 4 . 2 . . 3 . . 4 .", 62, span(9, 16), 0.6)

    sub, ens = kit(s)
    body = span(1, 30) + span(33, 40)
    beat(sub, "sub", "X.......x.....x.", body, 0.9)
    beat(ens, "ensemble", "X..x..x.X..x..x.|X..x..x.X..x.xxx", body, 0.85, spread=0.15)
    beat(ens, "low tom", "..o.oo.o..o.oo.o", body, 0.7, spread=0.3)
    t = s.track("battle", "rope snares", -22, stage=0.35, rm=0.2, pan=-0.05, fx="hp:140 shelf:3500:2", sat=7)
    beat(t, "snare", "x.ox.ox.X.ox.oxo|x.ox.ox.X.oxxxxx", body, 0.85)
    beat(t, "field drum", "X.......X.......", body, 0.9)
    t = s.track("battle", "timpani", -23.5, stage=0.35, fx="hp:40")
    tonic = [b for b, c in enumerate(p) if c.bass in (2, 9)]
    beat(t, "timp D", "X.....x.X.......", [b for b in tonic if p[b].bass == 2], 0.85)
    beat(t, "timp A", "X.....x.X.......", [b for b in tonic if p[b].bass == 9], 0.85)
    t = s.track("battle", "brass tune", -18.5, stage=0.35, hall=0.15, pan=0.08, fx="hp:90 peak:2800:1.5")
    line(t, "horns", tuneA, 0, 0.8)
    line(t, "trombones", tuneA, 0, 0.72, up=-12)
    line(t, "trumpets", tuneB, 16, 0.7)
    line(t, "horns", tuneB, 16, 0.8, up=-12)
    line(t, "trombones", tuneB, 16, 0.78, up=-12)
    line(t, "horns", "D5:3 F5:1 | Bb4:4 | E5:3 D5:1 | C5:4 | A4:3 G4:1 | F4:2 E4:2 | D4:2 G4:2 | B4:4", 32, 0.82)
    line(t, "trombones", "D4:3 F4:1 | Bb3:4 | E4:3 D4:1 | C4:4 | A3:3 G3:1 | F3:2 E3:2 | D3:2 G3:2 | B3:4", 32, 0.78)
    t = s.track("battle", "brass chorale", -22.5, stage=0.35, pan=-0.1, fx="hp:60")
    hold(t, "trombones", p, 45, 60, 2, 0.55, most=1)
    bassline(t, "tuba", p, "X=======x=======", 33, v=0.7)
    t = s.track("battle", "descant", -23, stage=0.3, hall=0.2, pan=-0.3, fx="hp:260")
    line(t, "violins", tuneB, 16, 0.75, up=0)
    figure(t, "violins spic", p, "2! . 3 4! . 3 2! 3 2! . 3 4! . 3 5! 4", 62, span(1, 16) + span(33, 40), 0.75, 0.8)
    t = s.track("battle", "running strings", -23.5, stage=0.3, pan=0.25, fx="hp:110")
    figure(t, "violas spic", p, "0! 1 2 0! 1 2 3! 2 0! 1 2 0! 1 2 3! 2", 57, v=0.75, length=0.8)
    figure(t, "cellos spic", p, "0! 0 0 1! 0 0 1! 0 0! 0 0 1! 0 0 1! 0", 43, v=0.75, length=0.8)
    t = s.track("battle", "organ", -25, hall=0.3, fx="hp:70 lp:5000")
    hold(t, "organ", p, 50, 72, 4, 0.7, bars=span(17, 32), most=2)
    t = s.track("battle", "crashes", -28.5, stage=0.3, fx="hp:350")
    beat(t, "crash", "x...............", [0, 8, 16, 24, 32], 0.75)
    for b in (8, 16, 24, 32, 40):
        rise(t, b, "2s", 0.55)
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
