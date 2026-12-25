"""Ashfall Front: salvage in twelve-eight at 96. The groove limps, two long
drags and three short kicks, 3+3+2+2+2, over a column that goes on in threes;
the guitars are dragged from note to note, the lead has a piece of pipe on
the finger, the kit is oil drums, car doors and chain, the clock an old
one-cylinder engine. D minor with a sharp seventh."""
import numpy as np

import band
import engine as E
import front
import players as P
import rig
import scrap
from engine import Song
from players import beat, span
from rig import lay

F = rig.Form("limp 8 hook 8 fours 8 drums 4 hook2 8 half 8 engine 4 climb 4 hook3 8 tail 4")
L1, L2, L3, L4 = "D' = d F'/ = . D! . C! . C#! .", "D' = d F'/ = d D! . Bb! . C! .", "D' = d G'/ = = F' = d D d d", "F! . F! . G! . G! . Bb! . C#! ."
LIMP = [L1, L2, L1, L3, L1, L2, L1, L4]
HOOK = [L1, "D' = d F'/ = d D! . C! . C! .", L1, "D' = d F'/ = d D! . Eb! . E! .", "F' = f G'/ = . F! . Eb! . E! .", "F' = f G'/ = f F! . F! . F#! .", "G' = g Bb'/ = . G! . G! . C#! .", "D! = = = . . . . C! . C#! ."]
FOURS = ["D! = d . F! = d . G! = d .", "D! = d . C! = d . Bb! = d .", "D! = d . F! = d . G! = d .", "G! = d . Bb! = d . C! = C#! =", "D! = d . F! = d . G! = d .", "D! = d . C! = d . Bb! = d .",
         "F! = f . G! = g . Bb! = bb .", "D! . . . . . . . . . . ."]
REST = " ".join(["."] * 12)
HALF = ["D!~ = = = = = . . . A'/ = C'/", "D!~ = = = = = . . d F! = =", "G!~ = = = = = . . . F'/ = G'", "F!~ = = = = = . . f C! = C#!", "D!~ = = = = = . . . A'/ = C'/", "Bb!~ = = = = = . . . C'/ = Bb'",
        "G!~ = = = = = Bb! = = C#! = =", "D! = = = = = = = . . . ."]
CLIMB = ["d! . d d . d d! . d d . d", "f! . f f . f f! . f f . f", "g! . g g . g g! . g g . g", "bb! bb bb bb! bb bb C#! . C#! . . ."]
TAIL = [L1, L2, L1, "D! . . D! . . C#! . . . . ."]
UP = ("D4:2 A4:4/ C5:2 A4:1 G4:3 | F4:3/ D4:3 r:2 C4:2 C#4:2 | D4:2 A4:4/ C5:2 D5:1/ A4:3 | G4:2 A4:4~/ r:2 Eb4:2 E4:2 |"
      "F4:2 C5:4/ D5:2 C5:1 A4:3 | C5:3/ A4:3 r:2 F4:2 F#4:2 | G4:2 D5:4/ C#5:6~ | D5:6~\\ r:6")
WIDE = "A4:9~ C5:3/ | A4:3/ G4:3 F4:6~/ | G4:3 Bb4:6~/ C5:3/ | A4:9~\\ r:3 | A4:3 D5:9~/ | D5:6~ C5:6~/ | Bb4:6 C#5:6~/ | D5:9~\\ r:3"


def ashfall():
    s = Song(F.bars, "Ashfall Front")
    s.form = F.ride(s, fours=-1, drums=(-9, -6), half=1, engine=(-9, -8), climb=(-6, -1), hook3=0.5)
    # Inside a container: tin that rings along.
    s.space = dict(secs=0.42, lo=350, hi=2600, much=-7, pre=6, ring=((520, 8), (870, 6), (1350, 6)))
    s.shape = ((50, 2), (90, 1.5), (200, 1), (400, 2), (1000, 1.5), (3000, -1.5), (9000, -4))
    n = s.n
    parts = dict(limp=LIMP, hook=HOOK, fours=FOURS, drums=[REST] * 4, hook2=HOOK, half=HALF, engine=[REST] * 4, climb=CLIMB, hook3=(HOOK, 2), tail=TAIL)
    riff = rig.riffs(F, "B1", 12, **parts)
    low = rig.riffs(F, "B0", 12, **{**parts, "drums": [REST, "D! . . D! . . d . d . d .", REST, "D! . . D! . . . . . . . ."], "engine": [REST, REST, L1, "D' = d F'/ = d . . . . . ."]})
    single = [h for h in riff if "'" in h.marks]
    whole = [h for h in riff if "'" not in h.marks]
    tune = [x for k, u in (("hook", 0), ("hook2", 0), ("hook3", 2)) for x in scrap.tune(UP, F.at[k], u)]
    wide = scrap.tune(WIDE, F.at["half"])
    line = sorted(tune + wide)
    under = [(a, d, m - 5, k) for a, d, m, k in line if a // 4 in F("hook2 half hook3")]

    # What stands in front: a big drum under the hands, and the line plucked on
    # paired strings instead of bowed out of a guitar.
    answer = [(h.at, max(h.dur, 1 / 3), h.root + 24, "") for h in riff if not h.mute and h.at // 4 in F("limp fours tail")]
    plucked = sorted(line + answer)
    drone = lambda at: 50 if at // 4 not in F("hook3") else 52

    # ---- calm: the engine in the yard, and the riff through a bad speaker
    t = s.track("calm", "engine", -22.5, rm=0.08, stage=0.05, pan=-0.12, width=1.4, fx="hp:40 lp:3200:1", sat=6)
    run = [b for b in range(F.bars) if b not in F("engine")]
    beat(t, "fire", "X..x..x.x.x.|X..x.-x.x.x.", run, 0.85)
    beat(t, "miss", ".oo.oo.o.o.o|.oo.o-.o.o.o", run, 0.7, 0.15)
    beat(t, "fire", "x..o........|............", F("engine"), 0.6)
    beat(t, "miss", "..o..o..o...|..o.....o...", F("engine"), 0.6)
    lay(t, scrap.crank(4), F.at["climb"] * 4 - 4, 0.35)
    t = s.track("calm", "bad speaker", -19.5, stage=0.05, fx="hp:32 peak:260:-2 lp:1700:2", bus="low")
    skel = [band.Hit(h.at, min(h.dur, 0.6), h.root, True, h.marks.replace("/", "").replace("'", "").replace("~", "") + ("," if h.mute else "")) for h in low]
    band.bassist(t, skel, 51, 0.76, 0.75, 1.5, 0.95, drive=0.55)
    t = s.track("calm", "column in the ash", -25.5, stage=0.3, hall=0.15, fx="hp:55", sat=6)
    beat(t, "boots yard", "x..x..x..x..", span(1, F.bars), 0.8)
    t.ride = F.ride(s, limp=-1, hook=-3, drums=2, engine=2, hook3=-4)
    t = s.track("calm", "hands far off", -25.5, stage=0.2, hall=0.08, fx="hp:60 lp:2600:1")
    beat(t, "palm", "X.....X.....|X.....X.X...", F("limp hook fours hook2 half hook3 tail"), 0.7)
    beat(t, "slap", "...x......x.", F("limp hook fours hook2 hook3 tail"), 0.6)
    t = s.track("calm", "pairs far off", -23.5, stage=0.2, hall=0.12, pan=0.12, fx="hp:220 lp:2000:1 peak:900:3:1")
    band.players_(t, lambda tk: front.course(tk, plucked, 0.6), [(0, 74, "clean", 5, 0.0)], kind="seven", dyn=0.9, loose=3.5, drive=1.1)
    t = s.track("calm", "yard", -26.5, stage=0.2, rm=0.08, fx="hp:90 lp:6500:1 peak:2500:-4:0.7")
    beat(t, "barrel far", "......x.....|......x...-.", span(1, F.bars), 0.8, -0.35)
    beat(t, "links", "..o..-..o..-", F("limp hook fours hook2 hook3 tail"), 0.6, 0.4)
    beat(t, "drum iron", "............|.........o..|............|....-....o..", span(1, F.bars), 0.6, 0.3, 0.6)
    beat(t, "barrel far", "X..x..x.x.x.", F("drums engine"), 0.65, -0.2)
    for i, b in enumerate(range(3, F.bars, 5)):
        P.drum("links far").play(t, b * 4 + 2.2, 0.7, 0.5 * (-1) ** i)
        P.drum("roof").play(t, b * 4 + 7, 0.45, -0.4 * (-1) ** i, 0.8)
    t = s.track("calm", "pipe on the strings", -21.5, stage=0.2, hall=0.12, pan=0.12, width=1.3, fx="hp:210 lp:2000:2 peak:750:3:0.8")

    def far(tk):
        for h in single:
            if not h.mute and h.at // 4 in F("limp tail") and h.at * 3 % 12 < 5:
                scrap.bottleneck(tk, [(h.at, h.dur + 0.3, h.root + 12, "")], 0.7, 2.2)
        scrap.bottleneck(tk, line, 0.6)
    band.players_(t, far, [(0, 71, "clean", 5, 4.0)], kind="seven", drive=2.2, dyn=0.2, noise=-55, loose=6)
    band.echo(t, 4 / 3, 0.40, 4, 1500)
    t = s.track("calm", "wind and wire", -28.5, width=1.3, hall=0.25, fx="hp:50 lp:4200:1")
    t.buf += E.bed(n, 120, 2300, 6, 4.0) * F.ride(s, limp=(-3, 2), hook=-3, fours=0, drums=(2, 4), hook2=-3, half=(1, 3), engine=4, hook3=-4)[:, None] * 0.6
    bow = [np.load(P.samples.CACHE + "/" + q["file"]) for q in P.samples.index(P.I + "Brake Drum") if "Bowed" in q["name"]]
    for i, b in enumerate((4, 14, 21, 26, 37, 45, 50, 61)):
        x = bow[i % 2]
        t.hit(x, b * 4 + 1.0, 0.5 / np.abs(x).max(), 0.5 if i % 3 else 0.67, pan=0.6 * (-1) ** i)

    # ---- tension: the band in the yard
    ends = F.last("limp fours hook2 hook3 tail")
    body = [b for b in F("limp hook fours hook2 hook3 tail") if b not in ends]
    limp = [b for b in F("limp hook hook2 hook3 tail") if b not in ends]
    six = F.last("limp hook2 hook3")
    t = s.track("tension", "can", -20.5, fx="hp:32 peak:60:2:1 peak:3000:3:0.8", bus="drums")
    beat(t, "can", "X.x...X.x.X.|X....xX.x.X.", limp, 0.95)
    beat(t, "can", "X.x.X.x.X.x.", six, 0.95)
    beat(t, "can", "X...X...X...", F("fours", -1), 1.0)
    beat(t, "can", "X...........", F.last("fours") + F("drums", -1) + F("engine"), 1.0)
    beat(t, "can", "X....x...xx.", F("half"), 1.0)
    beat(t, "can", "X..X..X..X..", F("climb"), 0.95)
    beat(t, "can", "X..X..X.....", F.last("tail"), 1.0)
    t = s.track("tension", "door", -22, rm=0.12, pan=-0.04, fx="hp:120", bus="drums")
    beat(t, "door dry", "...X.....X..", body, 0.95)
    beat(t, "door dry", ".x.X.X.x.XxX", six, 0.85)
    beat(t, "door dry", ".....-.....-|.-...-.-...-", F("hook hook2 hook3", -1), 0.7)
    beat(t, "door dry", "......X.....", F("half"), 1.0)
    beat(t, "door dry", "........xxXX", F.last("drums half"), 0.9)
    beat(t, "door dry", "X..X..X..X..|X..X..X..X..|X.xX.xX.xX.x|xxxxxxX.X...", F("climb"), 0.9)
    t = s.track("tension", "chain", -26, pan=0.25, fx="hp:1500 peak:4500:-2:0.7", rm=0.06)
    beat(t, "links", "x.ox.ox.ox.o", F("limp fours climb tail"), 0.8)
    beat(t, "links", "x.oxo-x.oxo-", F("hook hook2 hook3"), 0.8)
    beat(t, "hat loose", "x..x..x..x..", F("hook hook2 hook3"), 0.5, -0.5)
    beat(t, "hat loose", "x.....x.....", F("half"), 0.7, -0.5)
    beat(t, "links", "x..x..x..x..", F("drums engine"), 0.8)
    t = s.track("tension", "column", -23.5, stage=0.12, fx="hp:50 peak:105:3:0.8 shelf:1800:2")
    beat(t, "boots loose", "x.....x.....", span(1, F.bars), 0.9, -0.2)
    beat(t, "boots loose", "...x.....x..", span(1, F.bars), 0.9, 0.2, 1.06)
    t.ride = F.ride(s, limp=-1, hook=-2, fours=-1, drums=4, hook2=-3, engine=4, climb=1, hook3=-4)
    t = s.track("tension", "bass guitar", -18.5, fx="hp:28:3 peak:85:2:0.9", bus="low")
    band.bassist(t, low, 52, 0.70, drive=1.4)
    # The kick is on every note of the riff: too deep a dip would hide the bass.
    s.bus("tension", "low", drive=0, press=0.2, duck=3.0)
    t = s.track("tension", "hands", -20, stage=0.06, rm=0.05, fx="hp:60 peak:420:2:0.8", bus="drums")
    beat(t, "palm", "X.....X.....|X.....X.X...", limp, 0.85, -0.08)
    beat(t, "slap", "...X......X.", limp, 0.8, 0.1)
    beat(t, "fingers", "-.o.-o.o-.o.", F("limp hook hook2 half hook3 tail"), 0.8, 0.25)
    beat(t, "palm", "X...X...X...", six + F("fours"), 0.85, -0.08)
    beat(t, "slap", "..X...X...X.", F("fours drums engine climb"), 0.85, 0.1)
    beat(t, "palm", "X.....X.x.x.", F("drums engine climb half"), 0.9, -0.08)
    t = s.track("tension", "pairs of strings", -21.5, stage=0.1, rm=0.06, fx="hp:240 peak:950:4:1 lp:4200:2")
    band.players_(t, lambda tk: front.course(tk, plucked, 0.7), [(-0.15, 73, "clean", 4, 0.0)], kind="seven", dyn=0.9, loose=3.5, drive=1.6)
    t = s.track("tension", "chugs", -24, rm=0.03, fx="hp:70")
    hold = [band.Hit(h.at, min(h.dur, 0.62), h.root, h.mute or h.dur < 0.6, h.marks) for h in whole]
    rig.wall(t, hold, ((-1, "knife", 2.0), (1, "knife", -2.0)), 0.85, first=0, length=0.85, loose=4.5)
    t = s.track("tension", "dragged string", -22, rm=0.05, fx="hp:85")
    band.players_(t, lambda tk: scrap.drag(tk, single, 0.75), [(-0.9, 53, "knife", 1, 2.0), (0.9, 54, "knife", 2, -2.0)], kind="seven", loose=5, drive=1.3)
    t = s.track("tension", "oil drums", -22.5, stage=0.1, rm=0.08, fx="hp:42 peak:2500:-2:0.7", bus="drums")
    beat(t, "barrel high", "......x.x.x.", F("limp tail"), 0.7, -0.35)
    beat(t, "barrel", "..o..x.....x", F("hook hook2 hook3"), 0.7, 0.35)
    beat(t, "barrel low", "X...x...x...", F("fours"), 0.85, -0.2)
    beat(t, "barrel high", "..x...x...x.", F("fours"), 0.6, 0.4)
    beat(t, "barrel low", "X..x..x.x.x.|X..x..x.xxxx", F("drums"), 1.0, -0.25)
    beat(t, "barrel", "..xoxx.x.x.x|.xxoxx.x.xxx", F("drums"), 0.85, 0.3, gaps={F.last("drums")[0]: 3})
    beat(t, "barrel low", "x.....o..o..", F("half"), 0.8, -0.2)
    beat(t, "barrel low", "X..x..x.x.x.", F("engine climb"), 0.9, -0.3)
    beat(t, "barrel", "..x..o.x.x.x|..xoxo.x.xxx", F("engine climb"), 0.75, 0.35)
    t = s.track("tension", "scrap", -24.5, stage=0.2, rm=0.1, fx="hp:220 lp:8000 peak:2600:-4:0.7")
    beat(t, "drum iron", "........x.x.|.....o..x.x.", F("limp tail"), 0.8, 0.45, 0.8)
    beat(t, "drum iron", "x...x...x...", F("fours"), 0.8, 0.4, 0.7)
    beat(t, "hatch", "..o..o......|....o......o", F("hook hook2 hook3"), 0.7, -0.5)
    beat(t, "drum iron", "......X.....", F("half"), 0.7, 0.3, 0.55)
    beat(t, "hatch", "...x.....x..|...x.x...x.x", F("drums engine"), 0.85, -0.35)
    beat(t, "drum iron", "x..o..x.x.x.", F("drums engine climb"), 0.8, 0.45, 0.8)
    beat(t, "roof", "x...........", list(F.at.values()), 0.7, -0.2)
    t = s.track("tension", "engine room", -24.5, stage=0.08, pan=0.05, fx="hp:60 lp:4500:1 peak:2400:-3:0.7")
    for i, (k, d) in enumerate((("hook", 2), ("fours", 2), ("hook2", 2.67), ("half", 1.33), ("limp", 2))):
        lay(t, scrap.rev(d, seed=i + 1), F.at[k] * 4 - d, 1.0)
    lay(t, scrap.crank(6), F.at["climb"] * 4 - 7, 0.9)
    lay(t, scrap.rev(7, 16, 90, seed=9), F.at["hook3"] * 4 - 8, 0.8)

    # ---- battle: all of them at once
    lean = band.give_way(s, [("...X.....X..", body), ("......X.....", F("half"))], 2.0)
    t = s.track("battle", "hands", -17, stage=0.05, rm=0.05, fx="hp:60 peak:420:2:0.8 shelf:3500:3", bus="drums")
    beat(t, "palm", "X.....X.....|X.....X.X...", limp, 1.0, -0.08)
    beat(t, "slap", "...X......X.|...X.x....X.", limp, 1.0, 0.1)
    beat(t, "fingers", "-.o.oo.oo.oo|-.o.-o.-.o.x", limp, 0.9, 0.25)
    beat(t, "palm", "X...X...X...", six + F("fours"), 1.0, -0.08)
    beat(t, "slap", "..X...X...X.", six + F("fours"), 0.95, 0.1)
    beat(t, "fingers", "-o.o-o.o-o.o", six + F("fours"), 0.85, 0.25)
    beat(t, "palm", "X..x..X.x.x.", F("drums engine climb"), 1.0, -0.08)
    beat(t, "slap", "..xX.x.X.X.X", F("drums engine climb"), 1.0, 0.12)
    beat(t, "fingers", "oo.ooo.o.o.o", F("drums engine climb"), 0.9, 0.3)
    beat(t, "palm", "X.....x..x..", F("half"), 1.0, -0.08)
    beat(t, "slap", "......X....x", F("half"), 1.0, 0.1)
    beat(t, "fingers", "-.oo.o.oo.oo", F("half"), 0.9, 0.25)
    t = s.track("battle", "pairs of strings", -17.2, stage=0.08, rm=0.06, width=0.9, fx="hp:240 peak:950:5:1 peak:2700:3:1 lp:5200:2")
    band.players_(t, lambda tk: front.course(tk, plucked, 0.95, drone=drone), [(-0.3, 71, "wall", 4, 0.0), (0.35, 72, "knife", 7, 5.0)], kind="seven", dyn=0.9, loose=3.5, drive=0.7)
    t = s.track("battle", "wall", -21, rm=0.03, fx="hp:62 peak:380:3:1 lp:4200:1")
    rig.wall(t, whole, ((-1, "wall", 4.0), (1, "wall", -3.0)), 0.95, 1.2, first=2, loose=4.5)
    t.ride = lean
    t = s.track("battle", "dragged string", -20.5, rm=0.04, fx="hp:75 peak:900:2:0.8")
    band.players_(t, lambda tk: scrap.drag(tk, single, 0.95, 2.4), [(-1, 61, "wall", 3, 4.0), (1, 62, "wall", 4, -3.0), (-0.7, 63, "knife", 6, -5.0), (0.7, 64, "knife", 7, 5.0)], kind="seven", loose=5, drive=1.6)
    t.ride = lean
    t = s.track("battle", "second pair", -25, rm=0.04, fx="hp:90")

    def noise(p):
        for q in (0, 1 / 3):
            p.chord(38, F.last("hook")[0] * 4 + 2 + q, 0.3, 0.6, True)
    rig.wall(t, whole, ((-0.75, "knife", -5.0), (0.75, "knife", 5.0)), 0.9, 1.2, high=1.0, first=4, loose=6, more=noise)
    t.ride = lean
    t = s.track("battle", "scrapes", -26, rm=0.05, fx="hp:150")

    def scrape(tk):
        for k in ("fours", "half", "tail"):
            tk.scrape(F.at[k] * 4 - (2 if tk.push > 0 else 1.6), 1.5, 0.7, k != "half")
    band.players_(t, scrape, [(-0.8, 35, "knife", 6, 3.0), (0.8, 36, "knife", 7, -3.0)])
    t = s.track("battle", "bottleneck", -25, stage=0.14, rm=0.1, width=0.8, fx="hp:200 lp:4000:2 peak:1500:1:0.8")
    band.players_(t, lambda tk: scrap.bottleneck(tk, line, 0.9), [(-0.4, 65, "lead", 8, 0.0), (0.35, 66, "knife", 9, 7.0)], kind="seven", dyn=0.12, loose=5, drive=1.4)
    t = s.track("battle", "bottleneck below", -23.5, stage=0.1, pan=0.05, fx="hp:130 lp:3400:2")
    band.players_(t, lambda tk: scrap.bottleneck(tk, under, 0.9), [(-0.65, 67, "lead", 5, 3.0), (0.65, 68, "lead", 6, -3.0)], kind="seven", dyn=0.12, loose=5)
    t = s.track("battle", "big can", -20.5, fx="hp:30 peak:55:3:1 peak:3000:3:0.8", bus="drums")
    beat(t, "can big", "X.....X.x.X.", [b for b in limp if b not in F("hook3")], 0.95)
    beat(t, "can big", "X.oXooX.oXoo|X.oX.oX.xXx.", F("hook3", -1), 0.9)
    beat(t, "can big", "X.x.X.x.X.x.", six, 1.0)
    beat(t, "can deep", "X...X...X...", F("fours", -1), 1.0)
    beat(t, "can deep", "X...........", F.last("fours") + F("drums engine"), 1.0)
    beat(t, "can deep", "X....x...xx.", F("half"), 1.0)
    beat(t, "can big", "X..X..X..X..", F("climb", -1), 0.95)
    beat(t, "can big", "X..X..X.....", F.last("tail"), 1.0)
    t = s.track("battle", "door", -18, rm=0.06, fx="hp:105 peak:2600:-1.5:0.8", bus="drums")
    beat(t, "door", "...X.....X..", body, 1.0)
    beat(t, "door", ".....x...x.X", six, 0.95)
    beat(t, "door", "......X.....", F("half"), 1.05)
    beat(t, "door", ".........xXX", F.last("drums half"), 0.95)
    beat(t, "door", "xxxxxxX.X...", F.last("climb"), 0.95)
    t = s.track("battle", "oil drums", -21, stage=0.08, rm=0.1, fx="hp:40 peak:2500:-2:0.7", bus="drums")
    beat(t, "barrel low", "X..x..x.x.x.|X..x..x.xxxx", F("drums"), 1.0, 0.3)
    beat(t, "barrel high", "..x..x.x.x.x|.x.xx..x.x.x", F("drums climb"), 0.9, -0.45, gaps={F.last("drums")[0]: 3})
    beat(t, "barrel low", "X..x..x.x.x.", F("engine climb"), 1.0, 0.3)
    beat(t, "barrel", ".........xxx", [F.at[k] + 3 for k in ("limp", "hook", "hook2", "hook3")], 0.9, -0.35)
    beat(t, "barrel low", ".........xxx", F.last("limp hook hook2"), 0.95, 0.35)
    beat(t, "barrel low", "X..o..x..xx.", F("half"), 0.9, 0.25)
    beat(t, "barrel high", "X.....x.x.x.", F("hook3 limp"), 0.7, 0.35)
    t = s.track("battle", "tin", -24.5, stage=0.1, fx="hp:380 peak:2400:-4:0.6")
    beat(t, "roof", "X...........", list(F.at.values()) + F("half")[::2], 0.95, 0.25)
    beat(t, "china", "x...........", [F.at[k] + q for k in ("hook", "fours", "hook2", "half", "hook3") for q in (0, 4)], 0.8, -0.3)
    beat(t, "trash", "x..x..x..x..", F("limp fours tail"), 0.55, 0.45)
    beat(t, "trash", "x.xx.xx.xx.x", F("hook3"), 0.55, 0.45)
    beat(t, "hatch", "x..x..x..x..", F("hook hook2"), 0.6, 0.45, 1.5)
    t = s.track("battle", "yard", -23.5, rm=0.12, stage=0.12, fx="hp:120 lp:8500 peak:2600:-4:0.7")
    beat(t, "forge", "........x.x.", F("limp hook3 tail"), 0.8, -0.35, 1.1)
    beat(t, "drum iron", "X...X...X...", F("fours"), 0.9, -0.4, 0.6)
    beat(t, "forge", "...X.....X..", F("drums engine"), 0.95, -0.15)
    beat(t, "anvil", "..x...x...x.", F("drums engine")[1::2], 0.55, 0.5, 0.8)
    beat(t, "drum iron", "..x.x..x.x.x", F("hook hook2"), 0.6, -0.5, 1.2)
    beat(t, "forge", "......X.....", F("half"), 0.9, 0.2, 0.8)
    t = s.track("battle", "engines", -23.5, stage=0.1, fx="hp:55 lp:5000:1 peak:2400:-3:0.7")
    for i, (k, d) in enumerate((("hook", 2.67), ("fours", 2), ("hook2", 2.67), ("half", 2), ("hook3", 1.33), ("limp", 2.67))):
        lay(t, scrap.rev(d, 18, 88, seed=i + 11, drive=4.0), F.at[k] * 4 - d, 1.0)
    for i, b in enumerate((2, 6)):
        lay(t, scrap.grinder(3, 300 + 14 * i, i + 1), (F.at["half"] + b) * 4 + 1, 0.4)
    t = s.track("battle", "drops", -21.5, fx="hp:27 lp:130", bus="drums")
    for k in ("limp", "hook", "fours", "drums", "hook2", "half", "hook3", "tail"):
        P.drum("sub").play(t, F.at[k] * 4, 1.0)
    return s
