"""United Kingdom: dry, quick and level, G dorian at 126. Everything goes in
three, three and two; a rope drum beside the kit, two lead guitars in thirds,
and a tune that goes in threes and two as well, at half the speed."""
import band
import engine as E
import front
import players as P
import rig
from engine import Song
from players import beat, span
from rig import lay

F = rig.Form("riff 8 verse 8 tune 8 break 4 duel 8 tune2 8 drop 8 bridge 4 climb 4 tune3 8 tail 4")
A1, A2, A3 = "G! . g G! . g A = G! . g G! . g C =", "G! . g G! . g A = F! . f F! . f D =", "Bb! . bb A! . a F = D! . d E! . e F ="
RIFF = [A1, A2, A1, A3]
T = ["G! . g G! . g C! = G! . g G! . g G =", "D! . d D! . d F! = D! . d D! . d F =", "Bb! . bb Bb! . bb F! = Bb! . bb Bb! . bb F =", "G! . g G! . g G = F! . f F! . f F =",
     "G! . g G! . g C! = G! . g G! . g G =", "D! . d D! . d D = F! . f F! . f F =", "C! . c C! . c C = C! . c C! . c E! =", "D! . d D! . d D = D! . . D! . . D! ."]
V1, V2, V3 = "g! . g g . g G! = . g g . g g A! =", "g! . g g . g F! = . g g . g g D! =", "bb! . bb a! . a F! = . d d . d d F! ="
VERSE = [V1, V2, V1, V3, V1, V2, V1, "C! . . C! . . D! . . . . . . . . ."]
REST = "." + " ." * 15
DROP = ["G!~ = = = = = = = = = F! = G! = . .", "Bb! = = = = = = = C! = = = D! = = =", "F!~ = = = = = = = = = D! = F! = . .", "C! = = = = = = = D! = = = F! = = =",
        "G!~ = = = = = = = = = F! = G! = . .", "Bb! = = = = = = = C! = = = D! = = =", "F!~ = = = = = = = = = D! = F! = . .", "C! = = = = = = = D! = D! = . . . ."]
CLIMB = ["d! . d d . d D = d . d D . d D =", "e! . e e . e E = e . e E . e E =", "f! . f f . f F = f . f F . f F =", "D! . d D! . d D! = D! . D! . D! . . ."]
TAIL = [A1, A2, A1, "G! . . G! . . F! . . . D! . F! . . ."]
P1 = "D5:1.5 E5:1.5/ C5:1 | D5:3~ A4:1 | Bb4:1.5 C5:1.5 A4:1 | G4:3~ r:1"
P2 = "D5:1.5 E5:1.5/ C5:1 | D5:2 F5:2/ | G5:1.5 E5:1.5 C5:1 | D5:3~ r:1"
DORIAN = (0, 2, 3, 5, 7, 9, 10)
# One guitar asks, the other answers, at last both.
ASK = ["G' . g' Bb' . bb' A' . a' C' . c' Bb' . A' =", "F_' . f_' A' . a' G' . g' Bb' . bb' C' . D' ="]
# The rope drum, thirty-seconds to a bar.
h1, h2, h3, h4 = "X.-.o.X.-.o.X.-.", "X.-.o.X.--..X-o-", "X.--x.--X.--x.--", "x---x---X-o-X-X-"

P.DRUMS.update({
    # Wood and wire in a dead room.
    "uk kick": lambda: P.Stack(("uk kick dry", 1.0, 1.0), heavy=0.7),
    "uk kick dry": lambda: P.Made(*band.kicks(49, 0.08, 3.0, 2.2, 230, real=0.6, long=0.20)),
    "uk snare": lambda: P.Made(*band.snares(1.06, 205, 1.25, 0.08, 0.09, 1.9, rattle=0.45, seed=31)),
    # Tight gut, much wire: made for rolls.
    "side drum": lambda: P.Made(*band.snares(1.30, 235, 1.2, 0.08, 0.06, 1.7, rattle=1.4, tone=0.25, ring=0.13, seed=33)),
    "uk snare big": lambda: P.Made(*band.snares(0.95, 188, 1.2, 0.26, 0.13, 2.3, rattle=0.55, seed=32)),
    "engine": lambda: P.Made(*[band.knock(68 + 3 * i, i) for i in range(4)]),
})


def uk():
    s = Song(F.bars, "United Kingdom")
    s.form = F.ride(s, verse=-1.5, tune=0, **{"break": (-9, -7)}, duel=-2.5, tune2=0, drop=1, bridge=-8, climb=(-6, -1), tune3=0.5)
    # A small wooden room; the middle of the sound, not its ends.
    s.space = dict(secs=0.30, lo=250, hi=4200, much=-8, pre=5, ring=((410, 6), (980, 4)))
    s.shape = ((50, 1), (120, 0.5), (700, 2), (1600, 2.5), (3500, 1), (9000, -1))
    n = s.n
    parts = dict(riff=RIFF * 2, verse=VERSE, tune=T, **{"break": ["G!~ = = = = = = = . . . . . . . .", REST, REST, ". . . . . . . . . . . . G! . . ."]}, duel=[REST] * 8, tune2=T, drop=DROP,
                 bridge=[REST] * 4, climb=CLIMB, tune3=(T, 2), tail=TAIL)
    riff = rig.riffs(F, "D2", **parts)
    walk = ["G! . g D . d F = E . e D . d F =", "D! . d D . d F = A . a A . a C =", "Bb! . bb Bb . bb A = F . f F . f A =", "G! . g G . g D = F . f F . f E ="]
    low = rig.riffs(F, "D1", **{**parts, "duel": (walk * 2), "bridge": [w.lower() for w in walk], "break": [REST, REST, "g . g g . g g . g . g g . g g .", "g . g g . g g . g . g g . . . ."],
                                "tune": [T[0], "D! . d D! . d F! = A! . a A! . a F ="] + T[2:]})
    tune = band.melody(P1 + " | " + P2, F.at["tune"]) + band.melody(P1 + " | " + P2, F.at["tune2"]) + band.melody(P1 + " | " + P2, F.at["tune3"], 2)
    under = rig.third(tune[:len(tune) * 2 // 3], DORIAN, 7, -2) + rig.third(tune[len(tune) * 2 // 3:], DORIAN, 9, -2)
    side = {d: rig.riffs(F, "G2", duel=[c if (i % 2 == 0) == (d < 0) or i > 5 else REST for i, c in enumerate([ASK[0], ASK[0], ASK[1], ASK[1]] * 2)]) for d in (-1, 1)}

    # ---- calm: an engine that limps in threes and two, the bass over it
    t = s.track("calm", "engine", -25.5, stage=0.05, fx="hp:38 lp:2600:1")
    beat(t, "engine", "X..x..X.X..x..X.", span(1, F.bars), 0.8)
    t.ride = F.ride(s, drop=-3, tune=-2, tune2=-2)
    t = s.track("calm", "bass", -20.5, rm=0.04, fx="hp:32 lp:2600:1", bus="low")
    slow = [band.Hit(h.at, max(h.dur, 0.45), h.root, False, "") for h in low if h.at * 4 % 16 in (0, 3, 6, 8, 11, 14) and h.at * 4 % 1 == 0]
    band.bassist(t, slow, 14, 0.8, v=0.6)
    s.bus("calm", "low", drive=0, press=0.2, duck=0)
    t = s.track("calm", "rope drum far off", -27, stage=0.25, hall=0.12, pan=0.2, fx="hp:110 lp:4500:1")
    beat(t, "field drum", f"{h1}{h1}|{h1}{h2}", F("riff verse duel tail"), 0.45)
    beat(t, "field drum", "X.....X.....X...X.....X.....X...", F("tune tune2 tune3 bridge break"), 0.45)
    t = s.track("calm", "column far off", -28, stage=0.25, hall=0.12, fx="hp:50")
    beat(t, "boots far", "x...x...x...x...", span(1, F.bars), 0.8)
    t = s.track("calm", "guitar through a wall", -22.5, stage=0.15, hall=0.1, pan=-0.15, width=1.3, fx="hp:220 lp:1900:2 peak:800:2:0.8")

    def far(tk):
        band.sing(tk, [(a, d, m - 12, k) for a, d, m, k in tune], 0.6)
        for d in (-1, 1):
            for h in side[d]:
                tk.string(h.root, h.at, h.dur + 0.1, 0.5, 0.0 if not h.mute else 2.0, s=1)
        for b, r in ((52, 55), (53, 58), (54, 53), (55, 60), (56, 55), (57, 58), (58, 53)):
            tk.tremolo(r, (b - 8) * 4, 3, 0.36, 4, (0, 7))
    band.players_(t, far, [(0, 71, "clean", 5, 0.0)], kind="seven", drive=1.2, dyn=0.2, noise=-55)
    band.echo(t, 0.75, 0.35, 4, 1700)
    t = s.track("calm", "yard", -31, width=1.3, hall=0.1, fx="hp:40 lp:4500:1")
    t.buf += E.bed(n, 100, 2400, 6, 4.5) * 0.6 + rig.hum(n, 31, 0.14)
    t = s.track("calm", "steel", -28.5, hall=0.3, stage=0.2, width=1.2, fx="hp:150 lp:6500:1 peak:2200:-3:0.7")
    for i, b in enumerate(range(3, F.bars, 5)):
        P.drum(("rail", "pipe", "clank")[i % 3]).play(t, b * 4 + (1.5, 2.75, 2.25)[i % 3], 0.5, (-.5, .4, .1)[i % 3], 1.12)

    # ---- tension: rope drum, dry kit, bass, the riff under the palm
    full = F("riff verse duel tail", 0) + F("tune tune2 tune3")
    t = s.track("tension", "kick", -21, fx="hp:34 peak:60:2:1 peak:3600:4:0.8", bus="drums")
    beat(t, "uk kick", "X..x..X.X..x..X.|X..x..X.X..x..Xx", [b for b in full if b not in F.last("tune tune2 tune3 tail verse")], 0.95)
    beat(t, "uk kick", "X..X..X.X..X..X.", F.last("tune tune2 tune3"), 1.0)
    beat(t, "uk kick", "X..X..X.........", F.last("verse"), 1.0)
    beat(t, "uk kick", "X..X..X...X.X...", F.last("tail"), 1.0)
    beat(t, "uk kick", "X.......X.......", F("break bridge"), 0.95, gaps={F.last("break")[0]: 2})
    beat(t, "uk kick", "X.........x.x...|X.......x.x.....", F("drop", -1), 1.0)
    beat(t, "uk kick", "X.......x.x.....", F.last("drop"), 1.0)
    beat(t, "uk kick", "X...X...X...X...", F("climb", -1), 0.95)
    beat(t, "uk kick", "X..X..X.X.X.X...", F.last("climb"), 1.0)
    t = s.track("tension", "snare", -22, pan=-0.05, fx="hp:120 peak:1500:2:0.7", bus="drums")
    beat(t, "uk snare", "....X.......X...", [b for b in full if b not in F.last("verse tail")], 0.95)
    beat(t, "uk snare", ".-....-..-....-.", F("riff verse tune duel"), 0.6)
    beat(t, "uk snare", "........X.......", F("drop", -1), 1.0)
    beat(t, "uk snare", "........X.X.....", F.last("drop"), 1.0)
    beat(t, "uk snare", "X...X...X...X...", F("climb", -2), 0.85)
    beat(t, "uk snare", "X.X.X.X.X.X.X.X.", [F.at["climb"] + 2], 0.9)
    beat(t, "uk snare", "X..X..X.X.X.X...", F.last("climb"), 1.0)
    beat(t, "uk snare", "......X.xxXXX...", F.last("verse"), 0.95)
    beat(t, "uk snare", "............xxxX", F.last("tail"), 0.9)
    t = s.track("tension", "rope drum", -23, stage=0.05, rm=0.05, pan=0.18, fx="hp:110 peak:420:2:0.9 shelf:3000:3", sat=4)
    beat(t, "field drum", f"{h1}{h1}|{h1}{h2}|{h1}{h1}|{h1}{h3}", F("riff verse duel tail"), 0.62)
    beat(t, "field drum", f"{h1}{h1}|{h1}{h2}", F("tune tune2 tune3"), 0.62)
    beat(t, "field drum", f"{h1}{h2}|{h3}{h4}", F("break", -1) + F("bridge"), 0.92)
    beat(t, "field drum", f"{h1}{h2[:8]}........", F.last("break"), 0.95)
    beat(t, "field drum", f"{h3}{h3}|{h3}{h4}", F("climb", -1), 0.85)
    t.ride = F.ride(s, **{"break": 5}, bridge=5, duel=1, drop=-3)
    t = s.track("tension", "hats", -29, pan=0.3, fx="hp:3000 shelf:9000:-2")
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", F("riff duel tail"), 0.8)
    beat(t, "hat tight", "x..x..x.x..x..x.", F("verse bridge climb"), 0.8)
    beat(t, "hat loose", "x...x...x...x...", F("tune tune2 drop tune3"), 0.75)
    t = s.track("tension", "column", -24.5, stage=0.08, fx="hp:55 peak:110:3:0.8 shelf:1800:3")
    beat(t, "boots left", "X.......X.......", span(1, F.bars), 0.95, -0.15)
    beat(t, "boots right", "....X.......X...", span(1, F.bars), 0.95, 0.15)
    t.ride = F.ride(s, **{"break": 5}, bridge=4, tune=-3, tune2=-3, tune3=-4)
    t = s.track("tension", "bass guitar", -18.5, fx="hp:32:3 peak:98:3:0.9 peak:900:2:0.8", bus="low")
    band.bassist(t, low, 212, 0.66, mute=1.2, length=0.9, drive=1.1)
    s.bus("tension", "low", drive=0, press=0.2, duck=4.5)
    # The bass gallops, the guitars strike and let ring.
    ringing = front.through(riff)
    t = s.track("tension", "bass in front", -21.5, fx="hp:110 peak:850:3:0.8 peak:2200:4:0.8 lp:6000:1")
    band.bassist(t, low, 213, 0.25, 0.85, mute=0.9, length=0.94, drive=1.5, split=170)
    t = s.track("tension", "open guitars", -24, fx="hp:130 peak:700:3:0.8")
    rig.wall(t, ringing, ((-0.95, "knife", 1.0), (0.95, "knife", -1.0)), 0.75, 0.6, low=-4.0, first=0)
    t = s.track("tension", "duel", -22, rm=0.03, fx="hp:120")
    for d in (-1, 1):
        band.players_(t, lambda tk: tk.play(side[d], 0.85, 2.0, 0.8, chug=(0,)), [(0.9 * d, 251 + d, "knife", 20 + d, d)], kind="seven", chord=(0,))
    t = s.track("tension", "low toms", -24, rm=0.06, fx="hp:42", bus="drums")
    beat(t, "tom 22", "x.....x.......x.|x.....x...x.x...", F("drop", -1), 0.85)
    beat(t, "tom 22", "........x..x..xx", F.last("riff duel tune"), 0.9)
    beat(t, "tom 22", "X..x..X.X..x..X.", F("break", -1) + F("bridge climb"), 0.75, 0.2)
    t = s.track("tension", "steelwork", -27, stage=0.15, rm=0.08, fx="hp:90 peak:2400:-3:0.7")
    beat(t, "clank", "....x.......x...", F("break", -1) + F("bridge"), 0.8, -0.2, 0.85)
    beat(t, "rail", "x...............", list(F.at.values()), 0.8, 0.2, 1.12)
    t = s.track("tension", "air", -29, stage=0.12, fx="hp:300 peak:2200:-3:0.7")
    for k, d in (("tune", 2), ("tune2", 3), ("drop", 1.5), ("tune3", 8), ("riff", 2)):
        t.add(E.riser(d, 300, 5000, F.at[k]), F.at[k] * 4 - d - (1 if k in ("drop", "tune3") else 0))

    # ---- battle: four guitars, two leads in thirds
    body = [b for b in full if b not in F.last("verse tail")]
    lean = band.give_way(s, [("....X.......X...", body), ("........X.......", F("drop"))], 2.0)
    # What stands in front: a bass guitar through an amplifier that is far
    # too small for it, and a side drum that rolls into every bar.
    t = s.track("battle", "bass in front", -16.8, fx="hp:95 peak:820:4:0.8 peak:2300:5:0.8 lp:6500:1")
    band.bassist(t, low, 214, 0.2, 0.95, mute=0.8, length=0.95, drive=2.0, split=180)
    t = s.track("battle", "side drum", -18.8, rm=0.03, pan=0.12, fx="hp:180 peak:2600:2:0.8")
    r1, r2 = "X...x.-.X.-.x...X...x.-.x-x-x-x-", "X...x.-.X.-.x...--------ooooxxxx"
    beat(t, "side drum", f"{r1}|{r2}", full, 0.85)
    beat(t, "side drum", f"X.-.x.-.X.-.x.-.{r2[16:]}|----oooo----ooooooooxxxx--ooxxXX", F("break", -1) + F("bridge"), 0.95)
    beat(t, "side drum", "----ooooxxxx----ooooxxxxooooxxxx", F("climb", -1), 0.9)
    beat(t, "side drum", "X...............--------ooooxxxx", F("drop"), 0.8)
    t = s.track("battle", "wall", -20, fx="hp:120 peak:1000:-2.5:0.7")
    rig.wall(t, ringing, ((-1, "knife", 1.0), (1, "knife", -1.0)), 0.9, 0.7, low=-4.0, first=2)
    t.ride = lean
    t = s.track("battle", "second pair", -24, fx="hp:130")
    rig.wall(t, ringing, ((-0.75, "wall", -1.5), (0.75, "wall", 1.5)), 0.85, 0.7, low=-3.0, first=4)
    t.ride = lean
    t = s.track("battle", "duel", -18.5, rm=0.03, fx="hp:110")
    for d in (-1, 1):
        band.players_(t, lambda tk: tk.play(side[d], 0.92, 2.0, 0.85, chug=(0,)), [(d, 261 + d, "lead", 23 + d, d)], kind="seven", chord=(0, 12))
    t = s.track("battle", "noise", -26, fx="hp:200 peak:2100:-2:0.8")

    def noise(tk):
        for k in ("tune", "tune2"):
            tk.scrape(F.at[k] * 4 - 1.5, 1.4, 0.7, tk.push > 0)
        for q in (0, 0.75, 1.5):
            tk.dead(F.last("verse")[0] * 4 + 2.25 + q / 2, 0.4)
    band.players_(t, noise, [(-0.7, 235, "knife", 28, -1.0), (0.7, 236, "knife", 29, 1.0)])
    t = s.track("battle", "tune", -20, stage=0.05, rm=0.05, fx="hp:230 lp:4500:2 peak:1700:1:0.8")
    band.players_(t, lambda tk: band.sing(tk, tune, 0.88), [(-0.35, 241, "lead", 30, 0.0)], kind="seven", dyn=0.15, loose=2.5)
    t = s.track("battle", "second voice", -21, stage=0.05, rm=0.05, fx="hp:210 lp:4300:2")
    band.players_(t, lambda tk: band.sing(tk, under, 0.85), [(0.4, 242, "lead", 31, 2.0)], kind="seven", dyn=0.15, loose=2.5)
    t = s.track("battle", "tune synth", -26, stage=0.08, fx="hp:120 lp:2600:2")
    t.buf += band.lead_synth(n, tune, 1200)
    t = s.track("battle", "big kick", -21, fx="hp:32 peak:60:2:1 peak:3200:4:0.8", bus="drums")
    beat(t, "uk kick", "X.....X.X.....X.", body, 0.95)
    beat(t, "uk kick", "X.xxX.xxX.xxX.xx", F("tune3", -1), 0.8)
    beat(t, "kick big", "X.......X.......", F("break", -1) + F("bridge"), 1.0)
    beat(t, "kick big", "X.........x.....", F("drop", -1), 1.0)
    beat(t, "uk kick", "X..X..X.X..X..X.", F.last("tune tune2 tune3"), 1.0)
    t = s.track("battle", "big snare", -18, rm=0.03, fx="hp:110 peak:1300:2:0.7", bus="drums")
    beat(t, "uk snare big", "....X.......X...", body, 1.0)
    beat(t, "uk snare big", "........X.......", F("drop"), 1.05)
    beat(t, "uk snare big", "X..X..X.X.X.X...", F.last("climb"), 0.95)
    t = s.track("battle", "toms", -22, rm=0.05, fx="hp:40", bus="drums")
    beat(t, "tom 18", "x..x..x..x..x.x.", F.last("riff duel tune"), 0.8, -0.3)
    beat(t, "tom 22", "........X..X..XX", F.last("riff duel tune"), 0.95, 0.3)
    beat(t, "tom 22", "X.....x...x.....", F("drop"), 0.9, 0.2)
    beat(t, "tom 18", "..xx.xx...xx.xx.", F("climb", -1), 0.65, -0.3)
    t = s.track("battle", "cymbals", -25, stage=0.06, fx="hp:450 peak:2200:-4:0.6")
    beat(t, "china", "x...............", [F.at[k] + q for k, q in (("riff", 0), ("verse", 0), ("tune", 0), ("tune", 4), ("duel", 0), ("tune2", 0), ("tune2", 4), ("drop", 0), ("drop", 4), ("tune3", 0), ("tune3", 4), ("tail", 0))], 0.95, 0.3)
    beat(t, "china", "x...............", [F.at[k] + q for k in ("riff", "tune", "tune2", "drop", "tune3") for q in (2, 6)], 0.7, -0.35)
    beat(t, "hat loose", "x...x...x...x...", F("riff tail"), 0.7, 0.35)
    beat(t, "trash", "x...x...x...x...", F("tune tune2 tune3"), 0.55, 0.4)
    t = s.track("battle", "forge", -25, rm=0.1, stage=0.08, fx="hp:90 peak:2500:-3:0.7")
    beat(t, "forge", "....X.......X...", F("break", -1) + F("bridge"), 0.9, -0.15, 0.9)
    beat(t, "clank", "x.....x.....x...", F("verse", -1), 0.7, -0.3)
    t = s.track("battle", "drops", -21.5, fx="hp:28 lp:130", bus="drums")
    for k in ("riff", "tune", "break", "tune2", "drop", "tune3"):
        P.drum("sub").play(t, F.at[k] * 4, 1.0, step=1.05)
    t = s.track("battle", "air", -28, stage=0.08, fx="hp:300 peak:2200:-3:0.7")
    for k, d in (("tune", 1.5), ("tune2", 2), ("tune3", 1.2), ("riff", 1.5)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), F.at[k] * 4 - d, 1.0)
    return s
