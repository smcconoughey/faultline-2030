"""Six battle scores. All sit on the game's grid (108 bpm, forty bars), each
in three layers that play together: calm, tension over it, battle over
both. What tells the factions apart is mode, pulse and colour, never a
quoted anthem or folk tune.

  us       metal in D, minor third and flat fifth against a hook with a major
           third: guitars, bass, kit, boots and machines (band.py)
  china    machine metal on D E G A C, once on B: chords and tune in fourths,
           sixteenths with exact holes that count to seven against the four,
           sequenced bass before the guitars, motors, relays and a press
  ashfall  salvage metal in twelve-eight, limping 3+3+2+2+2; D minor with C sharp
           pushing up into it; dragged strings, bottleneck, oil drums (scrap.py)
  uk       dry metal in D dorian, 3+3+2 in everything: a riff that will not
           move over a bass that walks, two lead guitars in thirds, rope drum
           beside the kit, a limping diesel, an organ far behind
  russia   metal in B minor with a flat second, at half time: few notes, long
           slides, a press on the third beat, a tank engine (iron.py)
  nkorea   metal in E on the tritone and the flat second: one pulse of even
           eighths in unison, boots and hands on every beat, a siren (iron.py)
"""
import numpy as np

import band
import engine as E
import iron
import players as P
import scrap
from engine import Song
from players import DRUMS, beat, chords, hold, span

ALL = span(1, 40)


def us():
    """Groove metal by the clock. The riff leans on the seventh and the
    twelfth sixteenth, on C, F and G, and falls back to D; everything else,
    also the calm layer, is made from its rhythm.

      1-8    riff A, with a turn at the end      21-28  riff B, off the beat
      9-16   the riff under the hook             29-34  half time; the last bar stops
      17-20  boots and steel, then the bass      35-40  the hook again, all in"""
    s = Song(40, "United States")
    # Only the hardest hits reach these.
    s.top = {"calm": 0.4, "tension": 0.5, "battle": 0.55}
    A = "D = = d . d C = d d . F = . d d | D = = d . d C = . d G/ = = F = d"
    turn = "D = = d . d C = d d . F = . G Ab | G = = g . g F = . f C = c . c c"
    # Under the hook the same rhythm goes on, only the roots move.
    H = ("D = = d . d C = d d . D = . d d | D = = d . d C = . d G/ = = F = d | F = = f . f F = g g . G = . g g | D = = d . d C = . d A/ = = G = d |"
         "D = = d . d C = d d . D = . d d | D = = d . d C = . d F/ = = f . f | Ab = = ab . ab G = g g . g F = . f | D~& = = = = = = = . . . . . . . .")
    # Fives against the four of the boots: two chugs, a chord, a hole.
    B = ("d d D/ = . d d G = . d d Ab = . d | d d D/ = . d d C^ = . d d A = G = | d d D/ = . d d G = . d d Ab = . d | d d D/ = . d d F^ = . d d C^ = A = |"
         "bb bb Bb/ = . bb bb D^ = . bb bb C^ = . bb | bb bb Bb/ = . bb bb F^ = . bb bb D^ = C^ = | c c C/ = . c c G = . c c C^ = . c | c c C/ = . c c Bb = . A = G/ = E =")
    HALF = ("D/~& = = = = = = = = = = = = . d d | F~ = = = = = = = C~ = = = = = = = | G/~ = = = = = = = = = = = = . g g |"
            "Bb~ = = = = = = = C^~ = = = = = = = | D~ = = = = = = = = = = = = = = = | . . . . . . . . . . . . . . . .")
    R = ("D = = d d d C = d d . D = d d d | D = = d d d C = . d G/ = = F = d | F = = f f f F = g g . G/ = g g g | D = = d d d C = . d A/ = = G = d |"
         "Ab = = ab ab ab G = g g . g F = f f | C = = c . c C = Eb/ = = = . . . .")
    STOP = " | ".join(["." + " ." * 15] * 4)
    song = " | ".join([A, A, A, turn, H, STOP, B, HALF, R])
    riff_ = band.tab(song)
    low = band.tab(song, low="C1") + band.tab(
        "D = = . . . d d . . G/ = . . F = | D = = = . . F/ = . . . . . . . .", 18, "C1")
    low.sort(key=lambda h: h.at)
    hook = band.melody("A4:1.5 G4:.5 F#4:1/ D4:1 | C4:.5 D4:1.5 r:.5 D4:.5 F4:.5 G4:.5 | A4:1.5 C5:.5 B4:1 G4:1 | A4:3~ r:1 |"
                       "A4:1.5 G4:.5 F#4:1/ D4:1 | C4:.5 D4:1.5 r:.5 D4:.5 F4:.5 A4:.5 | C5:1.5 B4:1.5 A4:1 | D5:2~ r:2", 8)
    call = band.melody("r:.5 F4:.5 F4:.5 D4:2.5 | r:.5 F4:.5 G4:.5 Bb4:2.5 | r:.5 G4:.5 G4:.5 E4:2.5 | r:.5 G4:.5 Bb4:.5 C5:1.5 B4:.5 G4:.5", 24)
    wide = band.melody("A4:3~ G4:1 | A4:2 G4:1 E4:1 | B4:3~ A4:1 | D5:2 C5:2 | D5:4~", 28)
    back = band.melody("A4:1.5 G4:.5 F#4:1/ D4:1 | C4:.5 D4:1.5 r:.5 D4:.5 F4:.5 G4:.5 | A4:1.5 C5:.5 B4:1 G4:1 | A4:3~ r:1 | C5:1.5 B4:1.5 A4:1 | G4:1.5 E4:.5 Eb4:1/ r:1", 34)
    n = s.n
    # The harmony by half bars.
    roots = "D D D D D D D D D D D D D D D D  D D D G F G D A D D D F Ab G D D  D D D D D D D D  D D D D D D D D Bb Bb Bb Bb C C C C  D D D D D D D D D D D D  D D D G F G D A Ab G C C".split()

    def lay(t, x, at, g=1.0):
        """`x` ends up with its loudest 50 ms at `g`."""
        p = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
        t.add((x / p * 0.1 * g).astype(np.float32), at)

    # ---- calm: the machine idling. The riff's own rhythm, a long way down.
    t = s.track("calm", "idle pulse", -22.5, rm=0.06, stage=0.05, fx="hp:34 peak:250:-2")
    skel = band.tab(" | ".join([A.lower(), A.lower(), A.lower(), turn.lower(), H.lower().replace("~", ""), STOP, B.lower(), HALF.lower().replace("~", ""), R.lower()]))
    skel += band.tab("d . . d . d . . d d . f . . d . | d . . d . d . . . . . . . . . .", 18)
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
            tk.tremolo(r, b * 4, 2 if b % 1 or b in (29, 31) else 4, 0.36, 4, (0, 7))
        for i, m in enumerate((62, 60, 53, 55)):
            tk.string(m, 72 + i * 1.5 + 0.5, 1.4, 0.5, 0.0, s=2)
    band.players_(t, figure_, [(0, 71, "clean", 5, 0.0)], drive=1.3, dyn=0.2, noise=-55)
    band.echo(t, 0.75, 0.42, 5, 1500)
    t = s.track("calm", "plant", -31, width=1.3, hall=0.15, fx="hp:45 lp:5000:1")
    t.buf += E.bed(n, 90, 2600, 4, 4.5) * 0.6
    x = np.arange(n) / E.SR
    q = 2 * np.pi * np.round(E.hz(38) * n / E.SR) / n * np.arange(n)
    hum = (np.sin(q) + 0.5 * np.sin(2 * q + 1) + 0.35 * np.sin(3 * q) + 0.2 * np.sin(5 * q + 2) + 0.12 * np.sin(7 * q)) * (1 + 0.25 * np.sin(2 * np.pi * np.arange(n) / E.BEAT))
    t.buf += (hum * 0.16)[:, None].astype(np.float32)
    t.ride = s.curve([(0, 0), (14, 3), (16, 2), (16.2, -6), (18, -5), (20, -2), (28, 1), (32, 3), (33, 2), (33.2, -6), (34, -4), (36, 0)])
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
    body = span(1, 15) + span(21, 28) + span(35, 39)
    lean = band.give_way(s, [("....X.......X...", body), ("........X.......", span(29, 33)), ("....X.......xxXX", [7, 15, 27, 39])])
    t = s.track("tension", "kick", -22, fx="hp:34 peak:3800:7:0.8", bus="drums")
    beat(t, "kick", "X..x..X.x..X..x.|X..x..X...X..x.x", span(1, 8), 0.95)
    beat(t, "kick", "X..x..X.x..X..x.|X..x..X...X..x.x", span(9, 15), 0.95)
    beat(t, "kick", "X.......X.......|X.......X.....x.", span(16, 20), 0.95, gaps={15: 2, 19: 2})
    beat(t, "kick", "x.X....Xx.x.X..x", span(21, 28), 0.95)
    beat(t, "kick", "X.........x.....|X.......x.......", span(29, 34), 1.0)
    beat(t, "kick", "X.xx..X.xx.X..xx", span(35, 39), 0.95)
    beat(t, "kick", "X..x..X.X.......", [39], 1.0)
    t = s.track("tension", "snare", -23.5, rm=0.12, pan=-0.04, fx="hp:120", bus="drums")
    beat(t, "dry snare", "....X.......X...", body, 0.9)
    beat(t, "dry snare", "........X.......", span(29, 33), 0.95)
    beat(t, "dry snare", ".......-.-.....-|.........-....--", span(9, 15) + span(21, 28), 0.7)
    beat(t, "dry snare", "....X.......xxxX", [15], 0.9)
    beat(t, "dry snare", ".............xxX", [7, 27], 0.9)
    beat(t, "dry snare", "....X.......xxxX", [39], 0.9)
    t.ride = s.curve([(0, 0), (8, 0), (8.1, 1), (28, 1), (28.2, 2.5), (33, 2.5), (33.2, 2), (39.9, 2)])
    t = s.track("tension", "hats", -30.5, pan=0.28, fx="hp:3500 shelf:9000:-2", rm=0.05)
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", span(1, 8) + span(35, 39), 0.8)
    beat(t, "hat machine", "x-o-x-o-x-o-x-ox", span(9, 16) + span(21, 28), 0.8, gaps={15: 2})
    beat(t, "hat loose", "x...x...x...x...", span(29, 33), 0.7, choke=0.25)
    t = s.track("tension", "column", -27, stage=0.12, fx="hp:55 low:95:-4 shelf:1800:3")
    beat(t, "boots left", "x.......x.......", span(1, 40), 0.9, -0.15)
    beat(t, "boots right", "....x.......x...", span(1, 40), 0.9, 0.15)
    t.ride = s.curve([(0, 0), (15.9, 0), (16, 4), (20, 4), (20.1, 0), (28, 0), (28.1, 2), (33, 2), (33.1, 5), (34, 5), (34.1, 0)])
    t = s.track("tension", "bass guitar", -21, fx="hp:30:3", bus="low")
    band.bassist(t, low, 11, 0.72)
    s.bus("tension", "low", drive=0, press=0.2, duck=7.0)
    t = s.track("tension", "chugs", -22.3, rm=0.05, fx="hp:95 peak:170:-2:1 peak:2200:-2:0.8")
    under = [band.Hit(h.at, min(h.dur, 0.5), h.root - (12 if h.root > 46 else 0), True, h.marks + ("" if h.mute else "!")) for h in riff_]
    band.players_(t, lambda tk: tk.play(under, 0.8, 2.3), [(-1, 21, "knife", 1, 1.0), (1, 22, "knife", 2, -1.0)])
    t.ride = lean
    t = s.track("tension", "sequence", -27, pan=0.0, stage=0.08, fx="hp:180 lp:4500:1")
    seq16 = band.moved(band.tab(" | ".join(["d d^ d, d! d^ d, f/ d d! d^/ d, d c^ d! d, d^"] * 40)), roots, per=2)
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
    # Each time the riff comes back it is a little bigger.
    back_ = lean * s.curve([(0, -1), (8, -1), (8.1, -0.5), (16, -0.5), (16.1, 0.8), (28, 0.8), (28.2, -1.5), (33, -1.5), (33.2, 1.2), (39.9, 1.2)])
    t.ride = back_
    t = s.track("battle", "second pair", -24, rm=0.04, fx="hp:110 peak:2100:-1:0.8")

    def second(tk):
        tk.play(full, 0.85, 2.4)
        tk.tremolo(50, 128, 4, 0.7, 8, (0, 7))
        tk.scrape(66 if tk.push > 0 else 78, 2, 0.6)
        tk.scrape(134.5, 1.5, 0.8, False)
        for b in (4, 4.5, 5, 6, 6.5):
            tk.dead(b * 4 + 1, 0.45)
    band.players_(t, second, [(-0.85, 33, "knife", 6, -2.0), (0.85, 34, "knife", 7, 2.0)], chord=(0, 7, 12, 19))
    t.ride = back_
    t = s.track("battle", "hook", -23.5, stage=0.16, rm=0.1, width=0.8, fx="hp:220 lp:2600:2 peak:1800:-3:0.8")
    tune = hook + call + wide + back
    band.players_(t, lambda tk: band.sing(tk, tune, 0.85), [(-0.35, 41, "lead", 8, 0.0), (0.35, 42, "lead", 9, 3.0)], dyn=0.15)
    t = s.track("battle", "hook synth", -26.5, stage=0.14, fx="hp:120 lp:2200:2")
    t.buf += band.lead_synth(n, tune, 1100)
    t = s.track("battle", "big kick", -23, fx="hp:32 peak:3200:6:0.8", bus="drums")
    beat(t, "kick big", "X...o...X...o...", span(1, 8), 0.95)
    beat(t, "kick big", "X.......X.......", span(9, 16) + span(21, 28), 0.95, gaps={15: 2})
    beat(t, "kick big", "X...x...X...x...", span(17, 20), 1.0, gaps={19: 2})
    beat(t, "kick big", "X.........x.....", span(29, 33), 1.0)
    beat(t, "kick big", "X.......X.......", [33], 1.0)
    beat(t, "kick long", "X.ooX.ooX.ooX.oo", span(35, 38), 0.8)
    beat(t, "kick big", "X..x..X.X.X.....", [39], 1.0)
    t = s.track("battle", "gated snare", -18.7, rm=0.06, fx="hp:110 peak:2600:-1.5:0.8", bus="drums")
    beat(t, "rim snare", "....X.......X...", body, 1.0)
    beat(t, "rim snare", "........X.......", span(29, 33), 1.0)
    beat(t, "rim snare", "....X...........", [15], 1.0)
    beat(t, "rim snare", ".............xXX", [7, 27], 0.95)
    beat(t, "rim snare", "....X.......xxXX", [39], 0.95)
    t.ride = s.curve([(0, 0), (8, 0), (8.1, 1), (28, 1), (28.2, 2.5), (33, 2.5), (33.2, 2), (39.9, 2)])
    t = s.track("battle", "toms", -23.5, rm=0.08, fx="hp:42", bus="drums")
    beat(t, "tom 18", "........X.xx....", [15, 39], 0.95, -0.35)
    beat(t, "tom 22", "............X.xX", [15], 1.0, 0.3)
    beat(t, "tom 22", "X.....x.X.....xx", span(18, 19), 0.9, 0.2)
    beat(t, "tom 22", "X.....x.X...x.x.", span(29, 33), 0.8, 0.25)
    beat(t, "tom 18", "..x..xx...x..x..", span(21, 28), 0.55, -0.3)
    t = s.track("battle", "trash", -26.3, stage=0.1, fx="hp:450 peak:2200:-4:0.6 shelf:7000:1")
    beat(t, "china", "x...............", [0, 8, 20, 28, 34], 0.95, 0.3)
    beat(t, "china", "x...............", [4, 12, 24, 30, 32, 38], 0.7, -0.35)
    beat(t, "trash", "x...x...x...x...", span(1, 8) + span(21, 28), 0.6, 0.4, choke=0.3)
    beat(t, "trash", "x.x.x.x.x.x.x.x.", span(35, 39), 0.62, 0.4, choke=0.2)
    beat(t, "hat loose", "x...x...x...x...", span(9, 15), 0.7, 0.35, choke=0.22)
    t = s.track("battle", "column beside the road", -24.5, stage=0.1, fx="hp:50 low:95:-4 shelf:1800:4")
    beat(t, "boots left", "X.......X.......", span(1, 40), 0.95, -0.3)
    beat(t, "boots right", "....X.......X...", span(1, 40), 0.95, 0.3)
    beat(t, "clapping", "....x.......x...", span(17, 20) + span(33, 34), 0.8)
    t.ride = s.curve([(0, -3), (15.9, -3), (16, 2.5), (20, 2.5), (20.1, -3), (28, -3), (28.1, -1), (33, -1), (33.1, 3.5), (34, 3.5), (34.1, -3)])
    t = s.track("battle", "forge", -26, rm=0.15, stage=0.12, fx="hp:100 peak:2500:-3:0.7")
    beat(t, "forge", "....X.......X...", span(17, 20), 0.9, -0.15, gaps={19: 2})
    beat(t, "clank", "....x.......x...", span(9, 15) + span(35, 39), 0.7, -0.3)
    beat(t, "anvil", "..x...x...x...x.", span(21, 28), 0.5, 0.45)
    beat(t, "rail", "x...............", [0, 20, 34], 0.9)
    t = s.track("battle", "stabs", -26.5, rm=0.05, fx="hp:180 lp:3500:1")
    for h in band.only(riff_, (3, 4), (7, 8), (25, 28), (37, 39)):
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
    "cn step left": lambda: P.Made(*[band.boots(70, 0.0045, 1.0, 0, i + 40, 0.35) for i in range(4)], lead=0.06),
    "cn step right": lambda: P.Made(*[band.boots(70, 0.0045, 1.0, 1, i + 40, 0.35) for i in range(4)], lead=0.06),
    "cn step far": lambda: P.Made(*[band.boots(70, 0.007, 0.12, i % 2, i + 60) for i in range(4)], lead=0.06),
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
    beat(t, "cn step far", "x...x...x...x...", ALL, 0.85)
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
    beat(t, "cn step left", "X.......X.......", ALL, 0.95, -0.12)
    beat(t, "cn step right", "....X.......X...", ALL, 0.95, 0.12)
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
    beat(t, "cn step left", "X.......X.......", ALL, 0.95, -0.3)
    beat(t, "cn step right", "....X.......X...", ALL, 0.95, 0.3)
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
    s.top = {"calm": 0.55, "tension": 0.5, "battle": 0.55}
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
    # The strokes of the engine need more room than the others leave.
    s.top = {"calm": 0.55, "tension": 0.5, "battle": 0.55}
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
    """The heaviest and the slowest: half time, guitars down to B, minor with
    a flat second. A chord falls on the one and rings, the snare and a press
    slam into the hole on the third beat, two notes pull it round again.

      1-8    riff A, few notes, long slides      23-26  boots, hammer and press alone
      9-16   the same weight under the hook      27-34  the hook again, tracks under it
      17-22  the tracks: chords land on three    35-40  riff A bare, then the long fall"""
    s = Song(40, "Russia")
    s.top = {"calm": 0.4, "tension": 0.5, "battle": 0.55}
    # Before the snare and before the next bar everything lets go.
    one, two = "B/! = = = = = = . . . . . b . C .", "B! = = = = . . . . . D = = = C ."
    A = [one, two, one, "E! = = = = = D . . . C! = = = = ."]
    turn = [one, two, "G/! = = = = = F# . . . E = = = D .", "C~! = = = = = = = . . . . . . . ."]
    H = [one, two, "G/! = = = = = = . . . . . g . A .", "F#! = = = = . . . . . A = = = G .", "E/! = = = = = = . . . . . e . F# .",
         "C! = = = = . . . . . A = = = G .", "D! = = = = = = . . . . . E = = .", "F#! = = = = = = . . . . . f# . G ."]
    # The tracks roll and the chord comes down with the snare.
    T = ["b . b b b . b b C! = = = = = = =", "b . b b b . b b B! = = = = = D =", "b . b b b . b b C! = = = = = = =", "b . b b b . b b E! = = = D = = =",
         "b . b b b . b b C! = = = = = = =", "G! = = = F# = = = E = = = D = C ."]
    STOP = ["." + " ." * 15] * 4
    R = ["B/! = = = b . b . . b b . b b C .", "B! = = = b . b . . . D = = = C .", "G/! = = = g . g . . g g . g g A .", "F#! = = = f# . f# . . . A = = = G .",
         "E/! = = = e . e . . e e . e e F# .", "C! = = = c . c . . . A = = = G .", "D! = = = d . d . . d d . E = = .", "F#! = = = = = = . . . . . f# . G ."]
    fall = ["C! = = = = = = . . . . . C! = = =", "C~! = = = = = = = = = = = . . . ."]
    song = A + turn + H + T + STOP + R + A + fall
    assert len(song) == 40
    song = " | ".join(song)
    riff_ = band.tab(song, low="B1")
    deep = sorted(band.tab(song, low="B0") + band.tab("B~! = = = = = = = . . . . . . . . | " + STOP[0] + " | B~! = = = = = = . . . . . b . C . | D! = = = = = = . . . . . . . . .", 22, "B0"),
                  key=lambda h: h.at)
    # The strokes that are dragged: (beat, root, beats, path) from B1 up.
    pull = [(0.08, -3), (0.5, 0), (0.95, 0), (1.12, -2), (1.5, -2)]
    drags = [(b * 4 + 2.5, 38, 1.24, pull) for b in (1, 5, 9, 27, 35)] + [(b * 4 + 2.5, 36, 1.24, [(0.08, 4), (0.5, 0), (0.85, 0), (1.2, -1)]) for b in (3, 37)]
    drags += [(b * 4 + 1.5, r, 2.4, [(0.06, 7), (0.5, 0)]) for b, r in ((16, 36), (17, 35), (18, 36), (19, 40), (20, 36))]
    dives = [(39 * 4 + 3, 36, 1.0, [(0.05, 12), (0.95, -1)])]
    gone_ = {b * 4 + q for b in (1, 5, 9, 27, 35) for q in (2.5, 3.5)} | {b * 4 + 2.5 for b in (3, 37)}
    hook = band.melody("D5:3/ C5:1 | B4:3~ r:1 | D5:1.5 C5:.5 B4:1 A4:1 | F#4:3~ r:1 | G4:1.5/ A4:.5 B4:2~ | C5:3~ B4:1 | A4:1 G4:1 F#4:1 E4:1/ | F#4:3~ r:1", 8)
    back = band.melody("D5:3/ C5:1 | B4:3~ r:1 | D5:1.5 C5:.5 B4:1 A4:1 | F#4:3~ r:1 | G4:1.5/ A4:.5 B4:2~ | C5:3~ B4:1 | A4:1 B4:1 D5:1 E5:1/ | F#5:3~ r:1", 26)
    last = band.melody("r:4 | r:2.5 D5:1/ C5:.5 | B4:3~ r:1 | E5:1.5/ D5:.5 C5:2~", 34)
    n = s.n

    # ---- calm: the engine idling, a hammer in the next hall
    t = s.track("calm", "engine", -27, stage=0.06, fx="hp:42 lp:1100:1")
    x = np.arange(n) / E.BAR
    rev = np.interp(x, [0, 7, 7.6, 8, 15, 15.7, 16, 16.5, 21, 21.8, 22, 26, 26.6, 27, 33, 33.8, 34, 38, 39.4, 40], [0, 0, 5, 0, 0, 7, 0, 3, 3, 8, 0, 0, 7, 3, 3, 8, 0, 0, 5, 0])
    y = iron.diesel(rev, 35, 1, 0.5)
    t.buf += np.stack([y, np.roll(y, 40)], 1) * 0.1
    t.ride = s.curve([(0, -1), (7, 0), (8, -2), (15, 0), (16, 1), (21, 2), (22, 0), (26, 1), (27, -1), (34, -1), (39, 1)])
    t = s.track("calm", "low line", -22.8, stage=0.08, rm=0.05, fx="hp:36 peak:250:-2")
    skel = [band.Hit(h.at, h.dur, h.root, h.mute, h.marks.replace("~", "")) for h in sorted(band.tab(song, low="B1") + [band.Hit(h.at, h.dur, h.root + 12, h.mute, h.marks) for h in band.only(deep, (23, 26))], key=lambda h: h.at)]
    for h in skel:
        if h.at in gone_ and h.at % 4 == 3.5:
            h.marks += "/"
    sweep = s.curve([(0, -3), (8, 0), (16, 3), (22, -3), (26, 3), (34, -2)])
    y = band.acid(n, skel, 1.0 * sweep, 1.8, 0.30, 1.2, 1.9, 0.0, 0.92, glide=0.11)
    g = band.amp(y, "grind", 0.5, gated=False, noise=-90, dyn=0.3, cab=5)
    y = y + 0.5 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y, y], 1)
    t = s.track("calm", "hammer far off", -27.5, stage=0.3, vast=0.12, fx="hp:40 lp:1500:1")
    beat(t, "thump", "x...............", ALL, 0.8)
    beat(t, "clank", "........x.......", span(1, 21) + span(23, 38), 0.55, 0.15, 0.9)
    t = s.track("calm", "column far off", -29, stage=0.3, hall=0.15, fx="hp:50")
    beat(t, "boots far", "x.......x.......", ALL, 0.85, step=0.88)
    t.ride = s.curve([(0, -3), (8, 0), (16, 2), (22, 3), (26, 0), (34, -2)])
    t = s.track("calm", "links", -33, stage=0.15, rm=0.1, pan=0.25, fx="hp:250 lp:5000:1")
    beat(t, "link", "x...o...x...o...", span(1, 16) + span(35, 38), 0.5)
    beat(t, "link", "x.oox.oox.oox.oo", span(17, 21) + span(27, 34), 0.5)
    t = s.track("calm", "guitar through a wall", -24.5, stage=0.18, hall=0.14, pan=-0.12, width=1.3, fx="hp:180 lp:1300:2 peak:600:3:0.8")

    def far(tk):
        for at, r, d, path in [q for q in drags if q[0] < 32 or 64 <= q[0] < 88 or q[0] > 136] + dives:
            iron.drag(tk, r + 12, at, d + 0.3, path, 0.6, (0, 7))
        for b, r in ((0, 47), (2, 47), (4, 47), (6, 55), (7, 48), (34, 47), (36, 47), (38, 48)):
            tk.string(r, b * 4, 2.4, 0.5, 0.0, s=1)
        band.sing(tk, hook + back, 0.62)
    band.players_(t, far, [(0, 71, "clean", 5, 0.0)], drive=1.5, dyn=0.2, noise=-55)
    band.echo(t, 1.0, 0.4, 4, 1300)
    t = s.track("calm", "hull", -28.5, hall=0.4, stage=0.2, width=1.2, fx="hp:70 lp:3500:1")
    for b, d, m, a, z, k in ((3, 3, 40, 3, -2, 1), (12, 4, 35, 0, 5, 2), (19, 3, 43, 0, -5, 3), (24, 4, 38, 4, -3, 4), (31, 3, 40, 0, 3, 5), (38, 4, 47, 0, -12, 6)):
        iron.place(t, iron.groan(d, m, ((0, a), (0.35, a), (0.8, z), (1, z)), k), b * 4 + 1, 0.8)
    for b, d, k in ((7, 1.1, 1), (15, 1.3, 2), (21, 0.9, 3), (23, 1.0, 4), (25, 1.0, 5), (33, 1.2, 6)):
        iron.place(t, band.hydraulic(d, k), b * 4 + 2, 0.55)
    for b, p in ((1, -.5), (5, .5), (10, .3), (17, -.4), (22, .4), (28, -.5), (36, .5)):
        P.drum("rail").play(t, b * 4 + 2, 0.5, p, 0.63)
    t = s.track("calm", "swells", -30.5, hall=0.3, fx="hp:150 lp:4500:1")
    for b, d in ((8, 3), (16, 4), (22, 2), (26, 4), (34, 2), (40, 3)):
        iron.place(t, band.backwards(P.drum("china").xs[3], d), b * 4 - d, 0.8)

    # ---- tension: the weight begins to move
    main = span(1, 22) + span(27, 39)
    t = s.track("tension", "kick", -21.5, fx="hp:32 peak:3500:7:0.8", bus="drums")
    heavy = ["X.....x.....X.X.", "X.....x...X...X."]
    beat(t, "deep kick", "|".join(heavy + [heavy[0], "X.....X...X...x."] + heavy + ["X.....X...X...X.", "X..............."]), span(1, 8), 0.95)
    beat(t, "deep kick", "|".join(heavy * 3 + ["X.....x.....X...", heavy[0]]), span(9, 16), 0.95)
    beat(t, "deep kick", "|".join(["X.xxX.xxX.....x."] * 5 + ["X...X...X...X.X."]), span(17, 22), 0.95)
    beat(t, "deep kick", "X...............", span(23, 26), 0.95)
    beat(t, "deep kick", "|".join(["X...x.xx.xx.xxX.", "X...x.xx..X...X."] * 3 + ["X...x.xx.xx.X...", heavy[0]]), span(27, 34), 0.95)
    beat(t, "deep kick", "|".join(heavy + [heavy[0], "X.....X...X...x.", "X...........X...", "X..............."]), span(35, 40), 0.95)
    t = s.track("tension", "snare", -22.8, rm=0.12, fx="hp:95", bus="drums")
    beat(t, "great snare dry", "........X.......", main, 0.95)
    beat(t, "great snare dry", "............X.xX", [39], 0.9)
    t = s.track("tension", "hats", -30, pan=0.28, fx="hp:2500 shelf:9000:-1", rm=0.06)
    beat(t, "hat loose", "x...x...x...x...", span(1, 8) + span(35, 38), 0.75, choke=0.28)
    beat(t, "hat loose", "x...o...x...o...", span(9, 16), 0.7, choke=0.2)
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", span(17, 21) + span(27, 34), 0.8)
    t = s.track("tension", "column", -25.5, stage=0.14, fx="hp:42 shelf:1800:3")
    beat(t, "great left", "X...............", ALL, 0.95, -0.12)
    beat(t, "great right", "........X.......", ALL, 0.95, 0.12)
    t.ride = s.curve([(0, -4), (21.9, -4), (22, 4), (26, 4), (26.1, -5), (38, -4), (39, 0)])
    stay = [h for h in deep if h.at not in gone_]
    t = s.track("tension", "bass guitar", -20.5, fx="hp:35:3", bus="low")
    band.bassist(t, stay, 11, 0.74, more=lambda tk: [iron.drag(tk, r - 12, at, d, path) for at, r, d, path in drags[:7] + dives + [(94.0, 28, 2.0, [(0.1, 0), (1.4, -5), (2, -5)])]])
    t = s.track("tension", "growl", -23.5, stage=0.05, fx="hp:50 lp:3500:1", bus="low")
    iron.growler(t, [h for h in riff_ if not h.mute] + [band.Hit(h.at, h.dur, h.root + 12, h.mute, h.marks) for h in band.only(deep, (23, 26))], 0.8, cut=330, snap=2.0, yaw=0.4, rate=0.5, drive=3.0, rasp=0.45)
    s.bus("tension", "low", drive=0, press=0.2, duck=7.0)
    t = s.track("tension", "chugs", -22.5, rm=0.05, fx="hp:78 peak:150:-2:1 peak:2200:-2:0.8")
    under = iron.pump(riff_)
    band.players_(t, lambda tk: tk.play(under, 0.82, 1.9, 0.85), [(-1, 21, "knife", 1, 1.0), (1, 22, "knife", 2, -1.0)])
    t = s.track("tension", "gears", -29, stage=0.08, fx="hp:120 lp:3500:1")
    cog = band.only(band.tab(" | ".join(["b! . . c . . b . . d . . b! . c ."] * 40), low="B1"), (9, 16), (27, 34))
    y = band.acid(n, cog, s.curve([(8, -5), (15, 3), (26, -2), (33, 5)]), 2.8, 0.14, 2.4, 2.4, 0.4, 0.8, up=12)
    t.buf += np.stack([y, np.roll(y, 420) * 0.8], 1)
    t = s.track("tension", "press", -27, stage=0.22, rm=0.12, fx="hp:80 peak:2400:-3:0.7")
    beat(t, "clank", "........x.......", span(9, 22) + span(27, 34), 0.7, -0.15)
    beat(t, "hammer", "........X.......", span(23, 25), 0.95)
    for b, k in ((3, 1), (7, 2), (15, 3), (22, 4), (23, 5), (24, 6), (25, 7), (33, 8), (37, 9)):
        iron.place(t, band.hydraulic(0.95, k), b * 4 + 2 - 0.92 * E.SR / E.BEAT, 0.65)
    t = s.track("tension", "tracks", -28.5, stage=0.12, rm=0.08, pan=-0.2, fx="hp:200 lp:7000:1")
    beat(t, "link", "x.ooxoooxoooxo-o|xoooxoooxo-oxooo", span(17, 21) + span(27, 34), 0.65, spread=0.25)
    t = s.track("tension", "low toms", -25, rm=0.1, fx="hp:40", bus="drums")
    beat(t, "tom 22", "..........xx....|............x...", span(1, 7) + span(35, 38), 0.85, step=0.84)
    beat(t, "tom 22", "........X..x..xx", [7, 15], 0.9, step=0.84)
    beat(t, "tom 22", "........x..xx.xx", [21, 25], 0.9, step=0.84, gaps={25: 1})
    t = s.track("tension", "air", -30.5, stage=0.15, fx="hp:250 peak:2200:-3:0.7")
    for b, d in ((8, 4), (16, 2), (26, 4), (34, 2), (40, 4)):
        t.add(E.riser(d, 250, 4500, b), b * 4 - d)

    # ---- battle: the wall falls
    s.bus("battle", "drums", drive=2.4, mix=0.5)
    lie = [h for h in riff_ if h.at not in gone_]
    t = s.track("battle", "wall", -20.8, rm=0.03, fx="hp:62 peak:130:-2:1.1 peak:2100:-1.5:0.8")

    def wall(tk):
        tk.play(lie, 0.94, 2.0, 0.85)
        for at, r, d, path in drags[:7]:
            iron.drag(tk, r, at, d, path, 0.95)
    band.players_(t, wall, [(-1, 31, "wall", 3, 2.0), (1, 32, "wall", 4, -1.5)], hp=95, box=dict(bottom=94))
    t.ride = s.curve([(0, 0), (34, 0), (34.1, 1.5), (39, 1.5), (40, 0)])
    t = s.track("battle", "second pair", -23.5, rm=0.04, fx="hp:85 peak:2100:-1:0.8")

    def second(tk):
        tk.play([h for h in lie if h.at not in {b * 4 + 2 for b in range(16, 21)}], 0.86, 1.9, 0.85)
        for at, r, d, path in drags + dives:
            iron.drag(tk, r, at, d, path, 0.9)
        tk.scrape(86 if tk.push > 0 else 102, 2, 0.6)
        tk.scrape(30, 2, 0.7, False)
    band.players_(t, second, [(-0.8, 33, "knife", 6, -2.5), (0.8, 34, "wall", 7, 2.5)], chord=(0, 7, 12, 19), drive=0.8, hp=105, box=dict(bottom=96))
    t.ride = s.curve([(0, 0), (34, 0), (34.1, 1.5), (39, 1.5), (40, 0)])
    t = s.track("battle", "hook", -23.2, stage=0.18, rm=0.1, width=0.8, fx="hp:200 lp:2400:2 peak:1800:-3:0.8")
    tune = hook + back + last
    band.players_(t, lambda tk: band.sing(tk, tune, 0.88), [(-0.35, 41, "lead", 8, 0.0), (0.35, 42, "lead", 9, 4.0)], dyn=0.15)
    t = s.track("battle", "hook synth", -26.5, stage=0.14, fx="hp:90 lp:1900:2")
    t.buf += band.lead_synth(n, tune, 900, square=0.0, glide=0.06)
    t = s.track("battle", "growl of the wall", -22.5, fx="hp:46 lp:4500:1", bus="low")
    iron.growler(t, [h for h in lie if not h.mute], 0.95, cut=460, snap=2.6, yaw=0.5, rate=0.5, drive=3.6, rasp=0.6)
    t.ride = s.curve([(0, 0), (34, 0), (34.1, 2), (39, 2), (40, 0)])
    s.bus("battle", "low", drive=0, press=0.25, duck=7.0)
    t = s.track("battle", "big kick", -21.5, fx="hp:30 peak:3000:6:0.8", bus="drums")
    beat(t, "deep kick big", "X...........X...|X.........X.....", span(1, 7) + span(35, 38), 1.0)
    beat(t, "deep kick big", "X...........X...|X.........X.....", span(9, 16), 1.0)
    beat(t, "deep kick big", "X.......X.......", [7] + span(17, 26), 1.0, gaps={7: 2})
    beat(t, "deep kick big", "X.....x.....X...|X.....x...X.....", span(27, 34), 1.0)
    beat(t, "deep kick big", "X...........X...|X...............", span(39, 40), 1.0)
    t = s.track("battle", "great snare", -19.0, rm=0.05, fx="hp:85 peak:2600:-1.5:0.8", bus="drums")
    beat(t, "great snare", "........X.......", main, 1.0)
    beat(t, "great snare", "............X.xX", [39], 0.95)
    t = s.track("battle", "toms", -23, rm=0.08, fx="hp:38", bus="drums")
    beat(t, "tom 22", "..........Xx....|............X...", span(1, 7) + span(9, 15) + span(35, 38), 0.95, 0.25, 0.80)
    beat(t, "tom 18", "........X..X....", [7, 15], 1.0, -0.3, 0.86)
    beat(t, "tom 22", "..............XX", [7, 15], 1.0, 0.3, 0.80)
    beat(t, "tom 22", "X.....x.........|X...........x.x.", span(23, 25), 0.9, 0.25, 0.80)
    beat(t, "tom 18", "..........x.x.xx", span(27, 34), 0.7, -0.3, 0.86)
    beat(t, "tom 18", "........X.Xx....", [39], 1.0, -0.3, 0.86)
    t = s.track("battle", "trash", -25.8, stage=0.1, fx="hp:400 peak:2200:-4:0.6 shelf:7000:2")
    beat(t, "china", "x...............", [0, 8, 16, 18, 20, 26, 30, 34, 35, 36, 37, 38], 0.95, 0.3, 0.92)
    beat(t, "china", "........x.......", [3, 7, 12, 17, 19, 32], 0.75, -0.35, 0.92)
    beat(t, "trash", "x...x...x...x...", span(1, 7) + span(27, 34), 0.62, 0.4, 0.9, choke=0.4)
    beat(t, "trash", "x.o.x.o.x.o.x.o.", span(35, 38), 0.7, 0.4, 0.9, choke=0.4)
    beat(t, "trash", "x.......x.......", span(9, 16), 0.6, 0.4, 0.9, choke=0.4)
    t = s.track("battle", "column beside the road", -23.5, stage=0.12, fx="hp:40 shelf:1800:3")
    beat(t, "great left", "X...............", ALL, 1.0, -0.25)
    beat(t, "great right", "........X.......", ALL, 1.0, 0.25)
    t.ride = s.curve([(0, -7), (21.9, -7), (22, 4), (26, 4), (26.1, -8), (38, -7), (39, 0)])
    t = s.track("battle", "forge", -24.5, rm=0.15, stage=0.12, fx="hp:80 peak:2500:-3:0.7")
    beat(t, "hammer", "........X.......", span(23, 25), 1.0, -0.1)
    beat(t, "forge", "........X.......", main, 0.85, 0.1, 0.8)
    beat(t, "rail", "x...............", [0, 16, 22, 24, 26, 34], 0.9, 0, 0.63)
    t = s.track("battle", "tracks", -27.5, stage=0.1, rm=0.05, fx="hp:180 lp:7000:1")
    beat(t, "link", "X.xxX.xxX.xxX.xx", span(17, 21) + span(27, 34), 0.7, spread=0.4)
    for b, d, m, a, z, k in ((17, 2, 47, 0, 5, 11), (19, 2, 47, 7, 0, 12), (25, 2, 43, 7, -5, 13), (38, 4, 47, 5, -12, 14)):
        iron.place(t, iron.groan(d, m, ((0, a), (0.3, a), (0.8, z), (1, z)), k), b * 4 + 2 if d == 2 else b * 4 + 4, 0.7)
    t = s.track("battle", "drops", -25.5, fx="hp:28 lp:120", bus="drums")
    for b in (0, 8, 16, 22, 26, 34, 38):
        P.drum("sub").play(t, b * 4, 1.0, step=0.84)
    t = s.track("battle", "air", -29.5, stage=0.1, fx="hp:250 peak:2200:-3:0.7")
    for b, d in ((8, 2), (22, 2), (26, 4), (34, 1), (40, 2)):
        iron.place(t, band.backwards(P.drum("china").xs[5], d, 1.0), b * 4 - d, 1.0)
    return s


# --------------------------------------------------------------------------

def nkorea():
    """One pulse of even eighths from the first bar to the last, guitar, bass
    and synth in unison, boots and hands on every beat, nothing pushed and
    nothing late. The notes are the tritone and the lowered second of E.

      1-8    the unison, a square of beats      25-28  boots and hands alone, the siren;
      9-16   the hook over it                          then the bass takes up the pulse
      17-24  the same stamp a step higher       29-36  the hook again, everything on it
             every two bars                     37-40  the unison bare, all at once"""
    s = Song(40, "North Korea")
    s.top = {"calm": 0.4, "tension": 0.5, "battle": 0.55}
    A = "E E Bb E | F E Bb E | E E Bb E | B Bb F E"
    turn = "E E Bb E | F E Bb E | G G F F | Bb Bb Bb Bb"
    H = "E E Bb Bb | E E F F | E E E E | E E E E | G G G G | G G F F | E E E F | E E Bb B"
    G = "F F B F | F F B F | G G Db G | G G Db G | A A Eb A | A A Eb A | Bb Bb E Bb | B B B B"
    R = "E E Bb Bb | E E F F | E E E E | E E E E | G G G G | G G F F | E E Bb Bb | Bb Bb B B"
    end = "E E Bb E | F E Bb E | E E Bb E | B Bb F F"
    rest = " | ".join(["r r r r"] * 4)
    beats = " | ".join([A, turn, H, G, rest, R, end]).replace("|", " ").split()
    assert len(beats) == 160

    def tune_(low):
        out = []
        for i in range(0, 160, 32):
            out += [h for h in iron.pulse(" ".join(b if b != "r" else "E" for b in beats[i:i + 32]), low, bar=i // 4) if not 96 <= h.at < 112]
        return out
    riff_, deep = tune_("E2"), tune_("E1")
    entry = [band.Hit(104 + i / 2, 0.25, 28, True, "!" if i % 2 == 0 else "") for i in range(16)]
    deep = sorted(deep + entry, key=lambda h: h.at)
    hook = band.melody("B4:1 B4:1 Bb4:2 | G4:1 G4:1 F4:2 | E4:1 F4:1 G4:1 Bb4:1 | B4:4 | D5:1 D5:1 B4:2 | Bb4:1 G4:1 F4:2 | G4:1 F4:1 E4:1 F4:1 | E4:4", 8)
    climb = band.melody("C5:4 | B4:4 | D5:4 | Db5:4 | E5:4 | Eb5:4 | F5:4 | F#5:4", 16)
    back = band.melody("B4:1 B4:1 Bb4:2 | G4:1 G4:1 F4:2 | E4:1 F4:1 G4:1 Bb4:1 | B4:4 | D5:1 D5:1 B4:2 | Bb4:1 G4:1 F4:2 | G4:1 F4:1 E4:1 G4:1 | Bb4:2 B4:2", 28)
    n = s.n
    main = span(1, 24) + span(29, 40)

    # ---- calm: an empty square and a machine that does not stop
    t = s.track("calm", "pulse", -22.5, rm=0.05, stage=0.05, fx="hp:34 peak:260:-2")
    skel = [band.Hit(h.at, 0.5, h.root, h.mute, h.marks) for h in sorted(riff_ + [band.Hit(96 + i / 2, 0.5, 40, True, "!" if i % 2 == 0 else "") for i in range(32)], key=lambda h: h.at)]
    sweep = s.curve([(0, -5), (8, -2), (16, 0), (24, 4), (24.2, -4), (28, -1), (36, 3), (40, -4)])
    y = band.acid(n, skel, 0.9 * sweep, 1.6, 0.07, 0.9, 1.8, 0.5, 0.62)
    z = band.acid(n, skel, 0.7, 0.3, 0.09, 0.0, 1.0, 0.0, 0.8, up=-12)
    g = band.amp(y, "grind", 0.5, gated=False, noise=-90, dyn=0.3, cab=5)
    y = y + 0.35 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y + 0.75 * z, y + 0.75 * z], 1)
    t = s.track("calm", "drill far off", -26.5, stage=0.3, hall=0.15, fx="hp:50")
    beat(t, "drill far", "x...x...x...x...", ALL, 0.85)
    t.ride = s.curve([(0, -3), (8, -1), (16, 1), (24, 3), (28, 1), (28.2, -2)])
    t = s.track("calm", "hands far off", -31, stage=0.35, hall=0.2, fx="hp:300 lp:2600:1")
    beat(t, "massed hands", "x...x...x...x...", span(17, 36), 0.6)
    band.echo(t, 0.5, 0.35, 2, 1800)
    t = s.track("calm", "loom", -33, stage=0.12, pan=0.3, fx="hp:500 lp:6000:1 peak:2400:-3:0.7")
    beat(t, "loom", "x.o.x.o.x.o.x.o.", span(1, 24) + span(29, 40), 0.6)
    beat(t, "stamp", "x...............", span(2, 24, 2) + span(30, 40, 2), 0.7, -0.5, choke=0.2)
    t = s.track("calm", "voice of the machine", -24.5, stage=0.2, hall=0.15, fx="hp:170 lp:1700:2")
    t.buf += band.lead_synth(n, hook + [(at, d, m - 12, k) for at, d, m, k in climb] + back, 520, square=0.5, glide=0.012, env=0.8)
    band.echo(t, 0.5, 0.35, 5, 1400)
    t = s.track("calm", "guitar through a wall", -28.5, stage=0.2, hall=0.1, pan=-0.25, fx="hp:220 lp:1500:2")

    def far(tk):
        for h in riff_:
            if not h.mute and h.at % 1 == 0:
                tk.string(h.root + 12, h.at, 0.9, 0.7, 0.3, s=1)
    band.players_(t, far, [(0, 71, "clean", 5, 0.0)], drive=1.4, dyn=0.2, noise=-55, loose=0.6)
    band.echo(t, 0.5, 0.4, 3, 1300)
    t = s.track("calm", "loudspeakers", -32.5, pan=0.2, stage=0.35, vast=0.1, fx="hp:300 lp:2400")
    for b, d, m, k in ((3, 5, 76, 1), (12, 6, 70, 2), (22, 6, 77, 3), (26, 4, 76, 4), (35, 5, 71, 5)):
        iron.place(t, iron.howl(d, m, k), b * 4 + 2, 0.7)
    band.echo(t, 0.75, 0.45, 3, 1800)
    t = s.track("calm", "siren far off", -31, vast=0.3, hall=0.2, fx="hp:180 lp:1300:2")
    iron.place(t, band.siren(16, 164.8, 466.2, 1.0), 80, 1.0)
    iron.place(t, band.siren(12, 164.8, 392, 1.0), 98, 0.7)
    t = s.track("calm", "swells", -31, hall=0.3, fx="hp:200 lp:5000:1")
    for b, d in ((8, 4), (16, 2), (24, 4), (28, 2), (36, 2), (40, 4)):
        iron.place(t, band.backwards(P.drum("china").xs[3], d), b * 4 - d, 0.8)

    # ---- tension: the pulse gets a body
    t = s.track("tension", "kick", -22, fx="hp:36 peak:3800:7:0.8", bus="drums")
    beat(t, "pile", "X...X...X...X...", main, 0.95)
    beat(t, "pile", "X...X...X.......", [27], 0.95)
    t = s.track("tension", "snare", -25, rm=0.08, pan=-0.05, fx="hp:150", bus="drums")
    beat(t, "tin snare dry", "o...o...o...o...", span(9, 16) + span(29, 36), 0.9)
    beat(t, "tin snare dry", "x.ooxooox.ooxxxx", [3, 7, 15, 39], 0.85)
    beat(t, "tin snare dry", "x.oox.oox.oox.oo", span(17, 24) + span(37, 39), 0.8)
    t = s.track("tension", "hats", -31, pan=0.3, fx="hp:3500 shelf:9000:-2", rm=0.04)
    beat(t, "hat machine", "x.x.x.x.x.x.x.x.", span(1, 16) + span(37, 40), 0.8)
    beat(t, "hat machine", "x-o-x-o-x-o-x-o-", span(17, 24) + span(29, 36), 0.8)
    t = s.track("tension", "drill", -24.5, stage=0.1, fx="hp:55 shelf:1800:3")
    beat(t, "drill left", "X.......X.......", ALL, 0.95, -0.12)
    beat(t, "drill right", "....X.......X...", ALL, 0.95, 0.12)
    t.ride = s.curve([(0, -3), (23.9, -4), (24, 4), (28, 4), (28.1, -5), (36, -4), (39, -3)])
    t = s.track("tension", "hands", -27.5, stage=0.15, rm=0.1, fx="hp:300 lp:6000:1")
    beat(t, "massed hands", "X...X...X...X...", ALL, 0.85)
    band.echo(t, 0.5, 0.22, 1, 2200)
    t.ride = s.curve([(0, -2), (23.9, -2), (24, 3), (28, 3), (28.1, -3), (39, -2)])
    t = s.track("tension", "bass guitar", -20.5, fx="hp:32:3", bus="low")
    band.bassist(t, deep, 11, 0.70, mute=1.4, length=0.8)
    s.bus("tension", "low", drive=0, press=0.25, duck=7.0)
    t = s.track("tension", "unison synth", -23, stage=0.04, fx="hp:70 lp:4500:1")
    even = [band.Hit(h.at, 0.5, h.root, h.mute, "!" if not h.mute else "") for h in riff_]
    y = band.acid(n, even, s.curve([(0, 0), (16, 2), (24, 8), (28, 0), (36, 5), (39, 3)]), 2.6, 0.06, 1.6, 2.8, 0.5, 0.55)
    y2 = band.acid(n, even, 1.6 * s.curve([(0, 0), (24, 5), (28, 0), (36, 4)]), 2.0, 0.05, 1.2, 2.4, 0.0, 0.5, up=12)
    t.buf += np.stack([y + 0.4 * y2, y + 0.4 * np.roll(y2, 330)], 1)
    t = s.track("tension", "chugs", -22.3, rm=0.04, fx="hp:95 peak:2200:-2:0.8")
    under = [band.Hit(h.at, 0.5, h.root, True, h.marks) for h in riff_]
    band.players_(t, lambda tk: tk.play(under, 0.84, 3.0, 0.62, chug=(0, 12)), [(-1, 21, "knife", 1, 0.0), (1, 22, "knife", 2, 0.0)], loose=0.7)
    t = s.track("tension", "alarm", -28.5, stage=0.1, rm=0.05, fx="hp:200 lp:2600:1")
    t.buf += band.lead_synth(n, [(at, d, m - 12, k) for at, d, m, k in climb], 800, square=0.5, glide=0.012)
    t.ride = s.curve([(0, 0), (16, -4), (24, 3), (25, 0)])
    t = s.track("tension", "stamps", -27.5, stage=0.15, rm=0.12, fx="hp:120 peak:2400:-3:0.7")
    beat(t, "stamp", "x.......x.......", main, 0.8, 0.25)
    beat(t, "pipe", "..o...o...o...o.", span(9, 16) + span(29, 36), 0.6, -0.4, 1.122, choke=0.1)
    t = s.track("tension", "low toms", -26, rm=0.08, fx="hp:50", bus="drums")
    beat(t, "tom 22", "x.x.x.x.x.x.x.x.", span(17, 24), 0.8)
    beat(t, "tom 22", "x.x.x.x.x.x.xxxx", [7, 15, 27], 0.9)
    t = s.track("tension", "air", -30.5, stage=0.15, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((8, 2), (16, 2), (24, 8), (28, 4), (36, 2)):
        t.add(E.riser(d, 300, 6000, b), b * 4 - d)

    # ---- battle: everything on the same stroke
    s.bus("battle", "drums", drive=2.4, mix=0.5)
    t = s.track("battle", "wall", -21.3, rm=0.03, fx="hp:85 peak:165:-2:1.1 peak:2100:-1.5:0.8")
    band.players_(t, lambda tk: tk.play(riff_, 0.92, 3.0, 0.66, chug=(0, 12)), [(-1, 31, "wall", 3, 0.0), (1, 32, "wall", 4, 0.0)], chord=(0, 12), loose=0.7)
    t = s.track("battle", "tritones", -24.5, rm=0.04, fx="hp:110 peak:2100:-1:0.8")

    def sour(tk):
        tk.play([h for h in riff_ if not 64 <= h.at < 96 and not h.at >= 112 + 32], 0.86, 2.8, 0.66, chug=(0, 6))
        for i in range(64, 96):
            r = next(h.root for h in riff_ if h.at == i)
            for q in range(4):
                tk.play([band.Hit(i + q / 4, 0.25, r, True, "!" if q == 0 else "")], 0.8, 3.2, 0.7, chug=(0, 6))
        for i in range(144, 160):
            r = next(h.root for h in riff_ if h.at == i)
            tk.tremolo(r + 12, i, 1, 0.75, 4, (0, 6))
    band.players_(t, sour, [(-0.8, 33, "knife", 6, 0.0), (0.8, 34, "knife", 7, 0.0)], chord=(0, 6, 12), loose=0.8)
    t = s.track("battle", "hook", -23.5, stage=0.12, rm=0.08, width=0.8, fx="hp:220 lp:2800:2 peak:1800:-3:0.8")
    tune = hook + climb + back
    band.players_(t, lambda tk: band.sing(tk, tune, 0.88, hold_=0.9), [(-0.35, 41, "lead", 8, 0.0), (0.35, 42, "lead", 9, 0.0)], dyn=0.15, loose=1.0)
    t = s.track("battle", "hook synth", -24.8, stage=0.1, fx="hp:150 lp:3000:2")
    t.buf += band.lead_synth(n, tune, 1500, square=0.5, glide=0.008)
    t.buf += 0.5 * band.lead_synth(n, back, 2200, square=0.25, glide=0.008, up=0)
    t = s.track("battle", "big kick", -22.5, fx="hp:34 peak:3200:6:0.8", bus="drums")
    beat(t, "pile big", "X...X...X...X...", main, 1.0)
    beat(t, "pile big", "X...X...X.......", [27], 1.0)
    t = s.track("battle", "snare", -20.3, rm=0.05, fx="hp:130 peak:2600:-1.5:0.8", bus="drums")
    beat(t, "tin snare", "X...X...X...X...", span(9, 24) + span(29, 40), 0.95)
    beat(t, "tin snare", "..--..--..--..--", span(17, 24), 0.9)
    beat(t, "tin snare", "..oo..oo..oo..oo", span(33, 36), 0.85)
    beat(t, "tin snare", "xxxxxxxxxxxxxxxx", [7, 27, 39], 0.8, gaps={27: 3})
    t = s.track("battle", "toms", -24, rm=0.08, fx="hp:45", bus="drums")
    beat(t, "tom 22", "X...X...X...X...", span(17, 24), 0.95, 0.3, 1.06)
    beat(t, "tom 18", "..x...x...x...x.", span(17, 24), 0.9, -0.3, 1.06)
    beat(t, "tom 22", "X.X.X.X.X.X.XXXX", [15, 23], 1.0, 0.2, 1.06)
    t = s.track("battle", "trash", -26.8, stage=0.08, fx="hp:450 peak:2200:-4:0.6 shelf:7000:1")
    beat(t, "china", "x...............", [0, 8, 12, 16, 18, 20, 22, 28, 32, 36], 0.9, 0.3)
    beat(t, "trash", "x...x...x...x...", span(1, 8) + span(29, 40), 0.62, 0.4, choke=0.2)
    beat(t, "hat loose", "x.x.x.x.x.x.x.x.", span(9, 24), 0.62, 0.35, choke=0.12)
    t = s.track("battle", "drill beside the square", -23.5, stage=0.1, fx="hp:50 shelf:1800:3")
    beat(t, "drill left", "X.......X.......", ALL, 1.0, -0.3)
    beat(t, "drill right", "....X.......X...", ALL, 1.0, 0.3)
    t.ride = s.curve([(0, -5), (23.9, -6), (24, 4), (28, 4), (28.1, -7), (39, -5)])
    t = s.track("battle", "massed hands", -24.5, stage=0.12, rm=0.12, fx="hp:260 lp:7000:1")
    beat(t, "massed hands", "X...X...X...X...", ALL, 1.0)
    band.echo(t, 0.5, 0.25, 2, 2400)
    t.ride = s.curve([(0, -2), (23.9, -4), (24, 3), (28, 3), (28.1, -4), (39, -2)])
    t = s.track("battle", "stamps", -26, rm=0.12, stage=0.12, fx="hp:110 peak:2500:-3:0.7")
    beat(t, "stamp", "X...x...X...x...", main, 0.9, -0.2)
    beat(t, "anvil", "..x...x...x...x.", span(17, 24) + span(33, 36), 0.5, 0.45)
    beat(t, "forge", "X...............", [0, 8, 16, 24, 26, 28, 36], 0.9, 0.0, 1.1)
    t = s.track("battle", "stabs", -26, rm=0.05, fx="hp:160 lp:3800:1")
    for h in riff_:
        if not h.mute and h.at % 1 == 0 and (h.at < 32 or h.at >= 144):
            t.add(band.stab(h.root + 12, 0.24, (0, 6, 12), 2100, 3, 0.12) * 0.5, h.at)
    for b in (8, 16, 24, 28, 36):
        t.add(band.stab(40, 0.6, (0, 12, 18, 24), 2200, 5) * 0.8, b * 4)
    t = s.track("battle", "siren", -26.5, vast=0.15, stage=0.2, fx="hp:230 lp:2200:2")
    iron.place(t, band.siren(16, 164.8, 466.2, 1.0), 80, 0.8)
    iron.place(t, band.siren(16, 164.8, 466.2, 1.0), 96, 1.0)
    t = s.track("battle", "drops", -25, fx="hp:28 lp:120", bus="drums")
    for b in (0, 8, 16, 24, 28, 36):
        P.drum("sub").play(t, b * 4, 1.0, step=1.122)
    t = s.track("battle", "air", -29.5, stage=0.1, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((8, 1), (16, 2), (24, 4), (28, 2), (36, 1), (40, 2)):
        iron.place(t, band.backwards(P.drum("china").xs[5], d, 1.0), b * 4 - d, 1.0)
    return s


FACTIONS = {"us": us, "china": china, "ashfall": ashfall, "uk": uk, "russia": russia, "nkorea": nkorea}
