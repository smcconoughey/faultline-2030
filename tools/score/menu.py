"""The menu theme, sixty bars round, and the two stingers for the end of a
match: the same band, boots and machines as in the battle scores. All three
share one tune, made of short notes that push into long ones: C to D, F to
G, and down A, G, F, D. The hook of the United States takes its push from C
to D and its turn C, B, G, A from here."""
import numpy as np

import band
import engine as E
import players as P
from engine import BEAT, SR, Song
from players import beat, span

CELL = "C4:.5 D4:1.5 F4:.5 G4:1.5 | A4:.5 G4:.5 F4:.5 D4:2.5~ |"
RISE = "C4:.5 D4:1.5 F4:.5 A4:1.5 | C5:.5 B4:.5 G4:.5 A4:2.5~ |"
TUNE = CELL + RISE + "A4:.5 C5:1.5 A4:.5 D5:1.5 | C5:.5 A4:.5 G4:.5 F4:2.5~ | G4:.5 Bb4:1.5 A4:.5 G4:1.5 | F4:.5 E4:.5 C4:.5 D4:2.5~"
REST = " | ".join(["." + " ." * 15])


def lay(t, x, at, g=1.0):
    """`x` ends up with its loudest 50 ms at `g`."""
    p = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
    t.add((x / p * 0.1 * g).astype(np.float32), at)


def bars(*parts):
    return " | ".join(p.strip(" |") for p in parts)


def menu():
    """  1-8    the plant and the column; the tune far off   39-42  half time, the tune at half speed
         9-16   the riff, a layer at a time                  43-44  stop: the stomp
         17-24  the tune over muted guitars                  45-52  the tune, everything
         25-26  stop: boots, a scrape                        53-60  back down to the plant
         27-38  the tune in full, and a climb out of it"""
    s = Song(60, "Menu")
    m = "menu"
    # The riff leaves the snare alone and leans on its last two chords.
    A = "D = = . . d d . d d . F = . C = | D = = . . d d . d d . G = . F ="
    H = ("D = = . . d d . d d . F = . C = | D = = . . d d . d d . G = . F = | D = = . . d d . f f . F = . C = | G = = . . g g . a a . A = . C^ = |"
         "F = = . . f f . d d . D = . C = | F = = . . f f . bb bb . Bb = . C = | G = = . . g g . g g . F = . E = | C = = . . c c . d d . D = = = =")
    UP = ("Bb = = . . bb bb . bb bb . D^ = . C^ = | C = = . . c c . c c . E = . G = | F = = . . f f . f f . A = . G = | A = a a A = a a G = g g E/ = . .")
    WIDE = ("D/~& = = = = = = = = = = = = . d d | F~ = = = = = = = = = = = = . f f | G/~ = = = = = = = = = = = = . g g | A~ = = = = = = = = = = = = = = =")
    BACK = ("D = d d . d d d d d . F = d C = | D = d d . d d d d d . G = g F = | D = d d . d d d f f . F = f C = | G = g g . g g g a a . A = a C^ = |"
            "F = f f . f f f d d . D = d C = | F = f f . f f f bb bb . Bb = bb C = | G = g g . g g g g g . F = f E = | C = c c . c c c d d . D~ = = = =")
    STOP = bars(REST, REST)
    song = bars(*[REST] * 8, A, A, A, A, H, STOP, H, UP, WIDE, STOP, BACK, A, A, *[REST] * 4)
    riff = band.tab(song)
    low = band.tab(song, low="C1") + band.tab("D = = . . . . . . . . . . . . . | . . . . . . . . D = . F/ = E = . ", 24, "C1") + band.tab(
        "D = = . . . . . . . . F = . . . | D = = . . . . . . . . . . . . .", 42, "C1")
    low.sort(key=lambda h: h.at)
    half = "C4:1 D4:3~ | F4:1 A4:3~ | C5:1 B4:1 G4:2 | A4:4~"
    call = band.melody("r:.5 Bb4:.5 C5:.5 D5:2.5~ | r:.5 G4:.5 A4:.5 C5:2.5~ | r:.5 A4:.5 C5:.5 A4:2.5~ | C5:.5 B4:.5 G4:.5 A4:2.5~", 34)
    tune1, tune2, wide, tune3 = band.melody(TUNE, 16), band.melody(TUNE, 26), band.melody(half, 38), band.melody(TUNE, 44)
    n = s.n

    # ---- the plant: under everything, alone at both ends
    t = s.track(m, "plant", -31, width=1.3, hall=0.15, fx="hp:45 lp:5000:1")
    t.buf += E.bed(n, 90, 2600, 4, 4.5) * 0.6
    q = 2 * np.pi * np.round(E.hz(38) * n / SR) / n * np.arange(n)
    t.buf += ((np.sin(q) + 0.5 * np.sin(2 * q + 1) + 0.35 * np.sin(3 * q) + 0.2 * np.sin(5 * q + 2)) * (1 + 0.25 * np.sin(2 * np.pi * np.arange(n) / BEAT)) * 0.16)[:, None].astype(np.float32)
    t.ride = s.curve([(0, 3), (8, 1), (16, -1), (26, -4), (42, 2), (44, -4), (52, 0), (56, 3)])
    t = s.track(m, "column", -25, stage=0.25, hall=0.1, fx="hp:50")
    beat(t, "boots far", "x...x...x...x...", span(1, 60), 0.85)
    t.ride = s.curve([(0, -3), (3, 0), (8, 0), (16, -2), (24, 2), (26, 2), (26.1, -5), (38, -4), (42, 2), (44, 2), (44.1, -5), (52, -3), (56, 0)])
    t = s.track(m, "column beside", -24, stage=0.12, fx="hp:55 shelf:1800:3")
    beat(t, "boots left", "X.......X.......", span(25, 52), 0.95, -0.2)
    beat(t, "boots right", "....X.......X...", span(25, 52), 0.95, 0.2)
    beat(t, "clapping", "....x.......x...", span(43, 44), 0.8)
    t.ride = s.curve([(0, 0), (24, 2), (26, 2), (26.1, -3), (38, -3), (42, 1.5), (44, 2.5), (44.1, -3), (52, -3)])
    t = s.track(m, "steel and air", -27.5, hall=0.35, stage=0.25, width=1.2, fx="hp:120 lp:6500:1 peak:2200:-3:0.7")
    for b, k, p in ((0, "rail", 0), (2, "pipe", .5), (5, "rail", -.5), (7, "pipe", .3), (11, "rail", .5), (15, "pipe", -.5), (20, "rail", .4), (24, "rail", 0), (34, "pipe", .5),
                    (42, "rail", 0), (52, "rail", -.3), (54, "pipe", .5), (56, "rail", .4), (58, "pipe", -.4)):
        P.drum(k).play(t, b * 4 + (0 if b in (0, 24, 42) else 2.75), 0.7 if b in (0, 24, 42) else 0.55, p)
    for b, d, k in ((1, 1.2, 1), (4, 0.8, 2), (6, 1.0, 3), (13, 0.8, 4), (25, 1.0, 5), (43, 0.9, 6), (53, 0.8, 7), (57, 1.3, 8), (59, 0.9, 9)):
        lay(t, band.hydraulic(d, k, k % 2), b * 4 + 2, 0.6)
    t = s.track(m, "shop floor", -28.5, stage=0.15, rm=0.1, fx="hp:120 lp:7500:1 peak:2400:-3:0.7")
    beat(t, "hat machine", "o.-.o.-.o.-.o.--", span(5, 24) + span(53, 58), 0.7, 0.4)
    beat(t, "clank", "....o.......x...", span(9, 24) + span(53, 56), 0.7, -0.25, choke=0.3)
    beat(t, "forge", "....X.......X...", span(25, 26) + span(43, 44), 0.9, 0.2)

    # ---- the sequence: the riff's own rhythm, a filter that opens for minutes
    t = s.track(m, "sequence", -23, stage=0.05, rm=0.05, fx="hp:34 peak:250:-2")
    line = "d! . . d . d d . d d . f! . . c! . | d! . . d . d d . d d . g! . . f! ."
    skel = band.tab(bars(*[line] * 6, H.lower()), 4) + band.tab(bars(*[line] * 4), 52)
    skel = sorted({round(h.at * 4): h for h in skel}.values(), key=lambda h: h.at)
    for h in skel:
        h.mute, h.dur = True, 0.25
        h.marks = "!" if round(h.at * 4) % 16 in (0, 11, 14) else ""
    sweep = s.curve([(0, -10), (4, -9), (12, 1), (16, 3), (24, 5), (52, 2), (57, -5), (59.9, -10)])
    y = band.acid(n, skel, 1.2 * sweep, 2.6, 0.08, 1.8, 2.2, 0.45, 0.7)
    z = band.acid(n, skel, 0.7, 0.4, 0.09, 0.0, 1.0, 0.0, 0.85, up=-12)
    g = band.amp(y, "grind", 0.6, gated=False, noise=-90, dyn=0.3, cab=5)
    y = y + 0.45 * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y + 0.6 * z, y + 0.6 * z], 1)
    t.ride = s.curve([(0, -3), (4, -3), (9, 1), (16, -1), (24, -1), (52, -1), (56, 1), (59.9, -3)])
    t = s.track(m, "sixteenths", -27.5, stage=0.08, fx="hp:180 lp:4500:1")
    seq = band.tab(" | ".join(["d d^ d, d! d^ d, d d! d d^/ d, d d^ d! d, d^"] * 34), 26)
    move = lambda b0, b1, r: [band.Hit(h.at, h.dur, h.root + (P.midi(r + "2") - 38 + 5) % 12 - 5, h.mute, h.marks) for h in seq if b0 <= h.at / 4 < b1]
    hr = [("D", "D"), ("D", "D"), ("D", "F"), ("G", "A"), ("F", "D"), ("F", "Bb"), ("G", "G"), ("C", "D")]
    seq16 = [q for a in (26, 44) for i, (u, v) in enumerate(hr) for q in move(a + i, a + i + 0.5, u) + move(a + i + 0.5, a + i + 1, v)]
    seq16 += [q for i, r in enumerate(("Bb", "C", "F", "A")) for q in move(34 + i, 35 + i, r)]
    seq16.sort(key=lambda h: h.at)
    y = band.acid(n, seq16, s.curve([(26, -3), (34, 1), (38, 6), (44, 0), (52, 6)]), 3.2, 0.10, 2.4, 2.6, 0.0, 0.55, up=12)
    t.buf += np.stack([y, np.roll(y, 420) * 0.8], 1)

    # ---- the rhythm section
    hard = span(27, 38) + span(45, 52)
    t = s.track(m, "kick", -21.5, fx="hp:34 peak:3800:4:0.8", bus="drums")
    beat(t, "kick", "X...............|X.........x.....", span(5, 8), 0.8)
    beat(t, "kick", "X....xx....X..x.", span(9, 24) + span(53, 56), 0.95, gaps={23: 2})
    beat(t, "kick", "X.......X.......", span(25, 26) + span(43, 44), 0.9)
    beat(t, "kick", "X....xx.x..X..x.|X....xx.x..X..xx", span(27, 38), 0.95, gaps={37: 2})
    beat(t, "kick", "X.oxX.oxX.oxX.xx", span(45, 51), 0.95)
    beat(t, "kick", "X..x....X..X....", [51], 1.0)
    beat(t, "kick", "X.........x...x.", span(39, 42), 1.0)
    t = s.track(m, "big kick", -23.5, fx="hp:32 peak:3200:3:0.8", bus="drums")
    beat(t, "kick big", "X.......X.......", span(27, 38), 0.95)
    beat(t, "kick big", "X.........x.....", span(39, 42), 1.0)
    beat(t, "kick big", "X...x...X...x...", span(43, 44), 1.0)
    beat(t, "kick big", "X.......X.......", span(45, 51), 1.0)
    beat(t, "kick big", "X..x....X..X....", [51], 1.0)
    t = s.track(m, "snare", -19, rm=0.08, pan=-0.03, fx="hp:110 peak:2600:-1.5:0.8", bus="drums")
    beat(t, "dry snare", "........X.......", span(13, 24), 0.8)
    beat(t, "dry snare", ".......-.-.....-|.........-....--", span(17, 23) + span(27, 37), 0.55)
    beat(t, "rim snare", "....X.......X...", hard, 1.0, gaps={37: 1})
    beat(t, "rim snare", "........X.......", span(39, 42), 1.0)
    beat(t, "rim snare", "............xxXX", [25, 43], 0.95)
    beat(t, "rim snare", "....X...X...X.XX", [37], 0.95)
    t.ride = s.curve([(0, 0), (8, -5), (24, -5), (25, 0), (38, 0), (38.2, 2.5), (42, 2.5), (42.2, 0.7), (52, 0.7)])
    t = s.track(m, "toms", -23.5, rm=0.08, fx="hp:42", bus="drums")
    beat(t, "tom 22", "x.....x.........", span(9, 24), 0.6, 0.15)
    beat(t, "tom 22", "x.....x.x.....xx", [25, 43], 0.95, 0.2)
    beat(t, "tom 18", "........x.x.xx..", [23, 25, 43], 0.9, -0.3)
    beat(t, "tom 22", "x.....x.x...x.x.", span(39, 42), 0.8, 0.25)
    beat(t, "tom 18", "..x..xx...x..x..", span(35, 38) + span(45, 51), 0.5, -0.3)
    t = s.track(m, "hats", -29, pan=0.28, fx="hp:3000 shelf:9000:-2", rm=0.05)
    beat(t, "hat tight", "x.o.x.o.x.o.x.o.", span(13, 24) + span(53, 54), 0.75)
    beat(t, "hat loose", "x...x...x...x...", span(27, 34) + span(39, 42), 0.7, choke=0.25)
    beat(t, "trash", "x...x...x...x...", span(35, 38), 0.7, choke=0.3)
    beat(t, "trash", "x.x.x.x.x.x.x.x.", span(45, 52), 0.7, choke=0.2)
    t = s.track(m, "china", -27, stage=0.1, fx="hp:450 peak:2200:-4:0.6")
    beat(t, "china", "x...............", [26, 34, 38, 44], 0.95, 0.3)
    beat(t, "china", "x...............", [30, 36, 40, 48, 52], 0.75, -0.35)
    t = s.track(m, "bass guitar", -20.8, fx="hp:30:3", bus="low")
    band.bassist(t, low, 81, 0.72)
    t.ride = s.curve([(0, -2), (8, -2), (12, -1), (26, -1), (26.1, 0), (52, 0), (53, -2), (56, -5)])
    s.bus(m, "low", drive=0, press=0.2, duck=7.0)
    s.bus(m, "drums", drive=2.0, mix=0.45)

    # ---- guitars
    t = s.track(m, "through a wall", -24, stage=0.18, hall=0.14, pan=0.1, width=1.3, fx="hp:220 lp:1700:2 peak:700:3:0.8")

    def away(tk):
        band.sing(tk, band.melody(CELL, 2) + band.melody(RISE, 6), 0.6)
        band.sing(tk, band.melody(CELL, 54) + band.melody("C4:.5 D4:1.5 F4:.5 G4:1.5 | A4:.5 G4:.5 F4:.5 D4:2.5~", 58), 0.55)
        for h in band.only(riff, (9, 16)):
            if not h.mute:
                tk.string(h.root + 12, h.at, h.dur + 0.2, 0.6, 0.3, s=1)
    band.players_(t, away, [(0, 82, "clean", 5, 0.0)], drive=1.5, dyn=0.2, noise=-55)
    band.echo(t, 0.75, 0.42, 5, 1600)
    t = s.track(m, "chugs", -22.5, rm=0.05, fx="hp:95 peak:170:-2:1 peak:2200:-2:0.8")
    under = [band.Hit(h.at, min(h.dur, 0.5), h.root - (12 if h.root > 46 else 0), True, h.marks + ("" if h.mute else "!")) for h in riff if h.at < 152 or h.at >= 168]
    early = [h for h in under if h.at >= 48]
    for side, hits in ((-1, under), (1, early)):
        band.players_(t, lambda tk: tk.play(hits, 0.8, 2.3), [(side, 83 + side, "knife", 2 + side, side * 1.0)])
    t.ride = s.curve([(0, -3), (8, -3), (16, 0), (26, 0), (26.1, -3), (52, -3), (52.1, 0), (55, -4), (56, -8)])
    full = band.only(riff, (27, 42), (45, 52))
    more = s.curve([(0, 0), (26, 0), (38, 0), (38.2, -1), (42, -1), (44, 1), (52, 1)])
    t = s.track(m, "wall", -20.8, rm=0.03, fx="hp:85 peak:165:-2.5:1.1 peak:2100:-1.5:0.8")
    band.players_(t, lambda tk: tk.play(full, 0.92, 2.6), [(-1, 85, "wall", 3, 1.5), (1, 86, "wall", 4, -1.0)])
    t.ride = more
    t = s.track(m, "second pair", -23.5, rm=0.04, fx="hp:110 peak:2100:-1:0.8")

    def second(tk):
        tk.play(full, 0.85, 2.4)
        tk.scrape(101 if tk.push > 0 else 102, 2.5, 0.7, tk.push > 0)
        tk.scrape(174.5, 1.5, 0.8, False)
        for b in (24, 25, 42, 43):
            tk.dead(b * 4 + 1, 0.45)
            tk.dead(b * 4 + 3, 0.45)
    band.players_(t, second, [(-0.85, 87, "knife", 6, -2.0), (0.85, 88, "knife", 7, 2.0)], chord=(0, 7, 12, 19))
    t.ride = more
    t = s.track(m, "tune", -22, stage=0.16, rm=0.1, width=0.8, fx="hp:220 lp:2700:2 peak:1800:-3:0.8")
    tune = tune1 + tune2 + call + wide + tune3
    band.players_(t, lambda tk: band.sing(tk, tune, 0.85), [(-0.35, 89, "lead", 8, 0.0)], dyn=0.15)
    band.players_(t, lambda tk: band.sing(tk, tune[len(tune1):], 0.85), [(0.4, 90, "lead", 9, 3.0)], dyn=0.15)
    t.ride = s.curve([(0, -3), (16, -3), (24, -1.5), (26, 0), (44, 0), (45, 0.8), (52, 0.8)])
    t = s.track(m, "tune on a synth", -24.3, stage=0.14, fx="hp:110 lp:2200:2")
    t.buf += band.lead_synth(n, tune, 1000)
    t.ride = s.curve([(0, 0), (16, -1), (26, 0), (52, 0)])
    t = s.track(m, "stabs", -27, rm=0.05, fx="hp:180 lp:3500:1")
    for h in band.only(riff, (35, 38), (45, 52)):
        if not h.mute and h.dur < 0.7:
            t.add(band.stab(h.root + 12 if h.root < 46 else h.root, 0.3, (0, 7, 12), 1700, 3) * 0.5, h.at)
    for b in (26, 38, 44):
        t.add(band.stab(38, 0.7, (0, 12, 19, 24), 2000, 5) * 0.8, b * 4)
    t = s.track(m, "voices far behind", -31, vast=0.25, stage=0.2, fx="hp:200 lp:2400:2")
    for b, a in ((38, 50), (38, 57), (39, 53), (39, 57), (40, 55), (40, 59), (41, 57), (41, 52)):
        t.add(E.choir(a, 4, "oh", 0.3, 0.6) * 0.16, b * 4)
    t = s.track(m, "drops", -25, fx="hp:28 lp:120", bus="drums")
    for b in (0, 16, 24, 26, 34, 38, 42, 44):
        P.drum("sub").play(t, b * 4, 1.0)
    t = s.track(m, "air", -29, stage=0.1, hall=0.1, fx="hp:300 peak:2200:-3:0.7")
    for b, d in ((8, 4), (16, 3), (26, 3), (38, 3), (44, 2), (60, 4)):
        lay(t, band.backwards(P.drum("china").xs[5], d, 1.0), b * 4 - d, 1.0)
    for b, d in ((26, 4), (44, 3)):
        lay(t, E.riser(d, 300, 6000, b), b * 4 - d, 0.7)
    return s


def dying(s, layer, a, b):
    """Starts parts that ring out: at full level up to beat `a`, gone at beat
    `b`. Nothing may be left when the ring closes, or it would sound before
    the start."""
    t = np.arange(s.n) / BEAT
    end = (np.clip((b - t) / (b - a), 0, 1) ** 1.6).astype(np.float32)

    def part(name, level, **k):
        x = s.track(layer, name, level, **k)
        x.ride = end
        return x
    return part


def victory():
    """The tune's last climb, the whole band on it, three blows and home."""
    s = Song(5, "Victory")
    m = "stinger"
    s.bus(m, "low", drive=0, press=0.2, duck=6.0)
    s.bus(m, "drums", drive=2.2, mix=0.45)
    part = dying(s, m, 13.0, 18.3)
    riff = band.tab("D = d d . d d d f f . F = f C = | G = g g . g g g A = = = . . C . | D! = = = . . D! = . D! . C! = E! = = | D! = = = = = = = = = = = = = = = | = = = = = = = = . . . . . . . .")
    low = band.tab("D = d d . d d d f f . F = f C = | G = g g . g g g A = = = . . C . | D! = = = . . D! = . D! . C! = E! = = | D! = = = = = = = = = = = = = = = | = = = = . . . . . . . . . . . .", low="C1")
    tune = band.melody("C4:.5 D4:1.5 F4:.5 A4:1.5 | C5:.5 B4:.5 G4:.5 A4:1.5~ r:.5 C5:.5 | D5:1 r:.5 D5:.5 r:.25 D5:.25 r:.25 C5:.5 E5:.75 | D5:6~ r:2")
    t = part("kick", -20.5, fx="hp:34 peak:3800:4:0.8", bus="drums")
    beat(t, "kick", "X.xxX.xxX.xxX.xx", [0, 1], 0.95, gaps={1: 3})
    beat(t, "kick", "X.....X..X.X.X..|X...............", [2, 3], 1.0)
    beat(t, "kick big", "X.......X.......|X.......X.......|X.....X..X.X.X..|X...............", span(1, 4), 1.0)
    t = part("snare", -19, rm=0.08, fx="hp:110", bus="drums")
    beat(t, "rim snare", "....X.......X...|....X.......xxXX|......X..X.X.X..|X...............", span(1, 4), 1.0)
    t = part("toms", -22, rm=0.1, fx="hp:42", bus="drums")
    beat(t, "tom 22", "................|............x.xx|......X..X.X.X..|X...............", span(1, 4), 1.0, 0.2)
    beat(t, "tom 18", "................|...........xx.x.", span(1, 2), 0.9, -0.3)
    t = part("bass guitar", -19.5, fx="hp:30:3", bus="low")
    band.bassist(t, low, 91, 0.72)
    t = part("wall", -18.5, rm=0.04, stage=0.04, fx="hp:85 peak:165:-2.5:1.1 peak:2100:-1.5:0.8")
    band.players_(t, lambda tk: tk.play(riff, 0.95, 2.5), [(-1, 92, "wall", 3, 1.5), (1, 93, "wall", 4, -1.0)])
    t = part("second pair", -21.5, rm=0.05, stage=0.05, fx="hp:110 peak:2100:-1:0.8")
    band.players_(t, lambda tk: tk.play(riff, 0.9, 2.4), [(-0.85, 94, "knife", 6, -2.0), (0.85, 95, "knife", 7, 2.0)], chord=(0, 7, 12, 19))
    t = part("tune", -20.5, stage=0.2, rm=0.1, width=0.8, fx="hp:220 lp:3000:2 peak:1800:-2:0.8")
    band.players_(t, lambda tk: band.sing(tk, tune, 0.9), [(-0.35, 96, "lead", 8, 0.0), (0.35, 97, "lead", 9, 3.0)], dyn=0.15)
    # The only major third in it.
    t = part("third", -26, stage=0.2, pan=0.1, fx="hp:220 lp:2600:2 peak:1800:-3:0.8")
    band.players_(t, lambda tk: band.sing(tk, band.melody("F#4:6~ r:2", 3), 0.8), [(0, 98, "lead", 9, 4.0)], dyn=0.15)
    t = part("tune on a synth", -24, stage=0.14, fx="hp:110 lp:2400:2")
    t.buf += band.lead_synth(s.n, tune, 1200)
    t = part("iron", -23, stage=0.3, hall=0.12, fx="hp:90 peak:2400:-3:0.7")
    for b, k, v in ((0, "forge", 0.8), (4, "forge", 0.8), (8, "forge", 1.0), (9.5, "forge", 0.8), (10.25, "forge", 0.8), (12, "forge", 1.0), (12, "rail", 1.0), (16, "rail", 0.5)):
        P.drum(k).play(t, b, v)
    t = part("column", -23, stage=0.15, fx="hp:50 shelf:1800:3")
    beat(t, "boots left", "X.......X.......", span(1, 3), 1.0, -0.3)
    beat(t, "boots right", "....X.......X...", span(1, 3), 1.0, 0.3)
    P.drum("boots left").play(t, 12, 1.0)
    t = part("china", -24, stage=0.15, fx="hp:400 peak:2200:-4:0.6")
    for b, v in ((0, 0.8), (8, 1.0), (12, 1.0)):
        P.drum("china").play(t, b, v, 0.3 if b else -0.3)
    t = part("drops", -22, fx="hp:28 lp:120", bus="drums")
    P.drum("sub").play(t, 8, 0.9)
    P.drum("sub").play(t, 12, 1.0)
    return s


def rundown(x, a, b, power=1.25):
    """A machine losing power: `x` at its own speed up to beat `a`, then
    slower and slower and lower, until it stands at beat `b`."""
    n = len(x)
    t = np.arange(n) / BEAT
    v = 1 - np.clip((t - a) / (b - a), 0, 1) ** power
    p = np.cumsum(v) - v[0]
    k = np.arange(n)
    y = np.stack([np.interp(p, k, x[:, c]) for c in (0, 1)], 1).astype(np.float32)
    y = E._ladder(y, np.maximum(11000 * v ** 1.2, 60.0), 0.0, 1.0)
    return y * (np.minimum(v / 0.25, 1) ** 1.2)[:, None].astype(np.float32)


def defeat():
    """One bar of the riff, then the power goes: guitars, bass and drums run
    down together. What is left is the plant's air and the tune's fall."""
    s = Song(5, "Defeat")
    m = "stinger"
    s.bus(m, "low", drive=0, press=0.2, duck=0)
    s.bus(m, "drums", drive=1.6, mix=0.35)
    a, b = 3.0, 10.6
    part = dying(s, m, 14.0, 18.5)
    text = "D = = . . d d . d d . F = . C = | D = = . . d d . d d . G = . F = | D = = . . d d . d d . F = . C = | " + bars(REST, REST)
    riff, low = band.tab(text), band.tab(text, low="C1")
    t = part("kick", -20.5, fx="hp:28 peak:3800:4:0.8", bus="drums")
    beat(t, "kick big", "X....xx.x..X..x.", span(1, 3), 0.95)
    t.buf = rundown(t.buf, a, b)
    t = part("snare", -20.5, rm=0.12, stage=0.1, fx="hp:60", bus="drums")
    beat(t, "rim snare", "....X.......X...", span(1, 3), 0.95)
    t.buf = rundown(t.buf, a, b)
    t = part("bass guitar", -19.5, fx="hp:26:2", bus="low")
    band.bassist(t, low, 101, 0.72)
    t.buf = rundown(t.buf, a, b)
    t = part("guitars", -18.8, rm=0.05, stage=0.08, fx="hp:50 peak:2100:-1.5:0.8")
    band.players_(t, lambda tk: tk.play(riff, 0.92, 2.5), [(-1, 102, "wall", 3, 1.5), (1, 103, "wall", 4, -1.0)])
    t.buf = rundown(t.buf, a, b)
    t = part("machine", -22, stage=0.12, fx="hp:34 lp:5000:1")
    seq = band.tab(" | ".join(["d! d d^ d d d! d^ d d d d! d^ d d d! d^"] * 3))
    y = band.acid(s.n, seq, 420, 2.6, 0.09, 1.6, 2.2, 0.45, 0.7)
    t.buf += rundown(np.stack([y, y], 1), a, b + 0.4)
    t = part("rotor", -25, hall=0.2, stage=0.15, fx="hp:60 lp:2600:1")
    u = np.arange(s.n) / BEAT
    v = 1 - np.clip((u - a) / 9.0, 0, 1) ** 0.9
    ph = 2 * np.pi * np.cumsum(E.hz(62) * 2 ** (-3.2 * (1 - v))) / SR
    x = np.tanh(1.6 * np.sin(ph) + 0.7 * np.sin(2 * ph + 1) + 0.4 * np.sin(3.01 * ph)) * np.minimum(u / 1.5, 1) * v ** 0.7
    t.buf += np.stack([x, np.roll(x, 300)], 1).astype(np.float32) * 0.4
    t = part("last blows", -22.5, stage=0.3, hall=0.25, fx="hp:60 lp:5500:1")
    for q, k, w, st in ((0, "forge", 0.9, 1.0), (10.7, "forge", 0.9, 0.7), (11.6, "clank", 0.5, 0.8), (13.9, "rail", 0.45, 0.75)):
        P.drum(k).play(t, q, w, 0.0, st)
    lay(t, band.hydraulic(2.6, 5, True), 11.2, 0.35)
    t = part("column", -24.5, stage=0.25, fx="hp:50 lp:6000:1")
    for i, q in enumerate((0, 1, 2, 3, 4.05, 5.25, 6.6, 8.3, 10.5)):
        P.drum("boots left" if i % 2 == 0 else "boots right").play(t, q, 0.95 - 0.05 * i, 0.2 * (-1) ** i)
    t = part("tune", -26, hall=0.3, stage=0.2, pan=0.08, fx="hp:180 lp:1900:2 peak:700:2:0.8")
    band.players_(t, lambda tk: band.sing(tk, band.melody("A3:1 G3:1 F3:1 D3:4~", 3), 0.6), [(0, 104, "clean", 5, 0.0)], drive=1.6, dyn=0.2, noise=-60)
    band.echo(t, 0.75, 0.35, 3, 1500)
    t = part("floor", -33, fx="hp:28 lp:400")
    t.add(E.sub(38, 5, at=11, a=0.5, r=1.2, dip=0), 11)
    return s
