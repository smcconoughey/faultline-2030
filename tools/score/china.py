"""China: machine metal at 120. The band counts to seven while the column
counts to four, bursts of sixteenths with exact holes, even again every two
bars. Chords and tune climb and fall in fourths on D E G A C, never major nor
minor; what rings between the guitars is a press and hollow pipe."""
import numpy as np

import band
import engine as E
import front
import players as P
import rig
from engine import Song
from players import beat, span
from rig import lay

F = rig.Form("riff 8 hook 8 square 8 stamp 4 hook2 8 half 8 count 4 climb 4 hook3 8 tail 4")
A = ["D! = d . d d . G! = d . d d . C^! =", "d . d d . A! = d . d d . E! = d d"]
B = ["B! = b . b b . E! = b . b b . A! =", "b . b b . F#! = b . b b . C#! = b b"]
G = ["G! = g . g g . C^! = g . g g . F! =", "g . g g . D! = g . g g . A! = g g"]
UP = ["E! = e . e e . A! = e . e e . G! =", "g . g g . A! = g . C^! = . D^! = d d"]
OUT = ["E! = e . e e . A! = e . e e . G! =", "G! . . A! . . C^! . D^! . D^! . . . . ."]
HOOK = A + G + B + UP
SQUARE = ["B! = . b b b b . b b E! . . b b .", "B! = . b b b b . b b A! . . b b .", "B! = . b b b b . b b E! . . b b .", "B! = . b b b b . F#! = B^! = A! = F#! =",
          "D! = . d d d d . d d G! . . d d .", "D! = . d d d d . d d C^! . . d d .", "E! = . e e e e . e e A! . . e e .", "G! = . g g g g . G! = A! = . . . ."]
REST = "." + " ." * 15
HALF = ["D!~/ = = = = = = = = = = = . . d d", "B!~ = = = = = = = = = = = . . b b", "G!~/ = = = = = = = = = = = . . g g", "A!~ = = = = = = = E! = = = = = = =",
        "D!~/ = = = = = = = = = = = . . d d", "B!~ = = = = = = = = = = = . . b b", "C!~/ = = = = = = = G! = = = = = = =", "A!~ = = = = = = = = . . . a a a a"]
CLIMB = ["d! . d d . d d . d! . d d . d d .", "e! . e e . e e . e! . e e . e e .", "g! . g g . g g . g! . g g . g g .", "a! a a a a! a a a C^! . C^! . C^! . . ."]
TAIL = A + ["D! = d . d d . G! = d . d d . C^! =", "D! . . D! . . D! . . . . . . . . ."]
SEVEN = ["d! d d d^, d d d^, d! d d d^, d d d^, d! d", "d d^, d d d^, d! d d d^, d d d^, d! d d d"]

FALL = "D5:.5 A4:1 C5:.5 G4:2 | A4:.5 E4:1 G4:.5 D4:2"
RISE = "D4:.5 G4:1 E4:.5 A4:2 | G4:.5 C5:1 A4:.5 D5:2"
DARK = "B4:.5 F#4:1 A4:.5 E4:2 | F#4:.5 C#4:1 E4:.5 B3:2"
TUNE = " | ".join([FALL, RISE, DARK, RISE])

P.DRUMS.update({
    "cn kick": lambda: P.Stack(("cn kick dry", 1.0, 1.0), heavy=0.7),
    "cn kick dry": lambda: P.Made(*band.kicks(50, 0.075, 3.6, 2.4, 230, real=0.4, long=0.20)),
    "cn snare": lambda: P.Made(*band.snares(1.12, 215, 1.1, 0.16, 0.10, 2.4, rattle=0.9, seed=21)),
    "cn snare gated": lambda: P.Made(*band.snares(1.0, 196, 1.0, 0.8, 0.17, 2.7, rattle=0.8, seed=22)),
    "plate": lambda: P.Stack(("brake drum", 1.0, 1.4), ("clank", 0.6, 1.9), ("pipe", 0.6, 2.0)),
    "cn snare machine": lambda: P.Made(*band.machine_snare()),
    # Seventy pairs of boots, all of them exact.
    "cn step left": lambda: P.Made(*[band.boots(70, 0.0045, 1.0, 0, i + 40, 0.35) for i in range(4)], lead=0.06),
    "cn step right": lambda: P.Made(*[band.boots(70, 0.0045, 1.0, 1, i + 40, 0.35) for i in range(4)], lead=0.06),
    "cn step far": lambda: P.Made(*[band.boots(70, 0.007, 0.12, i % 2, i + 60) for i in range(4)], lead=0.06),
})


def stream(cells):
    """What the sequencer makes of a riff: its holes are filled an octave
    up, so that nothing is left but the count."""
    out = []
    for bar in cells:
        toks = bar.split()
        home = next((q for q in toks if q[0].islower()), "d")[:2].strip("!")
        row = []
        for q in toks:
            if q == ".":
                row.append(home + "^,")
            elif q == "=":
                row.append(row[-1].strip("!") if row else home)
            else:
                a, up, down, _ = band.TOKEN.fullmatch(q).groups()
                row.append(a.lower() + up + down + ("!" if a[0].isupper() else ""))
        out.append(" ".join(row))
    return out


def china():
    s = Song(F.bars, "China")
    s.form = F.ride(s, square=-1, stamp=(-9, -7), half=1, count=-8, climb=(-6, -1), hook3=0.5)
    # A steel box with a gate on it.
    s.space = dict(secs=0.20, lo=600, hi=9000, much=-9, pre=2, shut=0.10, ring=((1900, 5), (3300, 4)))
    s.shape = ((60, 0), (250, -2.5), (800, 0), (2500, 2), (6000, 3), (12000, 2))
    n = s.n
    parts = dict(riff=A * 4, hook=HOOK, square=SQUARE, stamp=["D!~ = = = = = = = . . . . . . . ."] + [REST] * 3, hook2=HOOK[:6] + OUT, half=HALF, count=[REST] * 4, climb=CLIMB, hook3=(HOOK, 2), tail=TAIL)
    riff = rig.riffs(F, "B1", **parts)
    low = rig.riffs(F, "B0", **{**parts, "stamp": [REST, "d! . . . . . . . d! . . . . . d d", REST, "d! . . . . . . . d! . d . . . . ."]})
    lines = dict(riff=stream(A * 4), hook=stream(HOOK), square=stream(SQUARE), stamp=[REST] * 4, hook2=stream(HOOK[:6] + UP), half=["d^! d d^ d a d d^ d d^! d d^ d a d d^ d"] * 8,
                 count=SEVEN * 2, climb=stream(CLIMB[:3]) + ["a! a a a a! a a a c^! c^ c^ c^ c^! . . ."], hook3=(stream(HOOK), 2), tail=stream(TAIL[:3]) + [REST])
    count = rig.riffs(F, "B1", **lines)
    h0 = F.at["half"] * 4
    roots = "D B G A D B C A".split()
    count = sorted([h for h in count if not h0 <= h.at < h0 + 32] + [band.Hit(h.at + h0, h.dur, h.root, h.mute, h.marks) for h in band.moved([band.Hit(q.at - h0, q.dur, q.root, q.mute, q.marks) for q in count if h0 <= q.at < h0 + 32], roots)], key=lambda h: h.at)
    for h in count:
        h.dur = 0.25
    calls = band.melody("r:4 | r:2 E4:.5 A4:1.5 | r:4 | r:2 F#4:.5 B4:1.5 | r:4 | r:2 G4:.5 C5:1.5 | r:4 | A4:.5 D5:1.5 r:2", F.at["square"])
    wide = band.melody("D5:3 A4:1 | B4:3 F#4:1 | D5:3 G4:1 | A4:2 E4:2 | D5:3 A4:1 | B4:3 F#4:1 | C5:2 G4:2 | A4:3 r:1", F.at["half"])
    tune = sorted(band.melody(TUNE, F.at["hook"]) + calls + band.melody(TUNE, F.at["hook2"]) + wide + band.melody(TUNE, F.at["hook3"], 2))
    fourth = [(a, d, m - 5, k) for a, d, m, k in tune if a // 4 in F("hook2 half hook3")]

    # ---- calm: the count, an assembly line, a column far off
    t = s.track("calm", "count", -20.5, rm=0.04, fx="hp:32 peak:260:-2", bus="low")
    rig.pulse_bass(t, count, F.ride(s, riff=(-3, 0), hook=0, square=(0, 5), hook2=1, half=(-4, -1), count=(-6, 2), climb=(0, 7), hook3=2, tail=-1), 0.85, 0.4, 0.5, 1.05, 0.06, 0.55)
    t = s.track("calm", "column far off", -26, stage=0.25, hall=0.12, fx="hp:50")
    beat(t, "cn step far", "x...x...x...x...", span(1, F.bars), 0.85)
    t.ride = F.ride(s, stamp=4, half=-3, count=3)
    t = s.track("calm", "relays", -29, rm=0.08, fx="hp:300 lp:8000:1 peak:2400:-3:0.7")
    beat(t, "hat machine", "x-o-x-o-x-o-x-o-", F("riff hook square hook2 count climb hook3 tail"), 0.6, 0.35)
    beat(t, "pipe", "...x......x.....|.x......x.......", F("riff hook hook2 hook3 tail count"), 0.6, -0.4, choke=0.14)
    beat(t, "pipe", "..x..........x..", F("square climb"), 0.6, -0.4, choke=0.14)
    t = s.track("calm", "arms", -29, stage=0.2, width=1.2, fx="hp:200 lp:3600:2")
    for b in range(0, F.bars, 2):
        r = 2 if b in F("hook3") else 0
        for at, d, m, back in ((1.5, 0.42, 57, False), (3.0, 0.30, 62, True), (5.25, 0.42, 64, False), (6.5, 0.5, 57, True)):
            t.add(band.servo(d, m + r, b + int(at), back) * 0.3, b * 4 + at)
    t = s.track("calm", "guitar through a wall", -22.5, stage=0.18, hall=0.12, pan=0.1, width=1.3, fx="hp:220 lp:1900:2 peak:700:2:0.8")

    def far(tk):
        for h in riff:
            if not h.mute and h.at // 4 in F("riff tail stamp"):
                for i, k in enumerate((12, 17)):
                    tk.string(h.root + k, h.at, 0.9, 0.6, 0.4, s=1 + i, off=0.004 * i)
        band.sing(tk, tune, 0.6)
    band.players_(t, far, [(0, 171, "clean", 5, 0.0)], kind="seven", drive=1.2, dyn=0.2, noise=-55, loose=0.8)
    band.echo(t, 0.75, 0.42, 5, 1700)
    t = s.track("calm", "hall", -30, width=1.3, hall=0.1, fx="hp:40 lp:4500:1")
    t.buf += E.bed(n, 100, 2400, 14, 4.2) * 0.6 + rig.hum(n, 38, 0.14)
    t = s.track("calm", "press far off", -26.5, hall=0.3, stage=0.3, fx="hp:60 lp:4500:1 peak:2200:-3:0.7")
    for b in range(1, F.bars, 2):
        lay(t, band.hydraulic(0.55, b % 4, True), b * 4 + 2, 0.35)
        P.drum("clank").play(t, b * 4 + 3, 0.6, 0.2, 0.75)

    # ---- tension: the sequencer to the front, the band cut to the count
    sevens = F("riff hook hook2 hook3 tail")
    ends = F.last("hook2 tail")
    full = [b for b in F("riff hook square hook2 hook3 tail") if b not in ends]
    t = s.track("tension", "kick", -20.5, fx="hp:32 peak:62:2:1 peak:3800:4:0.8", bus="drums")
    beat(t, "cn kick", "X.xx..xX.xx..xX.|x.xx.X.xX.xx..x.", [b for b in sevens if b not in ends], 0.95)
    beat(t, "cn kick", "X..xxxx.xxX..xx.", F("square", -1), 0.95)
    beat(t, "cn kick", "X..xxxx.X.X.X...", F.last("square"), 0.95)
    beat(t, "cn kick", "X..X..X.X.X.....", F.last("hook2"), 1.0)
    beat(t, "cn kick", "X..X..X.........", F.last("tail"), 1.0)
    beat(t, "cn kick", "X.......X.......", F("stamp count"), 0.95, gaps={F.last("stamp")[0]: 3})
    beat(t, "cn kick", "X.....x...x.....", F("half"), 1.0)
    beat(t, "cn kick", "X...X...X...X...", F("climb", -1), 0.95)
    beat(t, "cn kick", "X.X.X.X.X.X.X...", F.last("climb"), 1.0)
    t = s.track("tension", "snare", -22, rm=0.06, pan=0.04, fx="hp:120 peak:1500:3:0.7", bus="drums")
    beat(t, "cn snare", "....X.......X...", full, 0.9)
    beat(t, "cn snare", "........X.......", F("half"), 0.95)
    beat(t, "cn snare", "............x.xx", F.last("riff hook half"), 0.8)
    beat(t, "cn snare", "X...X...X...X...", F("climb", -2), 0.85)
    beat(t, "cn snare", "X.X.X.X.X.X.X.X.", [F.at["climb"] + 2], 0.9)
    beat(t, "cn snare", "xxxxxxxxX.X.X...", F.last("climb"), 0.95)
    beat(t, "cn snare", "............xxxx", F.last("square tail"), 0.9)
    t = s.track("tension", "machine hats", -26, pan=0.25, fx="hp:3500 shelf:8000:1")
    beat(t, "hat machine", "xoooxoooxoooxooo", full + F("count climb"), 0.85)
    beat(t, "hat tight", "..x...x...x...x.", full, 0.7, -0.4)
    beat(t, "hat machine", "x...x...x...x...", F("stamp half"), 0.7, gaps={F.last("stamp")[0]: 3})
    t = s.track("tension", "column", -23.5, stage=0.06, fx="hp:52 peak:110:3:0.8 shelf:1800:3")
    beat(t, "cn step left", "X.......X.......", span(1, F.bars), 0.95, -0.12)
    beat(t, "cn step right", "....X.......X...", span(1, F.bars), 0.95, 0.12)
    t.ride = F.ride(s, riff=-1, hook=-2, square=-2, stamp=6, hook2=-3, half=-1, count=4, climb=1, hook3=-4)
    t = s.track("tension", "sequence", -20.5, fx="hp:38:2 peak:330:-2:0.8 lp:5200:1", bus="low")
    run = [h for h in count if h.at // 4 not in F("stamp")]
    move = F.ride(s, riff=(0, 3), hook=(1, 4), square=(0, 7), hook2=(1, 5), half=(-6, 1), count=(-3, 5), climb=(1, 9), hook3=(4, 7), tail=1)
    y = band.acid(n, run, 1.25 * move, 3.6, 0.075, 2.7, 3.0, 0.5, 0.6)
    g = band.amp(y, "grind", 0.9, gated=False, noise=-90, dyn=0.45, cab=5)
    y = y + 0.8 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y, y], 1)
    t = s.track("tension", "bass guitar", -18.8, fx="hp:29:3 peak:85:2:0.9", bus="low")
    band.bassist(t, low, 111, 0.74, mute=1.4, length=0.8)
    s.bus("tension", "low", drive=0, press=0.2, duck=5.0)
    t = s.track("tension", "chugs", -21.5, fx="hp:75")
    hold = [band.Hit(h.at, min(h.dur, 0.5), h.root, h.mute or h.dur < 0.6, h.marks) for h in riff]
    rig.wall(t, hold, ((-1, "knife", 0.5), (1, "knife", -0.5)), 0.85, first=0, length=0.7, loose=0.9, high=2.0)
    # The guitars only sound while the sequencer lets them.
    gate = front.chop(s)
    t.ride = gate
    t = s.track("tension", "metal in the holes", -24.5, stage=0.1, rm=0.08, fx="hp:180 peak:2400:-3:0.7")
    beat(t, "pipe", "...x..x...x..x..|.x..x...x..x....", sevens, 0.8, -0.35, choke=0.12)
    beat(t, "clank", "...x......x.....|.x......x.......", sevens, 0.75, 0.35, 1.3, choke=0.12)
    beat(t, "pipe", "..x....x.....x..", F("square climb"), 0.75, -0.35, choke=0.12)
    beat(t, "clank", "X......X......X.|.....X......X...", F("count"), 0.95, 0.2, choke=0.25)
    beat(t, "rail", "x...............", list(F.at.values()), 0.8, 0.3)
    t = s.track("tension", "stamp", -23.5, stage=0.15, rm=0.1, fx="hp:45 peak:2400:-3:0.7")
    for b in F("stamp"):
        for k in (0, 2):
            lay(t, band.hydraulic(0.42, b + k, True), b * 4 + k + 0.25, 0.4)
            if b * 4 + k < F.at["hook2"] * 4 - 2:
                P.drum("forge").play(t, b * 4 + k + 1, 0.95, 0.1, 0.85)
    t = s.track("tension", "low toms", -23.5, rm=0.06, fx="hp:42", bus="drums")
    beat(t, "tom 22", "X.....x.X...x...", F("half"), 0.85, 0.2)
    beat(t, "tom 22", "............x.xx", F.last("hook square hook3"), 0.95, 0.2, 1.05)
    t = s.track("tension", "air", -28.5, stage=0.12, fx="hp:300 peak:2200:-3:0.7")
    for k, d in (("hook", 2), ("square", 2), ("hook2", 4), ("half", 1.5), ("hook3", 8), ("riff", 2)):
        t.add(E.riser(d, 300, 6000, F.at[k]), F.at[k] * 4 - d - (1 if k in ("hook2", "half", "hook3") else 0))

    # ---- battle: the wall in fifths, a pair in fourths, the tune on top
    lean = band.give_way(s, [("....X.......X...", full), ("........X.......", F("half"))], 2.0)
    # What stands in front: the sequencer, one step left and one step right,
    # and plates struck across the beat.
    t = s.track("battle", "sequencer", -17.5, fx="hp:230 peak:2300:3:0.8 shelf:7000:2")
    steps = [h for h in count if h.at // 4 not in F("stamp")] + band.tab(" | ".join(["d! d d d^, d d d^, d! d d d^, d d d^, d! d"] * 4), F.at["stamp"], "B1")
    sweep = F.ride(s, riff=(0, 3), hook=(0, 3), square=(0, 6), stamp=(-3, 4), hook2=(1, 5), half=(-3, 3), count=(-2, 6), climb=(1, 9), hook3=(4, 7), tail=2)
    for side, up_, q in ((0, 12, 0), (1, 24, 1)):
        mine = [band.Hit(h.at, 0.25, h.root, h.mute, h.marks) for h in sorted(steps, key=lambda h: h.at) if int(round(h.at * 4)) % 2 == q]
        y = band.acid(n, mine, 2.6 * sweep, 3.2, 0.06, 3.0, 2.6, 0.5 if q else 0.0, 0.8, up=up_)
        y = y / (np.sqrt((y ** 2).mean()) + 1e-9) * 0.1
        t.buf[:, side] += y
        t.buf[:, 1 - side] += 0.25 * y
    t = s.track("battle", "plates", -18.8, rm=0.03, fx="hp:300 peak:2600:2:0.8")
    beat(t, "plate", "....X.x....xX...|..x.X..x..x.X..x", full, 0.95, 0.2, choke=0.13)
    beat(t, "plate", "x..x..x.X..x..x.", F("half"), 0.9, 0.2, choke=0.13)
    beat(t, "plate", "X......X......X.|.....X......X...", F("stamp count"), 1.0, -0.2, choke=0.2, gaps={F.last("stamp")[0]: 2})
    t = s.track("battle", "wall", -19.8, fx="hp:90 peak:1900:3:0.9")
    rig.wall(t, riff, ((-1, "wall", 0.6), (1, "wall", -0.6)), 0.95, 1.1, first=2, length=0.72, loose=0.9, low=-2.0, high=2.0)
    lean = lean * gate
    t.ride = lean
    t = s.track("battle", "fourths", -23, fx="hp:140")
    band.players_(t, lambda tk: tk.play(riff, 0.9, 3.0, 0.64, (0, 5)), [(-0.8, 133, "knife", 16, -0.8), (0.8, 134, "knife", 17, 0.8)], kind="seven", loose=0.9, chord=(0, 5, 12, 17))
    t.ride = lean
    t = s.track("battle", "hook", -19, stage=0.1, rm=0.06, width=0.8, fx="hp:200 lp:4200:2 peak:2000:-2:0.8")
    for i, (at, d, m, _) in enumerate(tune):
        t.add(band.sync(m, d * 0.96, seed=i, bend=-0.5) * 0.3, at)
    t = s.track("battle", "hook a fourth below", -23, stage=0.1, rm=0.06, width=1.2, fx="hp:180 lp:3600:2")
    for i, (at, d, m, _) in enumerate(fourth):
        t.add(band.sync(m, d * 0.96, seed=i + 90, bend=-0.5) * 0.3, at)
    t = s.track("battle", "hook guitar", -25, stage=0.08, rm=0.05, fx="hp:130 lp:3600:2")
    band.players_(t, lambda tk: band.sing(tk, [(a, d, m - 12, k) for a, d, m, k in tune], 0.88, (0, 12)), [(-0.35, 141, "lead", 18, 0.0), (0.35, 142, "lead", 19, 2.0)], kind="seven", dyn=0.15, loose=1.0)
    t = s.track("battle", "big kick", -20.5, fx="hp:30 peak:60:3:1 peak:3200:4:0.8", bus="drums")
    beat(t, "kick big", "X......X......X.|X....X..X.......", [b for b in sevens if b not in ends + F("hook3")], 0.95)
    beat(t, "kick long", "X.xxX.xxX.xxX.xx", F("hook3"), 0.8)
    beat(t, "kick big", "X.......X.......", F("square"), 0.95)
    beat(t, "kick big", "X.......X.......", F("stamp count"), 1.0, gaps={F.last("stamp")[0]: 2})
    beat(t, "kick big", "X.........x.....", F("half"), 1.0)
    beat(t, "kick big", "X...X...X...X...", F("climb", -1), 0.9)
    beat(t, "kick big", "X..X..X.X.X.....", F.last("hook2"), 1.0)
    beat(t, "kick big", "X..X..X.........", F.last("tail"), 1.0)
    t = s.track("battle", "gated snare", -20.5, rm=0.02, fx="hp:110 peak:1300:2:0.7", bus="drums")
    for name, v in (("cn snare gated", 1.0), ("cn snare machine", 0.8)):
        beat(t, name, "....X.......X...", full, v)
        beat(t, name, "........X.......", F("half"), v)
        beat(t, name, "............x.xx", F.last("riff hook half square"), 0.85 * v)
        beat(t, name, "xxxxxxxxX.X.X...", F.last("climb"), 0.9 * v)
    t = s.track("battle", "toms", -22, rm=0.04, fx="hp:40", bus="drums")
    beat(t, "tom 18", "..........X..x..", F("square"), 0.8, -0.35, 1.12)
    beat(t, "tom 22", "X.....x.X...x...", F("half"), 0.95, 0.2, 1.05)
    beat(t, "tom 18", "..x..x....x...x.", F("half"), 0.7, -0.35, 1.1)
    beat(t, "tom 22", "X......X......X.|.....X......X...", F("count"), 0.9, -0.2, 1.05)
    t = s.track("battle", "trash", -25, stage=0.08, fx="hp:450 peak:2200:-4:0.6")
    beat(t, "china", "x...............", [F.at[k] + q for k in ("riff", "hook", "square", "hook2", "half", "hook3") for q in (0, 4)] + [F.at["stamp"], F.at["tail"]], 0.95, 0.3)
    beat(t, "china", "......x.........", [F.at[k] + q for k in ("riff", "hook", "hook2", "hook3") for q in (1, 5)], 0.75, -0.35)
    beat(t, "trash", "x...x...x...x...", F("hook hook2 hook3 half"), 0.55, 0.4)
    beat(t, "hat loose", "x...x...x...x...", F("riff square tail", -1), 0.65, 0.4)
    t = s.track("battle", "press", -23.5, rm=0.12, stage=0.12, fx="hp:60 peak:2500:-3:0.7")
    beat(t, "forge", "....X.......X...", F("stamp count"), 0.95, -0.1, 0.8, gaps={F.last("stamp")[0]: 2})
    beat(t, "forge", "......X.......X.|....X......X....", F("riff hook2"), 0.75, -0.3, 1.2)
    t = s.track("battle", "stabs", -24, rm=0.04, fx="hp:200 lp:4000:1")
    for h in riff:
        if not h.mute and h.at // 4 in F("riff square tail"):
            t.add(band.stab(h.root + (12 if h.root < 47 else 0), 0.24, (0, 5, 12), 2100, 7, 0.12) * 0.5, h.at)
    t = s.track("battle", "drops", -21.5, fx="hp:27 lp:130", bus="drums")
    for k in ("riff", "hook", "square", "stamp", "hook2", "half", "hook3", "tail"):
        P.drum("sub").play(t, F.at[k] * 4, 1.0)
    t = s.track("battle", "air", -28, stage=0.1, fx="hp:300 peak:2200:-3:0.7")
    for k, d in (("hook", 1), ("square", 2), ("hook2", 1.2), ("hook3", 1.2), ("riff", 1.5)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), F.at[k] * 4 - d, 1.0)
    return s
