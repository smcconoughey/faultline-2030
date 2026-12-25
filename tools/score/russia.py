"""Russia: the heaviest and the slowest, half time at 92, B minor with a flat
second. A chord falls on the one and rings, a press slams into the hole on
the third beat, two notes pull it round again. The tune is a riff as well,
struck by the guitars and a saw bass; nothing sustains and nothing echoes."""
import numpy as np

import band
import engine as E
import front
import iron
import players as P
import rig
from engine import Song
from players import beat, span
from rig import lay

F = rig.Form("riff 8 tune 8 tracks 6 break 4 tune2 8 fall 6 climb 4 tune3 8 tail 4")
one, two = "B~! = = = = = = . . . . . b . C .", "B! = = = = . . . . . D! = = = C! ."
RIFF = [one, two, one, "E! = = = = = D . . . C! = = = = .", one, two, "G! = = = = = F# . . . E! = = = D .", "C~! = = = = = = = . . . . . . . ."]
TRACKS = ["b . b b b . b b C! = = = = = = =", "b . b b b . b b B! = = = = = D =", "b . b b b . b b C! = = = = = = =", "b . b b b . b b E! = = = D = = =", "b . b b b . b b C! = = = = = = =", "G! = = = F#! = = = E! = = = . . . ."]
REST = "." + " ." * 15
FALL = ["B! = = = = = b b B! = = = . . . .", "C! = = = = = c c C! = = = . . . .", "B! = = = = = b b D! = = = . . . .", "C! = = = = = c c C! = = = . . . .", "E! = = = = = e e D! = = = . . . .", "C! = = = C! = = = . . . . . . . ."]
CLIMB = ["b! . . . b! . . . b! . . . b! . . .", "c! . . . c! . . . c! . . . c! . . .", "d! . d . d! . d . d! . d . d! . d .", "e! . e . e! . e . F#! . F#! . . . . ."]
TAIL = [one, two, one, "C~! = = = = = = = . . . . . . . ."]
TUNE = "D4:3/ C4:1 | B3:3~ r:1 | D4:1.5 C4:.5 B3:1 A3:1 | F#3:3~ r:1 | G3:1.5/ A3:.5 B3:2~ | C4:3~ B3:1 | D4:1.5 E4:.5 F#4:2/ | B3:3~ r:1"


def russia():
    s = Song(F.bars, "Russia")
    s.form = F.ride(s, tune=0, tracks=-1.5, **{"break": (-9, -8)}, tune2=0, fall=1, climb=(-7, -1), tune3=0.5)
    # A concrete shed: short, and all of it below the voice.
    s.space = dict(secs=0.5, lo=90, hi=2800, much=-9, pre=12)
    s.small = True
    s.shape = ((50, 2), (120, 1.5), (1000, 0), (3000, 4.5), (9000, 3))
    n = s.n
    parts = dict(riff=RIFF, tune=[REST] * 8, tracks=TRACKS, **{"break": ["B~! = = = = = = . . . . . . . . ."] + [REST] * 3}, tune2=[REST] * 8, fall=FALL, climb=CLIMB, tune3=[REST] * 8, tail=TAIL)
    riff = rig.riffs(F, "B1", **parts)
    # The strokes that are dragged up or down the neck.
    drags = [(b * 4 + 2.5, 38, 1.24, [(0.08, -3), (0.5, 0), (0.95, 0), (1.12, -2), (1.5, -2)]) for b in (1, 5, 9, 49 + 4, 57 - 4) if b < F.bars]
    drags = [d for d in drags if d[0] // 4 in F("riff tune tail")]
    gone = {(d[0], d[1]) for d in drags}
    deep = rig.riffs(F, "B0", **{**parts, "break": [REST, "B! = = = = = . . . . . . b . C .", REST, "B! = = = = = . . . . . . . . . ."]})
    tune = [x for k, u in (("tune", 0), ("tune2", 0), ("tune3", 2)) for x in band.melody(TUNE, F.at[k], u)]

    def drilled(by):
        a = F.at["tune2"] * 4
        return rig.drill([x for x in tune if x[0] < a], "X...x.x.X...x.x.", by) + rig.drill([x for x in tune if x[0] >= a], "X.xxX.x.X.xxX.x.", by)
    # The guitars keep the shape of the tune, the bass has it two octaves
    # down, everybody else on the lowest string that has the note.
    when = lambda h: h.at
    high = sorted(riff + drilled(-12), key=when)
    saw = sorted(riff + drilled(-24), key=when)
    deep = sorted(deep + [band.Hit(h.at, h.dur, h.root + (12 if h.root < 23 else 0), h.mute, h.marks) for h in drilled(-36)], key=when)
    riff = sorted(riff + [band.Hit(h.at, h.dur, 35 + (h.root - 35) % 12, h.mute, h.marks) for h in drilled(-24)], key=when)

    # What stands in front: an anvil on the three, and machines that shout
    # like men, short and on the beat.
    beats = [b * 4 for b in F("riff tail")] + [b * 4 + 2 for b in F("riff tail tracks break fall")[1::2] + F("tune tune2 tune3")]
    beats += [(F.at["climb"] + b) * 4 + q for b in (2, 3) for q in (0, 1, 2)]
    sounds = lambda q: max([h for h in riff if h.at <= q + 0.01], key=when).root
    row = sorted((q, 0.42, sounds(q) + 12) for q in beats)

    # ---- calm: the engine idling, a hammer in the next hall
    t = s.track("calm", "engine", -26.5, stage=0.06, fx="hp:42 lp:1200:1")
    x = np.arange(n) / E.BAR
    rev = np.interp(x % 8, [0, 6.4, 7, 7.4, 8], [0, 0, 6, 0, 0])
    y = iron.diesel(rev, 35, 1, 0.5)
    t.buf += np.stack([y, np.roll(y, 40)], 1) * 0.1
    t = s.track("calm", "low line", -20.5, stage=0.06, rm=0.05, fx="hp:28 peak:250:-2")
    skel = [band.Hit(h.at, h.dur, h.root, h.mute, h.marks.replace("~", "")) for h in riff if not F.at["tracks"] <= h.at / 4 < F.at["break"] or not h.mute]
    skel = sorted(skel + band.tab("B! = = = = = = . . . . . b . C . | B! = = = = . . . . . D! = = = C .", F.at["break"] + 1, "B1"), key=lambda h: h.at)
    rig.pulse_bass(t, skel, F.ride(s, riff=-2, tune=0, tracks=3, tune2=2, climb=(-3, 6)), 1.0, 0.5, 0.0, 1.0, 0.30, 0.92, glide=0.11)
    t = s.track("calm", "hammer far off", -26, stage=0.3, vast=0.12, fx="hp:40 lp:1700:1")
    beat(t, "thump", "x...............", span(1, F.bars), 0.8)
    beat(t, "clank", "........x.......", span(1, F.bars), 0.55, 0.15, 0.9)
    t = s.track("calm", "column far off", -28, stage=0.3, hall=0.15, fx="hp:45")
    beat(t, "boots far", "x.......x.......", span(1, F.bars), 0.85, step=0.88)
    t = s.track("calm", "links", -32, stage=0.15, rm=0.1, pan=0.25, fx="hp:250 lp:5000:1")
    beat(t, "link", "x...o...x...o...", F("riff tune tail fall"), 0.5)
    beat(t, "link", "x.oox.oox.oox.oo", F("tracks tune2 climb tune3"), 0.5)
    t = s.track("calm", "guitar through a wall", -22.5, stage=0.18, hall=0.14, pan=-0.12, width=1.3, fx="hp:140 lp:1500:2 peak:600:2:0.8")

    def far(tk):
        band.sing(tk, tune, 0.62)
        for h in riff:
            if not h.mute and h.dur >= 1 and h.at // 4 in F("riff fall tail"):
                tk.string(h.root + 12, h.at, h.dur + 0.3, 0.55, 0.2, s=1)
        for k in ("break", "climb"):
            for i, m in enumerate((47, 50, 54, 48)):
                tk.string(m + 12, F.at[k] * 4 + i * 4, 3.5, 0.45, 0.0, s=2)
    band.players_(t, far, [(0, 71, "clean", 5, 0.0)], kind="seven", drive=1.3, dyn=0.2, noise=-55)
    band.echo(t, 1.0, 0.4, 4, 1300)
    t = s.track("calm", "row far off", -24, stage=0.3, hall=0.15, fx="hp:70 lp:1300:1")
    for at, d, m in row:
        t.add(front.voices(m, d, "u", "u", 8, 0.8, 2.0, r=0.06), at)
    t = s.track("calm", "hall", -30, width=1.3, hall=0.12, fx="hp:35 lp:4200:1")
    t.buf += E.bed(n, 80, 2000, 9, 4.8) * 0.6 + rig.hum(n, 35)
    t = s.track("calm", "steel under load", -33, hall=0.35, stage=0.25, width=1.2, fx="hp:90 lp:5500:1 peak:2200:-3:0.7")
    for i, b in enumerate(range(2, F.bars, 6)):
        lay(t, iron.groan(3, 35 + 12 * (i % 2), ((0, 0), (0.3, 0), (0.8, -5 + 3 * (i % 3)), (1, -5)), i), b * 4 + 0.5, 0.6)
        lay(t, band.hydraulic(1.1, i + 1, i % 2), b * 4 + 14, 0.5)

    # ---- tension: the weight begins to move
    main = F("riff tune tracks tune2 tune3 tail")
    t = s.track("tension", "kick", -20, fx="hp:28 peak:52:2:1 peak:3500:6:0.8", bus="drums")
    beat(t, "deep kick", "X...X...X...X.x.", F("riff tune", -1) + F("tail", -1), 0.95)
    beat(t, "deep kick", "X.....x.........", F.last("riff tail"), 0.95)
    beat(t, "deep kick", "X.....x.......xx", F.last("tune tune2 tune3"), 0.95)
    beat(t, "deep kick", "X.xxX.xxX.....x.", F("tracks", -1), 0.95)
    beat(t, "deep kick", "X...X...X.......", F.last("tracks"), 0.95)
    beat(t, "deep kick", "X...............", F("break", -1), 0.95)
    beat(t, "deep kick", "X.x.X.x.X.x.X.xx", F("tune2 tune3", -1), 0.95)
    beat(t, "deep kick", "X...X...X...X...", F("fall climb", -1), 1.0)
    beat(t, "deep kick", "X...X...X.X.....", F.last("climb"), 1.0)
    t = s.track("tension", "snare", -21.5, rm=0.12, fx="hp:90", bus="drums")
    beat(t, "great snare dry", "........X.......", [b for b in main if b not in F.last("tail")] + F("fall", -1), 0.95)
    beat(t, "great snare dry", "........X..x..xx", F.last("riff tail"), 0.9)
    beat(t, "great snare dry", "X.......X.......|X...X...X...X...", [F.at["climb"] + 1, F.at["climb"] + 2], 0.8)
    beat(t, "great snare dry", "X.x.X.x.X.X.....", F.last("climb"), 0.95)
    t = s.track("tension", "hats", -28.5, pan=0.28, fx="hp:2500 shelf:9000:-1", rm=0.06)
    beat(t, "hat loose", "x...x...x...x...", F("riff tail fall tune2"), 0.75)
    beat(t, "hat loose", "x...o...x...o...", F("tune"), 0.7, choke=0.3)
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", F("tracks climb"), 0.8)
    t = s.track("tension", "column", -23, stage=0.14, fx="hp:42 peak:95:3:0.8 shelf:1800:3")
    beat(t, "great left", "X.......X.......", span(1, F.bars), 0.95, -0.12)
    beat(t, "great right", "....X.......X...", span(1, F.bars), 0.95, 0.12)
    t.ride = F.ride(s, riff=-2, tune=-3, tracks=-3, **{"break": 5}, tune2=-4, fall=-2, climb=3, tune3=-4)
    t = s.track("tension", "bass guitar", -18.5, fx="hp:28:3 peak:80:2:0.9", bus="low")
    band.bassist(t, deep, 11, 0.72)
    t = s.track("tension", "growl", -22, stage=0.05, fx="hp:50 lp:3500:1", bus="low")
    iron.growler(t, [h for h in riff if not h.mute], 0.8, cut=330, snap=2.0, yaw=0.4, rate=0.5, drive=3.0, rasp=0.45)
    s.bus("tension", "low", drive=0, press=0.2, duck=5.5)
    t = s.track("tension", "row", -21, stage=0.12, rm=0.1, fx="hp:75 peak:450:2:0.8 lp:4000:1")
    for at, d, m in row:
        t.add(front.voices(m, d, "o", "o", 12, 0.85, 3.0, r=0.06, breath=0.25), at)
    t = s.track("tension", "chugs", -22.5, rm=0.05, fx="hp:62")
    rig.wall(t, iron.pump(riff), ((-1, "knife", 1.5), (1, "knife", -1.5)), 0.85, first=0, low=2.0, high=-3.0)
    t = s.track("tension", "gears", -26, stage=0.08, fx="hp:120 lp:3500:1")
    cog = band.only(band.tab(" | ".join(["b! . . c . . b . . d . . b! . c ."] * F.bars), low="B1"), (F.at["tracks"] + 1, F.at["break"]), (F.at["tune2"] + 1, F.at["fall"]), (F.at["climb"] + 1, F.at["tune3"]))
    y = band.acid(n, cog, F.ride(s, tracks=(-4, 4), tune2=(-2, 4), climb=(-4, 7)), 2.8, 0.14, 2.4, 2.4, 0.4, 0.8, up=12)
    t.buf += np.stack([y, np.roll(y, 420) * 0.8], 1)
    t = s.track("tension", "press", -25, stage=0.22, rm=0.12, fx="hp:70 peak:2400:-3:0.7")
    beat(t, "clank", "........x.......", F("tune tracks tune2"), 0.7, -0.15)
    beat(t, "hammer", "........X.......", F("break", -1) + [F.at["climb"]], 1.0)
    for i, b in enumerate(F("break") + F.last("riff tune tracks fall tail")):
        lay(t, band.hydraulic(0.95, i + 1), b * 4 + 2 - 0.92 * E.SR / E.BEAT, 0.7)
    t = s.track("tension", "links", -27, stage=0.12, rm=0.08, pan=-0.2, fx="hp:200 lp:7000:1")
    beat(t, "link", "x.ooxoooxoooxo-o|xoooxoooxo-oxooo", F("tracks tune2"), 0.65, spread=0.25)
    t = s.track("tension", "low toms", -23, rm=0.1, fx="hp:36", bus="drums")
    beat(t, "tom 22", "..........xx....|............x...", F("riff", -1) + F("tail", -1), 0.85, step=0.84)
    beat(t, "tom 22", "........X..x..xx", F.last("tune tune2"), 0.9, step=0.84)
    beat(t, "tom 22", "x...........x.x.|x.....x.....x.xx", F("fall", -1), 0.9, step=0.84)
    beat(t, "tom 22", "x...x...x...x...", F("climb", -1), 0.8, step=0.84)

    # ---- battle: the wall falls
    lie = [h for h in riff if (h.at, h.root) not in gone]
    high = [h for h in high if (h.at, h.root) not in gone]
    lean = band.give_way(s, [("........X.......", main)], 2.0)
    more = lambda p: [p.chord(r, at, d, 0.95, False, path) for at, r, d, path in drags]
    t = s.track("battle", "row", -21, rm=0.04, fx="hp:80 peak:620:2:0.8 lp:5500:1")
    for at, d, m in row:
        t.add(front.voices(m, d, "a", "a", 16, 0.95, 6.0, 1, r=0.05, breath=0.4), at)
        t.add(front.voices(m - 12, d, "o", "o", 6, 0.6, 6.0, 2, r=0.05), at)
    t = s.track("battle", "anvil", -20, rm=0.05, fx="hp:220 peak:2500:-2:0.8")
    beat(t, "great anvil", "........X.....o.|........X.......", main + F("fall", -1), 1.0, 0.12)
    beat(t, "great anvil", "........X.......|....x.......x...", F("break climb", -1), 1.0, 0.12)
    t = s.track("battle", "wall", -15.5, fx="hp:55 peak:650:-2:0.7")
    rig.wall(t, high, ((-1, "wall", 2.0), (1, "wall", -1.5)), 0.95, 1.2, low=2.0, high=0.0, first=2, more=more)
    t.ride = lean
    t = s.track("battle", "second pair", -19.5, rm=0.04, fx="hp:75")
    rig.wall(t, lie, ((-0.75, "knife", -2.5), (0.75, "knife", 2.5)), 0.9, 1.2, high=1.0, first=4, more=more)
    t.ride = lean
    t = s.track("battle", "scrapes", -25, rm=0.05, fx="hp:120")

    def scrape(tk):
        for k, up_ in (("tracks", True), ("fall", True), ("tune3", False), ("tail", True)):
            tk.scrape(F.at[k] * 4 - 2.2, 2, 0.8, up_)
    band.players_(t, scrape, [(-0.8, 33, "knife", 6, -2.5), (0.8, 34, "knife", 7, 2.5)])
    t = s.track("battle", "tune", -23.5, rm=0.05, fx="hp:150 lp:4200:2 peak:1300:2:0.8")
    lead = [(h.at, h.dur, h.root, "") for h in drilled(0) if h.at >= F.at["tune3"] * 4]
    band.players_(t, lambda tk: band.sing(tk, lead, 0.9, (0, 7), 0.8), [(-0.5, 41, "lead", 8, 0.0), (0.5, 42, "lead", 9, 4.0)], kind="seven", dyn=0.15)
    t = s.track("battle", "saw bass", -16, fx="hp:28:2 peak:75:3:0.8 lp:5000:1", bus="low")
    iron.growler(t, saw, 0.95, length=0.85, cut=620, snap=3.0, yaw=0.15, rate=1.0, drive=3.6, rasp=0.3, low=0.7)
    s.bus("battle", "low", drive=0, press=0.25, duck=5.5)
    t = s.track("battle", "big kick", -20, fx="hp:26 peak:50:2:1 peak:3000:5:0.8", bus="drums")
    beat(t, "deep kick big", "X...X...X...X...", F("riff tune", -1) + F("tail", -1), 1.0)
    beat(t, "deep kick big", "X.......X.......", F("tracks break", -1) + F("climb", -1), 1.0)
    beat(t, "deep kick big", "X...X...X...X...", F("tune2 tune3 fall"), 1.0)
    beat(t, "deep kick big", "X...............", F.last("riff tail"), 1.0)
    t = s.track("battle", "great snare", -19, rm=0.05, fx="hp:80", bus="drums")
    beat(t, "great snare", "........X.......", main + F("fall", -1), 1.0)
    beat(t, "great snare", "............x.XX", F.last("tune tune2 tail"), 0.95)
    beat(t, "great snare", "X.x.X.x.X.X.....", F.last("climb"), 0.95)
    t = s.track("battle", "toms", -23.5, rm=0.08, fx="hp:34", bus="drums")
    beat(t, "tom 22", "..........Xx....|............X...", F("riff tune", -1) + F("tail", -1), 0.95, 0.25, 0.80)
    beat(t, "tom 18", "........X..X....", F.last("riff tune tune2"), 1.0, -0.3, 0.86)
    beat(t, "tom 22", "..............XX", F.last("riff tune tune2"), 1.0, 0.3, 0.80)
    beat(t, "tom 22", "X.....x.....x.x.|X...x.......x.xx", F("fall", -1), 1.0, 0.25, 0.80)
    beat(t, "tom 18", "..........x.x.xx", F("tune2 tune3", -1), 0.7, -0.3, 0.86)
    t = s.track("battle", "trash", -24.5, stage=0.1, fx="hp:400 peak:2200:-4:0.6")
    beat(t, "china", "x...............", [F.at[k] + q for k in ("riff", "tune", "tune2", "tune3") for q in (0, 4)] + F("fall", -1) + [F.at["tracks"], F.at["tail"], F.at["tail"] + 2], 0.95, 0.3, 0.92)
    beat(t, "china", "........x.......", [F.at[k] + q for k in ("riff", "tune", "tune2", "tune3") for q in (2, 6)] + F("tracks", -1), 0.75, -0.35, 0.92)
    beat(t, "trash", "x...x...x...x...", F("riff tune2 tune3 tail", -1), 0.55, 0.4, 0.9)
    t = s.track("battle", "forge", -23.5, rm=0.15, stage=0.12, fx="hp:70 peak:2500:-3:0.7")
    beat(t, "hammer", "........X.......", F("break", -1) + F("riff tail"), 1.0, -0.1)
    beat(t, "forge", "........X.......", main, 0.8, 0.1, 0.8)
    beat(t, "rail", "x...............", list(F.at.values()), 0.9, 0, 0.63)
    t = s.track("battle", "links", -26, stage=0.1, rm=0.05, fx="hp:150 lp:7000:1")
    beat(t, "link", "X.xxX.xxX.xxX.xx", F("tracks"), 0.7, spread=0.4)
    t = s.track("battle", "drops", -20.5, fx="hp:24 lp:120", bus="drums")
    for b in [F.at[k] for k in ("riff", "tune", "tracks", "break", "tune2", "tune3", "tail")] + F("fall")[::2]:
        P.drum("sub").play(t, b * 4, 1.0, step=0.84)
    t = s.track("battle", "air", -27.5, stage=0.1, fx="hp:250 peak:2200:-3:0.7")
    for k, d in (("tune", 1), ("tune2", 1), ("tune3", 1), ("riff", 1)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), F.at[k] * 4 - d, 1.0)
    return s
