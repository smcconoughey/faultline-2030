"""North Korea: one pulse of even eighths from the first bar to the last at
116, guitars, bass and synth in unison, boots and hands on every beat, nothing
pushed and nothing late, a siren over it. The notes are C, the tritone over
it and the lowered second."""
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

F = rig.Form("unison 8 hook 8 stair 8 hands 4 hook2 8 half 8 bare 4 climb 4 hook3 8 tail 4")
C = -4  # written on E, played on C
U1, U2 = "E E Bb E | F E Bb E | E E Bb E | B Bb F E", "E E Bb E | F E Bb E | G G F F | Bb Bb Bb Bb"
H = "E E Bb Bb | E E F F | E E E E | E E E E | G G G G | G G F F | E E E F | E E Bb B"
H2 = "E E Bb Bb | E E F F | E E E E | E E E E | G G G G | G G F F | E E Bb Bb"
STAIR = "F F B F | F F B F | G G Db G | G G Db G | A A Eb A | A A Eb A | Bb Bb E Bb"
CLIMB = "G G Db G | A A Eb A | Bb Bb E Bb"
END = "E E Bb E | F E Bb E | E E Bb E"
STOP = "E! . E! . Bb! . . . B! . Bb! . . . . ."
HALF = ["E! = = . e . e . E! = = = . . . .", "Bb! = = . bb . bb . Bb! = = = . . . .", "F! = = . f . f . F! = = = . . . .", "E! = = . e . e . Bb! = = = B! = = =",
        "E! = = . e . e . E! = = = . . . .", "Bb! = = . bb . bb . Bb! = = = . . . .", "G! = = . g . g . F! = = = . . . .", "E! = = = E! = = = . . . . . . . ."]
A1 = "B4:1 B4:1 Bb4:2 | G4:1 G4:1 F4:2 | E4:1 F4:1 G4:1 Bb4:1 | B4:4"
A2 = "D5:1 D5:1 B4:2 | Bb4:1 G4:1 F4:2 | G4:1 F4:1 E4:1 F4:1 | E4:4"


def nkorea():
    s = Song(F.bars, "North Korea")
    s.form = F.ride(s, stair=(-1.5, 0), hands=(-9, -7), half=1, bare=-8, climb=(-6, -1), hook3=0.5)
    # A square of concrete: the walls answer late.
    s.space = dict(secs=0.45, lo=250, hi=3500, much=-11, pre=36)
    s.shape = ((50, 4), (90, 1), (150, 0), (450, 1.5), (1200, 2), (3000, 1), (9000, -1.5))
    s.small = True
    n = s.n

    def notes(low, bass=False):
        out = []
        for k, roots, add in (("unison", U1 + " | " + U2, 0), ("hook", H, 0), ("stair", STAIR, 0), ("hook2", H2, 0), ("climb", CLIMB, 0), ("hook3", H, 3), ("tail", END, 0)):
            out += rig.up(iron.pulse(roots, low, bar=F.at[k]), add)
        for k in ("stair", "hook2", "climb", "tail"):
            out += band.tab(STOP if k != "climb" else "B! B B B B! B B B B! . B! . B! . . .", F.last(k)[0], low)
        if bass:
            out += iron.pulse(" | ".join(["E E E E"] * 4), low, bar=F.at["bare"])
            out += [band.Hit(h.at, h.dur, h.root, True, h.marks) for h in iron.pulse("E E E E | Bb Bb Bb Bb | F F F F | E E Bb B | E E E E | Bb Bb Bb Bb | G G F F | E E E E", low, bar=F.at["half"])]
            out += [band.Hit(F.at["hands"] * 4 + 8 + i / 2, 0.25, band.midi(low), True, "!" if i % 2 == 0 else "") for i in range(12)]
        else:
            out += band.tab(" | ".join(HALF), F.at["half"], low)
        return rig.up(sorted(out, key=lambda h: h.at), C)
    riff, deep = notes("E2"), notes("E1", True)
    tune = band.melody(A1 + " | " + A2, F.at["hook"], C) + band.melody(A1 + " | " + A2, F.at["hook2"], C) + band.melody(A1 + " | " + A2, F.at["hook3"], C + 3)
    climb = band.melody("C5:4 | B4:4 | D5:4 | Db5:4 | E5:4 | Eb5:4 | F5:4 | F#5:2 r:2", F.at["stair"], C)
    wide = band.melody("E5:4 | Bb4:4 | F5:4 | E5:2 Bb4:1 B4:1 | E5:4 | Bb4:4 | G5:2 F5:2 | E5:3 r:1", F.at["half"], C - 12)
    # Nothing is held: the long notes are struck again on every eighth.
    line = rig.drill(sorted(tune + climb + wide), "X.x.X.x.X.x.X.x.")
    beats = [b for b in F("unison hook stair hook2 climb hook3 tail") if b not in F.last("stair hook2 tail")]

    # ---- calm: an empty square and a machine that does not stop
    t = s.track("calm", "pulse", -20.5, rm=0.05, stage=0.05, fx="hp:32 peak:260:-2", bus="low")
    skel = [band.Hit(h.at, 0.5, h.root + 12, h.mute, h.marks) for h in deep]
    skel = sorted(skel + [band.Hit(F.at["hands"] * 4 + i / 2, 0.5, 40 + C, True, "!" if i % 2 == 0 else "") for i in range(16)], key=lambda h: h.at)
    rig.pulse_bass(t, skel, F.ride(s, unison=(-3, 0), hook=-1, stair=(0, 5), hands=(-6, -3), hook2=1, half=(-3, 3), bare=-5, climb=(0, 7), hook3=2, tail=-1), 0.9, 0.4, 0.5, 0.95, 0.075, 0.62)
    t = s.track("calm", "drill far off", -23.5, stage=0.3, hall=0.15, fx="hp:50")
    beat(t, "drill far", "x...x...x...x...", span(1, F.bars), 0.85)
    t.ride = F.ride(s, hands=4, bare=4, half=-2)
    t = s.track("calm", "row of drums far off", -25.5, stage=0.3, hall=0.1, fx="hp:50 lp:1500:1")
    beat(t, "corps low", "X.......X.......", span(1, F.bars), 0.6)
    t = s.track("calm", "hands far off", -27, stage=0.35, hall=0.2, fx="hp:300 lp:3000:1")
    beat(t, "massed hands", "x...x...x...x...", span(1, F.bars), 0.6)
    band.echo(t, 0.5, 0.35, 2, 1800)
    t.ride = F.ride(s, unison=-2, hook=-3, hands=3, bare=3)
    t = s.track("calm", "loom", -31, stage=0.12, pan=0.3, fx="hp:500 lp:6000:1 peak:2400:-3:0.7")
    beat(t, "loom", "x.o.x.o.x.o.x.o.", F("unison hook stair hook2 climb hook3 tail"), 0.6)
    beat(t, "stamp", "x...............", F("unison hook stair hook2 bare tail")[1::2], 0.7, -0.5, choke=0.2)
    t = s.track("calm", "voice of the machine", -22.5, stage=0.2, hall=0.15, fx="hp:150 lp:2000:2")
    t.buf += band.lead_synth(n, sorted(tune + [(a, d, m - 12, k) for a, d, m, k in climb] + wide), 620, square=0.5, glide=0.012, env=0.8)
    band.echo(t, 0.5, 0.35, 5, 1400)
    t = s.track("calm", "guitar through a wall", -26, stage=0.2, hall=0.1, pan=-0.25, fx="hp:220 lp:1700:2")

    def far(tk):
        for h in riff:
            if not h.mute and h.at % 1 == 0:
                tk.string(h.root + 12, h.at, min(h.dur + 0.4, 3), 0.7, 0.2, s=1)
    band.players_(t, far, [(0, 71, "clean", 5, 0.0)], kind="seven", drive=1.4, dyn=0.2, noise=-55, loose=0.6)
    band.echo(t, 0.5, 0.4, 3, 1300)
    t = s.track("calm", "loudspeakers", -29.5, pan=0.2, stage=0.35, vast=0.1, fx="hp:300 lp:2600")
    for i, b in enumerate(range(1, F.bars - 2, 7)):
        lay(t, iron.howl(4 + i % 3, (76, 70, 77, 71)[i % 4] + C, i + 1), b * 4 + 2, 0.7)
    band.echo(t, 0.75, 0.45, 3, 1800)
    t = s.track("calm", "siren far off", -28.5, vast=0.3, hall=0.2, fx="hp:160 lp:1500:2")
    for k, d in (("unison", 0), ("hands", 0), ("bare", 0)):
        lay(t, band.siren(12, 130.8, 370, 1.0), F.at[k] * 4 + d, 0.8)
    t = s.track("calm", "square", -31, width=1.3, hall=0.1, fx="hp:40 lp:4500:1")
    t.buf += E.bed(n, 100, 2400, 21, 4.4) * 0.6 + rig.hum(n, 36, 0.12)

    # What stands in front: two dozen drums on one stroke, and horns of tin
    # that blast the riff and then the hook.
    blasts = [(h.at, min(h.dur, 0.45), h.root + 12, 1.0 if "!" in h.marks else 0.8) for h in riff if not h.mute and h.at // 4 in F("unison stair tail climb half")]
    blasts += [(h.at, 0.45, h.root, 1.0) for h in rig.drill(tune, "X...X...X...X...", -12)]
    blasts += [(F.at[k] * 4 + q, 0.4, 48, 1.0) for k in ("hands", "bare") for q in (0, 8)]

    # ---- tension: the pulse gets a body
    t = s.track("tension", "kick", -20.5, fx="hp:32 peak:58:2:1 peak:3800:6:0.8", bus="drums")
    beat(t, "pile", "X...X...X...X...", beats + F("hands", -1) + F("bare"), 0.95)
    beat(t, "pile", "X...X...X.......", F.last("hands"), 0.95)
    beat(t, "pile", "X.X.X...X.X.....", F.last("stair hook2 tail"), 1.0)
    beat(t, "pile", "X.......X.X.....", F("half"), 1.0)
    t = s.track("tension", "snare", -22, rm=0.08, pan=-0.05, fx="hp:140", bus="drums")
    beat(t, "tin snare dry", "..x...x...x...x.", F("hook hook2 hook3", -1), 0.85)
    beat(t, "tin snare dry", "x.ooxooox.ooxxxx", [F.at["unison"] + 3] + F.last("unison hook"), 0.85)
    beat(t, "tin snare dry", "x.oox.oox.oox.oo", F("stair", -1), 0.8)
    beat(t, "tin snare dry", "........X.......", F("half", -1), 1.0)
    beat(t, "tin snare dry", "..........xxxxxx", F.last("half tail"), 0.85)
    beat(t, "tin snare dry", "x...x...x...x...|x.x.x.x.x.x.x.x.|xxxxxxxxxxxxxxxx|XxxxXxxxX.X.X...", F("climb"), 0.85)
    t = s.track("tension", "hats", -28.5, pan=0.3, fx="hp:3500 shelf:9000:-2", rm=0.04)
    beat(t, "hat machine", "x.x.x.x.x.x.x.x.", F("unison tail half"), 0.8)
    beat(t, "hat machine", "x-o-x-o-x-o-x-o-", F("hook stair hook2 hook3 climb"), 0.8)
    t = s.track("tension", "drill", -21.5, stage=0.1, fx="hp:50 peak:105:3:0.8 shelf:1800:3")
    beat(t, "drill left", "X.......X.......", span(1, F.bars), 0.95, -0.12)
    beat(t, "drill right", "....X.......X...", span(1, F.bars), 0.95, 0.12)
    t.ride = F.ride(s, unison=0, hook=-3, stair=-3, hands=4, hook2=-4, half=0, bare=3, climb=0, hook3=-4)
    t = s.track("tension", "hands", -24, stage=0.15, rm=0.1, fx="hp:300 lp:6500:1")
    beat(t, "massed hands", "X...X...X...X...", span(1, F.bars), 0.85)
    band.echo(t, 0.5, 0.22, 1, 2200)
    t.ride = F.ride(s, unison=1, hook=-3, stair=-2, hands=4, hook2=-4, bare=3, hook3=-4)
    t = s.track("tension", "bass guitar", -18.5, fx="hp:28:3 peak:75:2:0.9", bus="low")
    band.bassist(t, deep, 11, 0.70, mute=1.4, length=0.8)
    s.bus("tension", "low", drive=0, press=0.25, duck=6.0)
    t = s.track("tension", "unison synth", -19.8, stage=0.04, fx="hp:60 lp:5000:1")
    even = [band.Hit(h.at, min(h.dur, 0.5), h.root, h.mute, "!" if not h.mute else "") for h in riff if h.at // 4 not in F("half")]
    y = band.acid(n, even, F.ride(s, unison=(0, 2), stair=(1, 8), hook2=2, climb=(1, 9), hook3=5, tail=2), 2.6, 0.06, 1.6, 2.8, 0.5, 0.55)
    y2 = band.acid(n, even, 1.6 * F.ride(s, stair=(0, 5), climb=(0, 6), hook3=3), 2.0, 0.05, 1.2, 2.4, 0.0, 0.5, up=12)
    t.buf += np.stack([y + 0.4 * y2, y + 0.4 * np.roll(y2, 330)], 1)
    t = s.track("tension", "horns", -21, stage=0.08, fx="hp:70 lp:3600:1")
    for at, d, m, v in blasts:
        t.add(front.horn(m, d, 0.6 * v, (0, 12), 1.8), at)
    t = s.track("tension", "row of drums", -21.5, stage=0.06, fx="hp:48 peak:320:-2:0.8", bus="drums")
    beat(t, "corps low", "X...X...X...X...", beats + F("hands bare"), 0.85, gaps={F.last("hands")[0]: 2})
    beat(t, "corps side", "X.xxX.xxX.xxX.xx", F("stair hands bare", -1), 0.75)
    t = s.track("tension", "chugs", -28, rm=0.04, fx="hp:68")
    hold = [band.Hit(h.at, min(h.dur, 0.5), h.root, h.mute or h.dur < 0.6, h.marks) for h in riff]
    rig.wall(t, hold, ((-1, "knife", 0.0), (1, "knife", 0.0)), 0.85, first=0, length=0.7, loose=0.7)
    t = s.track("tension", "alarm", -26, stage=0.1, rm=0.05, fx="hp:200 lp:2600:1")
    y = band.acid(n, rig.drill(climb, "X.x.X.x.X.x.X.x.", -12), 800, 1.6, 0.08, 1.0, 1.6, 0.5, 0.6)
    t.buf += np.stack([y, y], 1)
    t = s.track("tension", "stamps", -24.5, stage=0.15, rm=0.12, fx="hp:120 peak:2400:-3:0.7")
    beat(t, "stamp", "x.......x.......", beats, 0.85, 0.25)
    beat(t, "pipe", "..o...o...o...o.", F("hook hook2 hook3"), 0.6, -0.4, 1.06, choke=0.1)
    beat(t, "anvil", "X.......X.......", F("hands bare"), 0.6, 0.35, 0.9, choke=0.4)
    t = s.track("tension", "low toms", -23.5, rm=0.08, fx="hp:42", bus="drums")
    beat(t, "tom 22", "x.x.x.x.x.x.x.x.", F("stair climb", -1), 0.8)
    beat(t, "tom 22", "x.x.x.x.x.x.xxxx", F.last("unison hook hands"), 0.9)
    beat(t, "tom 22", "X...x...X...x...", F("half"), 0.95)

    # ---- battle: everything on the same stroke
    t = s.track("battle", "horns", -17.8, fx="hp:55 lp:6500:1 peak:1200:2:0.8", sat=8)
    for at, d, m, v in blasts:
        t.add(front.horn(m, d, v, (0, 12, -12), 7.0, scoop=0.5), at)
        t.add(np.roll(front.horn(m + 6 if at // 4 not in F("hook hook2 hook3") else m, d, 0.5 * v, (0, 12), 3.0, 1), 500, axis=0), at)
    t = s.track("battle", "row of drums", -17.2, fx="hp:46 peak:320:-2:0.8", bus="drums")
    beat(t, "corps low", "X...X...X...X...", beats + F("bare") + F("hands", -1), 1.0)
    beat(t, "corps low", "X...X...X.......", F.last("hands"), 1.0)
    beat(t, "corps low", "X.X.X...X.X.....", F.last("stair hook2 tail"), 1.0)
    beat(t, "corps low", "X...x...X.x.x.x.", F("half"), 1.0)
    beat(t, "corps side", "X.xxX.xxX.xxX.xx", beats + F("bare") + F("hands", -1), 0.9)
    beat(t, "corps side", "XxxxXxxxXxxxXxxx", F.last("unison hook half"), 0.9)
    t = s.track("battle", "wall", -24, fx="hp:80")
    rig.wall(t, riff, ((-1, "wall", 0.0), (1, "wall", 0.0)), 0.95, 1.1, first=2, length=0.75, loose=0.7)
    t = s.track("battle", "hook", -25, stage=0.12, rm=0.08, width=0.8, fx="hp:180 lp:4000:2 peak:1500:1:0.8")
    band.players_(t, lambda tk: band.sing(tk, [(h.at, h.dur, h.root, "") for h in line], 0.88, hold_=0.75), [(-0.35, 41, "lead", 8, 0.0), (0.35, 42, "lead", 9, 0.0)], kind="seven", dyn=0.15, loose=1.0)
    t = s.track("battle", "hook synth", -23, stage=0.1, fx="hp:120 lp:3800:2")
    y = band.acid(n, line, 1500, 2.2, 0.07, 1.2, 2.0, 0.5, 0.6)
    t.buf += np.stack([y, y], 1)
    t = s.track("battle", "big kick", -20.5, fx="hp:30 peak:55:3:1 peak:3200:5:0.8", bus="drums")
    beat(t, "pile big", "X...X...X...X...", [b for b in beats if b not in F("hook3")] + F("hands", -1) + F("bare"), 1.0)
    beat(t, "pile big", "X.x.X.x.X.x.X.x.", F("hook3"), 0.95)
    beat(t, "pile big", "X.......X.......", F("half"), 1.0)
    beat(t, "pile big", "X.X.X...X.X.....", F.last("stair hook2 tail"), 1.0)
    t = s.track("battle", "snare", -21.5, rm=0.03, fx="hp:120 peak:190:2:1", bus="drums")
    beat(t, "tin snare", "X...X...X...X...", [b for b in beats if b not in F("climb")], 0.95)
    beat(t, "tin snare", "..--..--..--..--", F("stair hook2", -1), 0.9)
    beat(t, "tin snare", "..oo..oo..oo..oo", F("hook3"), 0.85)
    beat(t, "tin snare", "........X.......", F("half", -1), 1.05)
    beat(t, "tin snare", "xxxxxxxxxxxxxxxx", F.last("unison hook"), 0.8)
    beat(t, "tin snare", "X...X...X...X...|X.X.X.X.X.X.X.X.|xxxxxxxxxxxxxxxx|XxxxXxxxX.X.X...", F("climb"), 0.85)
    t = s.track("battle", "toms", -21.5, rm=0.08, fx="hp:42", bus="drums")
    beat(t, "tom 22", "X...X...X...X...", F("stair climb", -1), 0.95, 0.3, 1.0)
    beat(t, "tom 18", "..x...x...x...x.", F("stair", -1), 0.9, -0.3, 1.0)
    beat(t, "tom 22", "X...x...X...x.x.", F("half"), 1.0, 0.2, 0.95)
    t = s.track("battle", "trash", -25, stage=0.08, fx="hp:450 peak:2200:-4:0.6")
    beat(t, "china", "x...............", [F.at[k] + q for k in ("unison", "hook", "stair", "hook2", "half", "hook3") for q in (0, 4)] + F("half")[::2] + [F.at["hands"], F.at["tail"]], 0.9, 0.3)
    beat(t, "trash", "x...x...x...x...", F("hook hook2 hook3"), 0.55, 0.4)
    beat(t, "hat loose", "x.x.x.x.x.x.x.x.", F("stair unison tail", -1), 0.6, 0.35)
    t = s.track("battle", "massed hands", -22, stage=0.12, rm=0.12, fx="hp:260 lp:7000:1")
    beat(t, "massed hands", "X...X...X...X...", span(1, F.bars), 1.0)
    band.echo(t, 0.5, 0.25, 2, 2400)
    t.ride = F.ride(s, unison=0, hook=-3, stair=-2, hands=4, hook2=-4, bare=3, hook3=-5)
    t = s.track("battle", "stamps", -24, rm=0.12, stage=0.12, fx="hp:110 peak:2500:-3:0.7")
    beat(t, "stamp", "X...x...X...x...", beats, 0.9, -0.2)
    beat(t, "forge", "X...............", list(F.at.values()) + F("hands bare"), 0.9, 0.0, 1.1)
    t = s.track("battle", "stabs", -24, rm=0.05, fx="hp:150 lp:4000:1")
    for h in riff:
        if not h.mute and h.at % 1 == 0 and h.at // 4 in F("unison tail"):
            t.add(band.stab(h.root + 12, 0.24, (0, 6, 12), 2100, 3, 0.12) * 0.5, h.at)
    t = s.track("battle", "siren", -27, vast=0.15, stage=0.2, fx="hp:200 lp:2800:2")
    for k in ("hands", "bare", "unison"):
        lay(t, band.siren(16 if k != "unison" else 12, 130.8, 370, 1.0), F.at[k] * 4, 1.0)
    t = s.track("battle", "drops", -21.5, fx="hp:26 lp:130", bus="drums")
    for k in ("unison", "hook", "stair", "hands", "hook2", "half", "hook3", "tail"):
        P.drum("sub").play(t, F.at[k] * 4, 1.0, step=0.89)
    t = s.track("battle", "air", -28, stage=0.1, fx="hp:300 peak:2200:-3:0.7")
    for k, d in (("hook", 1), ("stair", 2), ("hook2", 1.2), ("hook3", 1.2), ("unison", 1.5)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), F.at[k] * 4 - d, 1.0)
    return s
