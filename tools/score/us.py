"""United States: groove metal by the clock, D minor. A riff that leans on
the seventh, the thirteenth and the fifteenth sixteenth, and a tune that
climbs a fifth and walks back down.

   1-8   the riff                       37-44  half time, long chords and toms
   9-16  the tune over it               45-48  bass, hats and steel alone
  17-24  verse: sequencer and chugs     49-52  the climb
  25-28  boots and steel, a hole        53-60  the tune a third higher
  29-36  the tune in two voices         61-64  the riff, stops
                                       65-68  the column alone: the file begins here"""
import numpy as np

import band
import engine as E
import front
import players as P
import rig
from engine import Song
from players import beat, span
from rig import lay

BARS = 68
A = ["D! = = d . d D! = . d d . F! = G! =", "D! = = d . d C! = . c c . Ab! = G! =", "D! = = d . d D! = . d d . F! = G! =", "Bb_! = = bb_ . bb_ C! = . c c . Eb! = F! ="]
TURN = "Bb_! = = bb_ . bb_ C! = . c Eb! . F! . G! ."
H = ["D! = = d . d d . D! = . d d . d d", "D! = = d . d d . C! = . c c . c c", "Bb_! = = bb_ . bb_ bb_ . Bb_! = . bb_ bb_ . bb_ bb_", "C! = = c . c c . C! = . c E! = C! =",
     "D! = = d . d d . D! = . d d . d d", "F! = = f . f f . F! = . f G! = F! =", "Bb_! = = bb_ . bb_ Bb_! . C! = = c . c C! .", "D~! = = = = = = = . . d d D! . D! ."]
V = ["d! . d d . d d . d! . d d . d F! =", "d! . d d . d d . Ab! = G! = . d d .", "d! . d d . d d . d! . d d . d F! =", "c! . c c . c c . c! . c Eb! = = D! =",
     "d! . d d . d d . d! . d d . d F! =", "d! . d d . d d . Ab! = G! = . d d .", "bb_! . bb_ bb_ . bb_ bb_ . c! . c c . c c .", "D! . . D! . . D! . C! = C! = . . . ."]
REST = "." + " ." * 15
BREAK = ["D~! = = = = = = = = = = = . . . .", REST, "D~! = = = = = = = . . . . . . . .", ". . . . . . . . d d d d . . . ."]
HALF = ["D~! = = = = = = = = = = = C! = = =", "D! = = = = = . . Ab! = = = G! = = =", "Bb_~! = = = = = = = = = = = C! = = =", "Eb! = = = = = . . D! = = = C! = = =",
        "D~! = = = = = = = = = = = C! = = =", "D! = = = = = . . Ab! = = = G! = = =", "Bb_! = = = = = . . C! = = = = = = =", "D/! = = = = = = = = = . . d d d d"]
CLIMB = [REST] * 4 + ["d . d . d . d . d . d . d . d .", "f . f . f . f . f . f . f . f .", "g . g . g . g . g . g . g . g .", "ab! ab ab ab ab! ab ab ab C! . C! . C! . . ."]
TAIL = [A[0], A[1], "Bb_! = = bb_ . bb_ Bb_! = . bb_ bb_ . C! = Eb! =", "D! . . D! . . D! . . . . . . . d d"]

TUNE = "D4:1 A4:1.5/ G4:.5 F4:1 | G4:1.5 F4:.5 D4:1 C4:1 | D4:1 Bb4:1.5/ A4:.5 F4:1 | G4:3~ r:1 | D4:1 A4:1.5/ G4:.5 F4:1 | A4:1.5 C5:.5 A4:1 G4:1 | F4:1 G4:1 A4:.5 Bb4:.5 C5:1 | D5:3~ r:1"
LAST = "D4:1 A4:1.5/ G4:.5 F4:1 | G4:1.5 F4:.5 D4:1 C4:1 | D4:1 Bb4:1.5/ A4:.5 F4:1 | G4:2 C5:1.5 Bb4:.5 | A4:1 D5:1.5/ C5:.5 A4:1 | C5:1.5 A4:.5 F4:1 A4:1 | Bb4:1 A4:.5 Bb4:.5 C5:1 E5:1 | D5:3~ r:1"


P.DRUMS.update({
    "us rim": lambda: P.Made(*band.snares(1.04, 205, 1.7, 0.12, 0.08, 2.4, rattle=0.35, tone=0.35, ring=0.075, seed=61)),
})


def score(low):
    """The riffs of the first sixty-four bars."""
    t = lambda cells, bar, by=0: rig.up(band.tab(" | ".join(cells), bar, low), by)
    return (t(A + A[:3] + [TURN], 0) + t(H, 8) + t(V, 16) + t(BREAK, 24) + t(H[:7] + ["D~! = = = = = = = D! . D! . . . . ."], 28) + t(HALF, 36) + t(CLIMB, 44) + t(H, 52, 3) + t(TAIL, 60))


def us():
    s = Song(BARS, "United States")
    # A dead room, nearly none at all, and the tightest guitars of the six.
    s.space = dict(secs=0.16, lo=300, hi=7000, much=-13, pre=3, shut=0.09)
    s.shape = ((60, 1), (150, 0), (400, -1.5), (3000, 1), (9000, 0))
    s.form = s.curve([(0, 0), (15.9, 0), (16, -2), (23.9, -1.5), (24, -8.5), (26, -8.5), (27.7, -5), (28, 0), (36, 0), (36.1, 1), (43.9, 1), (44, -7), (48, -6.5), (51.9, -1), (52, 0.5), (60, 0.5), (60.1, 0), (63.9, 0), (64, -2), (65.9, -1.5), (66, -4), (67.9, -3)])
    s.start = 64
    s.gap([4, 5, 20, 21], ("column", "boots", "snare", "rimshot", "bass guitar"))
    riff = score("C2")
    tune = band.melody(TUNE, 8) + band.melody(TUNE, 28) + band.melody(LAST, 52, 3)
    two = rig.third(band.melody(TUNE, 28)) + rig.third(band.melody(LAST, 52), (0, 2, 3, 5, 7, 8, 10), 2)
    two = [(a, d, m + (3 if a >= 208 else 0), k) for a, d, m, k in two]
    n = s.n

    calm(s, riff, tune)
    tension(s, riff)
    battle(s, riff, tune, two)
    return s


def calm(s, riff, tune):
    """The machine idling: the riff's rhythm a long way down, the tune
    through a wall, a column far off."""
    n = s.n
    t = s.track("calm", "pulse", -21, rm=0.05, stage=0.04, fx="hp:30 peak:300:-2")
    skel = []
    for h in riff:
        if h.at * 4 % 2 == 0 or not h.mute:
            skel.append(band.Hit(h.at, 0.25, h.root, True, "!" if not h.mute else ""))
    for b in (25, 27, 44, 45, 46, 47):
        skel += band.tab("d! . . d . d d . . d d . d . d .", b)
    skel.sort(key=lambda h: h.at)
    sweep = s.curve([(0, -3), (8, 1), (16, 4), (23, 6), (24, -4), (28, 1), (36, -2), (44, -4), (51, 7), (52, 2), (60, 0)])
    y = band.acid(n, skel, 1.15 * sweep, 2.6, 0.09, 1.8, 2.2, 0.45, 0.72)
    z = band.acid(n, skel, 0.8, 0.4, 0.10, 0.0, 1.0, 0.0, 0.9, up=-12)
    g = band.amp(y, "grind", 0.6, gated=False, noise=-90, dyn=0.3, cab=5)
    y = y + 0.5 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y + 0.9 * z, y + 0.9 * z], 1)
    t = s.track("calm", "heart", -24, rm=0.05, fx="hp:32 lp:2500:1")
    beat(t, "kick", "X.......x.......", span(1, 24) + span(29, 48) + span(53, 63), 0.6)
    beat(t, "tom 22", "........x.......", span(37, 44), 0.5)
    t = s.track("calm", "column far off", -23.5, stage=0.25, hall=0.15, fx="hp:50")
    beat(t, "boots far", "x...x...x...x...", span(1, 68), 0.85)
    t.ride = s.curve([(0, -3), (8, -1), (16, 0), (24, 4), (28, 0), (36, -2), (44, 3), (52, 0), (60, -1)])
    t = s.track("calm", "shop floor", -29, stage=0.15, rm=0.1, fx="hp:120 lp:8000:1 peak:2400:-3:0.7")
    beat(t, "hat machine", "o.-.o.-.o.-.o.--", span(1, 24) + span(29, 36) + span(45, 64), 0.7, 0.4)
    beat(t, "clank", "....o.......x...", span(9, 24) + span(29, 36) + span(53, 60), 0.6, -0.25, choke=0.3)
    beat(t, "pipe", "..........-...-.", span(17, 24) + span(45, 52), 0.6, 0.5)
    t = s.track("calm", "guitar through a wall", -22.5, stage=0.18, hall=0.12, pan=-0.12, width=1.3, fx="hp:200 lp:1700:2 peak:700:2:0.8")

    def far(tk):
        band.sing(tk, tune, 0.6)
        for h in band.only(riff, (1, 8), (61, 64)):
            if not h.mute:
                tk.string(h.root + 12, h.at, h.dur + 0.3, 0.6, 0.3, s=1)
        for b, r in ((36, 50), (38, 58), (39, 51), (40, 50), (42, 58), (43, 50)):
            tk.tremolo(r, b * 4, 4 if b not in (38, 42) else 3, 0.36, 4, (0, 7))
        for b in (45, 47):
            for i, m in enumerate((62, 65, 69, 67)):
                tk.string(m, b * 4 + i * 0.75, 1.2, 0.5, 0.0, s=2)
    band.players_(t, far, [(0, 71, "clean", 5, 0.0)], kind="seven", drive=1.3, dyn=0.2, noise=-55)
    band.echo(t, 0.75, 0.42, 5, 1500)
    t = s.track("calm", "plant", -30, width=1.3, hall=0.12, fx="hp:40 lp:5000:1")
    t.buf += E.bed(n, 90, 2600, 4, 4.5) * 0.6
    x = np.arange(n)
    q = 2 * np.pi * np.round(E.hz(38) * n / E.SR) / n * x
    hum = (np.sin(q) + 0.6 * np.sin(2 * q + 1) + 0.35 * np.sin(3 * q) + 0.2 * np.sin(5 * q + 2) + 0.12 * np.sin(7 * q)) * (1 + 0.25 * np.sin(2 * np.pi * x / E.BEAT))
    t.buf += (hum * 0.16)[:, None].astype(np.float32)
    t.ride = s.curve([(0, 0), (22, 2), (24, 4), (27.7, 4), (28, -3), (36, 1), (44, 4), (52, -4), (52.1, -9), (60, -9), (60.1, -2)])
    t = s.track("calm", "steel and air", -28, hall=0.35, stage=0.25, width=1.2, fx="hp:150 lp:6500:1 peak:2200:-3:0.7")
    for b, k, p in ((3, "rail", -.5), (6, "pipe", .5), (10, "rail", .3), (14, "pipe", -.4), (19, "rail", .5), (24, "rail", 0), (25, "pipe", .5), (26, "rail", -.5), (27, "pipe", .2),
                    (31, "pipe", -.6), (34, "rail", .5), (38, "rail", -.3), (41, "pipe", .4), (45, "rail", 0), (46, "pipe", -.5), (47, "rail", .4), (56, "pipe", .5), (62, "rail", -.4)):
        P.drum(k).play(t, b * 4 + (1.5 if b % 2 else 2.75), 0.55, p)
    for b, d, k in ((7, 0.9, 1), (15, 0.7, 2), (23, 1.3, 3), (26, 0.9, 4), (35, 0.8, 5), (43, 1.2, 6), (48, 0.8, 7), (59, 0.8, 8)):
        lay(t, band.hydraulic(d, k, k % 2), b * 4 + 2, 0.5)


def tension(s, riff):
    """The rhythm section: kit, bass, column, sequencer, one pair of
    guitars held under the palm."""
    n = s.n
    groove, march, hook = span(1, 7) + span(61, 63), span(25, 28), span(9, 15) + span(29, 35) + span(53, 59)
    t = s.track("tension", "kick", -20.5, fx="hp:32 peak:62:2:1 peak:3800:6:0.8", bus="drums")
    beat(t, "kick", "X..x.xX..xx.X.X.", groove, 0.95)
    beat(t, "kick", "X..x.xX..xX.X.X.", [7], 0.95)
    beat(t, "kick", "X..x..x.X.x..x.x", hook, 0.95)
    beat(t, "kick", "X...X...X...X...", span(17, 23) + span(49, 51), 0.95)
    beat(t, "kick", "X.......X.......", span(25, 27) + span(45, 48), 0.95)
    beat(t, "kick", "X.........x.....|X.....x.......x.", span(37, 44), 1.0)
    beat(t, "kick", "X..x....X...x.x.", [15, 59], 0.95)
    beat(t, "kick", "X..x....X.X.....", [35], 0.95)
    beat(t, "kick", "X..X..X.X.X.....", [23], 1.0)
    beat(t, "kick", "X...X...X.X.X...", [51], 1.0)
    beat(t, "kick", "X..X..X.........", [63], 1.0)
    t = s.track("tension", "snare", -22, rm=0.10, pan=-0.04, fx="hp:110 peak:190:2:1", bus="drums")
    body = groove + hook + span(17, 23)
    beat(t, "dry snare", "....X.......X...", body, 0.9)
    beat(t, "dry snare", ".......-.-.....-|.........-....--", span(5, 7) + hook, 0.7)
    beat(t, "dry snare", "........X.......", span(37, 43), 1.0)
    beat(t, "dry snare", "....X.....x.xxXX", [7, 15], 0.9)
    beat(t, "dry snare", "....X...X.X.xX..", [35], 0.95)
    beat(t, "dry snare", "............xxXX", [23, 43, 59], 0.9)
    beat(t, "dry snare", "--o-o-oxoxxxX...", [27], 0.9)
    beat(t, "dry snare", "x...x...x...x...", [48, 49], 0.75)
    beat(t, "dry snare", "x.x.x.x.x.x.x.x.", [50], 0.85)
    beat(t, "dry snare", "xxxxxxxxX.X.X...", [51], 0.95)
    beat(t, "dry snare", "............xxXX", [63], 0.85)
    beat(t, "dry snare", "....X.......X...|....X.....x.xxXX", [66, 67], 0.95)
    t = s.track("tension", "hats", -28.5, pan=0.28, fx="hp:3000 shelf:9000:-2", rm=0.05)
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", groove + [7], 0.8)
    beat(t, "hat loose", "x...x...x...x...", hook + span(37, 44), 0.75, choke=0.3)
    beat(t, "hat machine", "xoxoxoxoxoxoxoxo", span(17, 23) + span(45, 52), 0.8, gaps={51: 3})
    t = s.track("tension", "column", -20.5, stage=0.05, fx="hp:50 peak:110:3:0.8 shelf:1800:3")
    beat(t, "platoon left", "x.......x.......", span(1, 68), 0.95, -0.15)
    beat(t, "platoon right", "....x.......x...", span(1, 68), 0.95, 0.15)
    t.ride = s.curve([(0, 0), (8, -2), (16, -1), (23.9, 0), (24, 6), (27.7, 6), (28, -3), (36, -1), (44, 5), (48, 4), (52, -4), (60, 0), (63, 3)])
    t = s.track("tension", "bass guitar", -18.5, fx="hp:30:3 peak:90:3:0.9", bus="low")
    deep = score("C1") + band.tab("D! = = d . d D! = . d d . F! = G! = | D! = = d . d C! = . c c . Ab! = G! =", 44, "C1") * 1 + band.tab(
        "D! = = d . d D! = . d d . F! = G! = | D! = = d . d C! = . c c . Ab! = G! =", 46, "C1") + band.tab("D! = = . . . d d . . D! = . . C! = | D! = = . . . . . D! = = = . . . .", 25, "C1")
    deep += band.tab("D! = = d . d D! = . d d . F! = G! = | D! = = d . d D! . D! . . . . . . .", 66, "C1")
    band.bassist(t, sorted(deep, key=lambda h: h.at), 11, 0.68)
    s.bus("tension", "low", drive=0, press=0.2, duck=5.0)
    t = s.track("tension", "chugs", -21.5, rm=0.04, fx="hp:80")
    lean = band.give_way(s, [("....X.......X...", body), ("........X.......", span(37, 43))], 2.5)
    under = [band.Hit(h.at, min(h.dur, 0.5), h.root, h.mute or h.dur < 0.6, h.marks) for h in riff]
    rig.wall(t, under, ((-1, "knife", 1.0), (1, "knife", -1.0)), 0.85, first=0)
    t.ride = lean
    t = s.track("tension", "sequence", -24, stage=0.06, fx="hp:150 lp:5200:1")
    cell = "d . d^ d d, . c^ d d . a d, f . g d,"
    seq = band.tab(" | ".join([cell] * 8), 16) + band.tab(" | ".join([cell] * 8), 44)
    seq = [band.Hit(h.at, h.dur, h.root + (0 if h.at < 196 else 3 if h.at < 200 else 5 if h.at < 204 else 6), h.mute, h.marks) for h in seq if not 92 <= h.at < 96 and not 206 <= h.at < 208]
    arp = "d d^ a d^ f^ d^ a d^ d d^ a d^ f^ d^ a c^"
    seq += [band.Hit(h.at, h.dur, h.root + 3, h.mute, h.marks) for h in band.tab(" | ".join([arp] * 7), 52)]
    seq.sort(key=lambda h: h.at)
    y = band.acid(n, seq, s.curve([(16, -3), (22, 6), (24, 0), (44, -6), (51, 8), (52, 3), (59, 5)]), 3.4, 0.11, 2.6, 2.6, 0.0, 0.6, up=12)
    t.buf += np.stack([y, np.roll(y, 420) * 0.85], 1)
    t = s.track("tension", "steelwork", -26, stage=0.2, rm=0.12, fx="hp:90 peak:2400:-3:0.7")
    beat(t, "clank", "....x.......x...", span(25, 28) + span(45, 50), 0.85, -0.2, gaps={27: 2})
    beat(t, "pipe", "......x.........|..........x..o..", span(25, 28) + span(45, 50), 0.8, 0.35, gaps={27: 2})
    beat(t, "rail", "x...............", [0, 8, 24, 28, 36, 44, 52, 60], 0.8, 0.2)
    t = s.track("tension", "low toms", -23.5, rm=0.1, fx="hp:42", bus="drums")
    beat(t, "tom 22", "x.....x.x.......|x.....x.....x.x.", span(37, 44), 0.85)
    beat(t, "tom 18", "........o.x.x.xx", [15], 0.9)
    beat(t, "tom 22", "........x...x...", [25, 26], 0.8)
    t = s.track("tension", "air", -28, stage=0.15, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((8, 2), (24, 2), (28, 4), (36, 2), (52, 8), (68, 2)):
        t.add(E.riser(d, 300, 6000, b), b * 4 - d - (1 if b in (28, 52) else 0))
    for b, d, k in ((24, 0.9, 11), (26, 0.7, 12), (44, 1.0, 13), (46, 0.8, 14)):
        lay(t, band.hydraulic(d, k), b * 4 + 2, 0.7)


def battle(s, riff, tune, two):
    """The wall: four guitars, the tune, the big kit."""
    n = s.n
    groove, hook = span(1, 7) + span(61, 63), span(9, 15) + span(29, 35) + span(53, 59)
    body = groove + hook + span(17, 23)
    lean = band.give_way(s, [("....X.......X...", body), ("........X.......", span(37, 43)), ("X.......X.......", span(25, 27))], 2.5)
    size = s.curve([(0, 0), (8, -0.5), (16, -1), (24, 0), (28, 0), (36, 1), (44, 0), (52, 0.5), (60, 1)])
    # What stands in front: the column, close by.
    t = s.track("battle", "boots", -16, fx="hp:58 peak:2500:3:0.7", sat=4)
    beat(t, "platoon left", "X.......X.......", span(1, 68), 1.0, -0.12)
    beat(t, "platoon right", "....X.......X...", span(1, 68), 1.0, 0.12)
    t.ride = s.curve([(0, 1), (7.9, 1), (8, 0), (24, 0), (24.1, 1), (27.9, 1), (28, -0.5), (36, 0), (52, -1), (60, 1)])
    under = band.give_way(s, [("X...X...X...X...", span(1, 68))], 3.0, 0.10)
    t = s.track("battle", "wall", -18.5, fx="hp:78 peak:430:-3:0.8 peak:2800:2.5:0.9")
    rig.wall(t, riff, ((-1, "wall", 1.0), (1, "wall", -1.0)), 0.95, 1.1, first=2, length=0.7, loose=1.4,
             more=lambda p: [p.tremolo(r, b * 4, d, 0.8, 4, False) for b, r, d in ((37, 50, 1.5), (41, 50, 1.5))])
    front.aside(t, under)
    t.ride = lean * size
    t = s.track("battle", "second pair", -24, fx="hp:95")
    rig.wall(t, riff, ((-0.7, "knife", -2.0), (0.7, "knife", 2.0)), 0.9, 1.2, high=1.5, first=4)
    front.aside(t, under)
    t.ride = lean * size
    t = s.track("battle", "noises", -25, rm=0.05, fx="hp:150")

    def noise(tk):
        tk.scrape(109.5, 2.0, 0.8, tk.push > 0)
        tk.scrape(94.5, 1.4, 0.6)
        tk.scrape(206.6, 1.3, 0.8, False)
        for b in (31, 63):
            tk.dead(b * 4 + 2.5, 0.5)
            tk.dead(b * 4 + 2.75, 0.4)
    band.players_(t, noise, [(-0.8, 33, "knife", 6, -2.0), (0.8, 34, "knife", 7, 2.0)])
    t = s.track("battle", "tune", -19.5, stage=0.14, rm=0.08, width=0.8, fx="hp:200 lp:4200:2 peak:1500:2:0.8")
    band.players_(t, lambda tk: band.sing(tk, tune, 0.85), [(-0.4, 41, "lead", 8, 0.0), (0.4, 42, "lead", 9, 3.0)], kind="seven", dyn=0.15)
    t = s.track("battle", "second voice", -23, stage=0.14, rm=0.08, fx="hp:220 lp:4000:2")
    band.players_(t, lambda tk: band.sing(tk, two, 0.8), [(0.65, 43, "lead", 10, 2.0), (-0.65, 44, "lead", 11, -2.0)], kind="seven", dyn=0.15)
    t = s.track("battle", "tune synth", -23, stage=0.12, fx="hp:100 lp:3000:2")
    t.buf += band.lead_synth(n, tune, 1300)
    t = s.track("battle", "big kick", -20.5, fx="hp:30 peak:60:3:1 peak:3200:5:0.8", bus="drums")
    beat(t, "kick big", "X.....x.....x...", groove + [7], 0.95)
    beat(t, "kick big", "X.......X.......", span(9, 16) + span(17, 23) + span(25, 27) + span(45, 48), 0.95)
    beat(t, "kick long", "X.xxX.xxX.xxX.xx", span(29, 35), 0.8)
    beat(t, "kick long", "XxxxXxxxXxxxXxxx", span(53, 59), 0.72)
    beat(t, "kick big", "X.........x.....", span(37, 44), 1.0)
    beat(t, "kick big", "X...X...X...X...", span(49, 51), 0.9)
    beat(t, "kick big", "X..X..X.X.X.....", [23], 1.0)
    beat(t, "kick big", "X..X..X.........", [63], 1.0)
    t = s.track("battle", "rimshot", -17, fx="hp:120 peak:1700:3:0.8", bus="drums")
    beat(t, "us rim", "....X.......X...", body + [66, 67], 1.0)
    beat(t, "us rim", "........X.......", span(37, 43), 1.05)
    beat(t, "us rim", "............xxXX", [7, 15, 23, 43, 59], 0.95)
    beat(t, "us rim", "............xX..", [35], 1.0)
    beat(t, "us rim", "xxxxxxxxX.X.X...", [51], 0.9)
    t = s.track("battle", "toms", -21, rm=0.08, fx="hp:40", bus="drums")
    beat(t, "tom 18", "........X.xx....", [7, 59], 0.95, -0.35)
    beat(t, "tom 22", "............X.xX", [7, 59], 1.0, 0.3)
    beat(t, "tom 22", "X.....x.X...x.x.", span(37, 44), 0.9, 0.25)
    beat(t, "tom 18", "..x..x....x...x.", span(37, 44), 0.7, -0.35)
    beat(t, "tom 22", "x.x.x.x.x.x.x.x.|xxxxxxxxxxxx....", [26, 27], 0.8, 0.1)
    t = s.track("battle", "trash", -24, stage=0.1, fx="hp:450 peak:2200:-3:0.6 shelf:7000:1")
    beat(t, "china", "x...............", [0, 8, 16, 24, 28, 32, 36, 40, 52, 56, 60], 0.95, 0.3)
    beat(t, "china", "x...............", [4, 12, 20, 30, 34, 38, 42, 54, 58], 0.75, -0.35)
    beat(t, "trash", "x...x...x...x...", groove + [7] + hook, 0.6, 0.4)
    beat(t, "china", "....x.......x...", [37, 39, 41], 0.6, -0.3)
    t = s.track("battle", "forge", -24, rm=0.15, stage=0.12, fx="hp:90 peak:2500:-3:0.7")
    beat(t, "forge", "....X.......X...", span(25, 28) + span(45, 48), 0.95, -0.15, gaps={27: 2})
    beat(t, "clapping", "....x.......x...", span(25, 28) + span(17, 23), 0.8, gaps={27: 2})
    beat(t, "anvil", "..x...x...x...x.", span(53, 59), 0.45, 0.45)
    t = s.track("battle", "stabs", -24, rm=0.05, fx="hp:170 lp:4000:1")
    for h in band.only(riff, (5, 8), (17, 24), (61, 64)):
        if not h.mute:
            t.add(band.stab(h.root + 12, 0.3, (0, 7, 12), 1900, 3) * 0.5, h.at)
    t = s.track("battle", "siren", -28, vast=0.2, stage=0.2, fx="hp:250 lp:2600:2")
    lay(t, band.siren(16, 196, 392, 2.0), 176, 1.0)
    t = s.track("battle", "drops", -21, fx="hp:26 lp:130", bus="drums")
    for b in (0, 8, 24, 28, 36, 40, 52, 60):
        P.drum("sub").play(t, b * 4, 1.0)
    t = s.track("battle", "air", -27, stage=0.1, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((8, 2), (16, 1.5), (28, 1.2), (36, 2), (52, 1.2), (64, 1.5)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), b * 4 - d, 1.0)
