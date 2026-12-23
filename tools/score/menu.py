"""The menu theme, sixty bars round, and the two stingers for the end of a
match. All three share one tune: a climb from D through F to A."""
import engine as E
from engine import Song
from players import bassline, beat, chords, figure, hold, line, pads, rise, span

HALF1 = "D4:1.5 E4:.5 F4:1 A4:1 | Bb4:3 A4:1 | C5:2 A4:1 F4:1 | G4:3 E4:1"
HALF2 = "D4:1.5 E4:.5 F4:1 A4:1 | D5:3 C5:1 | Bb4:2 G4:2 | A4:3 C#5:1"
CREST = ("D4:1.5 E4:.5 F4:1 A4:1 | Bb4:3 A4:1 | C5:1.5 D5:.5 C5:1 A4:1 | G4:3 E4:1 | D4:1.5 E4:.5 F4:1 A4:1 | D5:3 F5:1 |"
         "D5:2 Bb4:1 A4:1 | C5:3 G4:1 | A4:1.5 Bb4:.5 C5:2 | G4:2 C5:2 | D5:4 | r:4")


def menu():
    s = Song(60, "Menu")
    p = chords("Dm*2 Dm/C*2 Bb*2 F/A Gm  Dm Bb F C Dm Bb Gm A  Dm Bb F C Dm Bb Gm A  Gm Bb F C Gm Bb Asus A "
               "Dm Bb F C Dm Bb Gm C F C/E Dm Bb  Gm*2 Dm/F*2 Bb*2 C*2  Dsus*2 D*2 Dm*4")
    full, mid, late = span(33, 44), span(25, 44), span(17, 46)
    m = "menu"
    t = s.track(m, "drone", -25, hall=0.3, vast=0.2, fx="hp:38 lp:2400")
    for b in range(0, 60, 4):
        for n, g in ((38, 0.9), (45, 0.45), (50, 0.4)):
            t.add(E.pad(n, 16, cut=480, voices=5, spread=9, a=2.5, r=3, res=0.6, move=0.5, seed=b) * g, b * 4)
    t.ride = s.curve([(0, 0), (8, -3), (30, -6), (44, -5), (50, 0)])
    t = s.track(m, "warm pad", -26, hall=0.35, fx="hp:110")
    pads(t, p, 50, 69, 3, cut=800, spread=10, a=1.2, oct_=0.2)
    t = s.track(m, "glass", -31, vast=0.6, pan=0.3, fx="hp:500")
    figure(t, lambda n, d: E.glass(n, 5, 3.5, 1.0, 1.9), p, ". . . . 3 . . .|. . 5 . . . . .|. . . . . . 4 .", 69, v=0.6)
    t = s.track(m, "piano", -21.5, hall=0.4, vast=0.12, pan=0.05, fx="hp:60 lp:9000")
    line(t, "piano", "D4:1.5 E4:.5 F4:1 A4:5 r:8 D4:1.5 E4:.5 F4:1 D5:5 r:4 A4:4", 0, 0.4, rel=1.5)
    figure(t, "piano", p, "0 . 2 . 3 . 4 .|0 . 2 . 4 . 3 .", 50, span(9, 32), 0.36, 2.2)
    bassline(t, "piano", p, "x=======o=======", 33, span(9, 48), 0.42)
    line(t, "piano", HALF1 + "|" + HALF2, 8, 0.45, rel=0.8)
    line(t, "piano", "D4:1.5 E4:.5 F4:1 A4:5 | F4:4 | E4:4 | D4:1.5 E4:.5 F4:1 A4:5 | D5:4 | E5:4", 44, 0.42, rel=1.5)
    line(t, "piano", "A4:8 F#4:8 | D4:1.5 E4:.5 F4:1 A4:5 | r:8", 52, 0.36, rel=1.5)
    t = s.track(m, "strings bed", -23.5, hall=0.4, width=1.2, fx="hp:90 shelf:4500:-1")
    hold(t, "violas", p, 52, 69, 2, 0.4, bars=span(9, 56))
    hold(t, "cellos", p, 43, 57, 2, 0.42, bars=span(9, 56))
    t.ride = s.curve([(0, -4), (8, -3), (20, 0), (34, 2), (44, 0), (56, -4)])
    t = s.track(m, "bass", -25, stage=0.2, fx="hp:32 lp:900")
    bassline(t, "bass", p, "x===============", 28, span(5, 56), 0.6)
    t = s.track(m, "cello tune", -21.5, hall=0.35, stage=0.2, pan=-0.1, fx="hp:70")
    line(t, "cellos", HALF1 + "|" + HALF2, 16, 0.52)
    line(t, "cellos", "Bb3:4 | D4:4 | A3:4 | G3:4 | r:16", 24, 0.5)
    line(t, "cellos", "D4:3 Bb3:1 | A3:4 | A3:3 F3:1 | D3:4 | F3:2 Bb3:2 | D4:4 | E4:4 | G4:4", 44, 0.48)
    t = s.track(m, "horns", -21, hall=0.3, stage=0.3, pan=0.12, fx="hp:90")
    line(t, "horns", "D4:2 G4:2 | F4:3 D4:1 | C4:2 F4:2 | E4:4 | D4:2 G4:2 | Bb4:3 F4:1 | D4:4 | C#4:4", 24, 0.5)
    line(t, "horns", CREST, 32, 0.72)
    line(t, "trombones", CREST, 32, 0.62, up=-12)
    t = s.track(m, "violins", -21.5, hall=0.35, stage=0.25, pan=-0.25, fx="hp:220 shelf:5000:-1")
    line(t, "violins", "D5:8 | C5:8 | D5:8 | D5:4 C#5:4", 24, 0.45)
    line(t, "violins", CREST, 32, 0.75, up=12)
    line(t, "violas", CREST, 32, 0.65)
    t = s.track(m, "low brass", -25, stage=0.35, fx="hp:50")
    hold(t, "trombones", p, 43, 58, 2, 0.5, bars=full, most=1)
    bassline(t, "tuba", p, "X=======x=======", 33, full, 0.6)
    t = s.track(m, "ostinato", -24.5, stage=0.3, pan=0.2, fx="hp:120")
    figure(t, "violas spic", p, "0! 2 1 2 0 2 1 2 0! 2 1 2 0 2 3 2", 57, mid, 0.55, 0.8)
    figure(t, "cellos spic", p, "0! . 0 . 1 . 0 .", 43, mid, 0.6, 0.8)
    t.ride = s.curve([(0, 0), (24, -7), (30, -1), (34, 0), (43, -3), (46, -9)])
    t = s.track(m, "pulse", -25, stage=0.1, fx="hp:36 lp:1700")
    bassline(t, lambda n, d: E.seq(n, d, cut=250, amt=2, dec=0.1, res=0.7, sub=0.6), p, "XxxxXxxx", 38, late, 0.7, 0.6)
    t.ride = s.curve([(0, -9), (16, -8), (26, 0), (42, 0), (46, -12)])
    t = s.track(m, "heartbeat", -24, stage=0.35, fx="hp:35", sat=3)
    beat(t, "concert bass", "x..o............", span(17, 32), 0.6)
    beat(t, "low tom", "..........o...o.", span(25, 32), 0.5)
    beat(t, "ensemble", "X..x..x...X..x..|X..x..x...X.x.xx", full, 0.72, spread=0.15)
    beat(t, "bass drum", "X...............", [32, 36, 40, 43], 0.85)
    t = s.track(m, "field drum", -28, stage=0.45, fx="hp:120")
    beat(t, "snare", "....o..-....o.-o", mid, 0.5)
    t = s.track(m, "cymbals", -28, hall=0.3, fx="hp:300")
    rise(t, 24, "4s", 0.4)
    rise(t, 32, "7s", 0.9)
    rise(t, 40, "2s", 0.5)
    beat(t, "crash", "x...............", [32, 40], 0.55)
    return s


def victory():
    s = Song(5, "Victory")
    m = "stinger"
    # A pickup beat, then flat six, flat seven, home.
    t = s.track(m, "brass", -18, stage=0.35, hall=0.3, fx="hp:70 peak:2500:1.5")
    for inst, up, v in (("trumpets", 0, 0.75), ("horns", -12, 0.85), ("trombones", -12, 0.8)):
        line(t, inst, "A4:.5 A4:.5 | Bb4:1.5 D5:.5 | C5:1 E5:1 | F#5:1.5 E5:.5 F#5:1 A5:4".replace("A5:4", "D5:4" if up == 0 else "A4:4"), 0, v, up=up, loose=0.003)
    for c, at, d in (((46, 53, 58, 62), 1, 2), ((48, 55, 60, 64), 3, 2), ((50, 57, 62, 66), 5, 7)):
        for i, n in enumerate(c):
            from players import INST
            t.note(INST["trombones" if n < 60 else "horns"](), n, at, d, 0.7)
    t = s.track(m, "low", -21, stage=0.3, hall=0.15, fx="hp:34")
    from players import INST
    for n, at, d in ((34, 1, 2), (36, 3, 2), (38, 5, 7)):
        t.note(INST["tuba"](), n, at, d, 0.85)
        t.note(INST["bass"](), n, at, d, 0.85)
    t = s.track(m, "strings", -20, stage=0.25, hall=0.35, fx="hp:120")
    for c, at, d in (((58, 65, 74), 1, 2), ((60, 67, 76), 3, 2), ((62, 69, 74, 78, 81), 5, 7.5)):
        for n in c:
            t.note(INST["violins trem" if n > 70 else "violas"](), n, at, d, 0.75)
    line(t, "violins spic", "r:4 r:1 D5:.25 E5:.25 F#5:.25 A5:.25 D6:.5 A5:.25 F#5:.25 A5:.5 F#5:.5 D5:1 r:3", 0, 0.8)
    t = s.track(m, "drums", -19, stage=0.35, rm=0.1, fx="hp:34", sat=4)
    from players import drum
    for b, v in ((0, 0.5), (0.5, 0.6), (1, 0.9), (2.5, 0.6), (3, 0.9), (4, 0.6), (4.5, 0.7), (4.75, 0.7), (5, 1.0), (6.5, 0.6), (7, 0.8), (8, 1.0)):
        drum("ensemble").play(t, b, v)
    for b, v in ((1, 0.8), (3, 0.8), (5, 1.0), (8, 0.8)):
        drum("bass drum").play(t, b, v)
    for b in (4, 4.25, 4.5, 4.75, 5, 7, 8):
        drum("snare").play(t, b, 0.75)
    t = s.track(m, "cymbals", -26, hall=0.3, fx="hp:300")
    rise(t, 1.25, "2s", 0.8)
    drum("crash").play(t, 5, 0.9)
    drum("crash").play(t, 8, 0.7)
    return s


def defeat():
    s = Song(5, "Defeat")
    m = "stinger"
    from players import INST, drum
    t = s.track(m, "low strings", -19, hall=0.4, stage=0.2, fx="hp:38")
    line(t, "cellos", "A3:2 G3:1 F3:1 | E3:2 Eb3:2 | D3:7", 0, 0.65)
    line(t, "violas", "D4:2 D4:1 D4:1 | Bb3:2 A3:2 | A3:7", 0, 0.55)
    line(t, "bass", "D2:4 | G1:2 A1:2 | D2:7", 0, 0.7)
    t = s.track(m, "voices", -25, vast=0.35, fx="hp:120 lp:6000")
    for n, at, d in ((62, 0, 4), (58, 4, 2), (57, 6, 2), (57, 8, 5), (62, 8, 5)):
        t.add(E.choir(n, d, "oo", 0.6, 1.5), at)
    t = s.track(m, "horn", -23, hall=0.4, stage=0.25, pan=0.15, fx="hp:90")
    line(t, "horns", "r:8 D4:1.5 E4:.5 F4:1 A3:4", 0, 0.42)
    t = s.track(m, "piano", -23, hall=0.4, fx="hp:28 lp:4500")
    for n, at in ((26, 0), (38, 0), (31, 4), (33, 6), (26, 8), (38, 8), (45, 8)):
        t.note(INST["piano"](), n, at, 6, 0.6, rel=2)
    t = s.track(m, "drums", -22, stage=0.4, hall=0.2, fx="hp:30")
    for b, v in ((0, 0.8), (4, 0.6), (6, 0.5), (8, 0.85)):
        drum("bass drum").play(t, b, v)
    t = s.track(m, "cymbal", -32, hall=0.4, fx="hp:300")
    rise(t, 2, "4s", 0.5)
    return s
