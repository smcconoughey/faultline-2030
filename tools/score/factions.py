"""Six battle scores. All sit on the game's grid (108 bpm, forty bars,
centred on D like the endgame themes), each in three layers that play
together: calm, tension over it, battle over both. What tells the factions
apart is mode, pulse and colour, never a quoted anthem or folk tune.

  us       D major with a flat seventh; horns in open fifths, straight eighths
  china    D and B pentatonic in stacked fourths; interlocking mallets and glass
  ashfall  D minor in twelve-eight; frame drum, cajon, struck scrap, solo cello
  uk       D dorian, 3+3+2; piano, organ, low brass chorale, rope drum
  russia   D minor at half time; low strings, wordless voices, deep brass, and
           the heaviest floor of all: sub, growling bass, great drums, steel
  nkorea   D with lowered second and raised fourth; one strict machine pulse
"""
import numpy as np

import engine as E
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
    s = Song(40, "United States")
    A = "D*2 Bm7*2 G*2 Asus A D D/F# G*2 Bm A G*2"
    B = "Em7*2 G*2 D/F#*2 Asus A Bm*2 G D/F# Em7 G Asus A"
    C = "G*2 Bm7*2 Cadd9*2 Asus A"
    p = chords(A + " " + B + " " + C)

    # calm
    t = s.track("calm", "strings bed", -24, hall=0.35, width=1.2, fx="hp:110 shelf:4500:-2")
    hold(t, "violas", p, 50, 69, 3, 0.4)
    hold(t, "cellos", p, 43, 57, 2, 0.4)
    t.ride = s.curve([(0, -2), (8, 0), (16, 0), (28, 2), (32, -1), (38, 0)])
    t = s.track("calm", "warm pad", -25, hall=0.3, fx="hp:90")
    pads(t, p, 50, 66, 3, cut=750, spread=9, oct_=0.3)
    t = s.track("calm", "piano", -25.5, hall=0.4, fx="hp:80 lp:7000")
    figure(t, "piano", p, "0 . 2 . 3 . 4 . | . . 3 . 5 . 4 .", 50, v=0.34, length=1.8)
    t = s.track("calm", "muted pulse", -29, stage=0.3, pan=-0.1)
    figure(t, seq_(cut=380, amt=1.6, dec=0.09, res=0.7, sub=0.2), p, "0 1 2 1 0 1 2 1 0 1 2 1 0 1 2 1", 50, v=0.5, length=0.5)
    t = s.track("calm", "bass", -26, stage=0.15, fx="hp:32 lp:900")
    bassline(t, "bass", p, "x===============", 28, v=0.6)
    t = s.track("calm", "horn", -22.5, pan=0.15, hall=0.45, stage=0.2)
    tuneA = ("D4:1.5 A3:.5 D4:1 E4:1 | F#4:3 E4:1 | D4:2 B3:1 D4:1 | A4:4 | B4:1.5 A4:.5 G4:1 F#4:1 | G4:2 D4:2 | E4:3 F#4:1 | E4:4")
    tuneA2 = ("D4:1.5 A3:.5 D4:1 E4:1 | F#4:2 A4:2 | B4:3 A4:1 | G4:2 D4:2 | F#4:2 D4:1 F#4:1 | E4:2 C#4:1 E4:1 | D4:4 | r:4")
    tuneB = ("G4:3 F#4:.5 E4:.5 | B4:4 | A4:1.5 G4:.5 F#4:1 G4:1 | D4:4 | F#4:1.5 E4:.5 D4:1 F#4:1 | A4:4 | E4:1 F#4:1 G4:1 F#4:1 | E4:4 |"
             "F#4:2 B4:2 | D5:3 C#5:1 | B4:2 G4:2 | A4:2 F#4:2 | G4:2 F#4:1 E4:1 | B4:2 A4:1 G4:1 | A4:2 D5:2 | C#5:4")
    line(t, "horns", tuneA, 0, 0.36)
    line(t, "horns", tuneA2, 8, 0.42)
    line(t, "horns", "r:32 F#4:2 B4:2 | D5:3 C#5:1 | B4:2 G4:2 | A4:2 F#4:2 | G4:4 | B4:4 | A4:4 | r:4", 16, 0.45)
    t = s.track("calm", "high strings", -29, hall=0.6, fx="hp:300 shelf:5000:-3")
    line(t, "violins", "D6:8 | B5:8 | A5:8 | E5:8 | F#5:8 | G5:4 F#5:4 | E5:4 D5:4 | E5:4 C#5:4", 16, 0.35)
    line(t, "violins", "B5:8 A5:8 G5:8 A5:4 C#6:4", 32, 0.38)

    # tension
    t = s.track("tension", "low spiccato", -22, stage=0.28, pan=0.15, fx="hp:60 peak:250:-2")
    bassline(t, "cellos spic", p, "Xoxoxoxo|Xoxoxox^", 38, v=0.75, length=0.8)
    bassline(t, "bass spic", p, "X...x...", 28, v=0.8)
    t = s.track("tension", "violas ostinato", -22.5, stage=0.3, pan=-0.05, fx="hp:140")
    figure(t, "violas spic", p, "0! 2 1 2 0 2 1 2 0! 2 1 2 0 2 3 2", 57, v=0.6, length=0.8)
    t = s.track("tension", "violins ostinato", -24.5, stage=0.35, pan=-0.35, fx="hp:220 shelf:5000:-1")
    figure(t, "violins spic", p, "2! . . 3 . . 2 . . 3 . . 4 . 3 .", 62, v=0.6, length=0.8, bars=[b for b in ALL if b >= 8])
    t = s.track("tension", "pulse bass", -21.5, stage=0.08, fx="hp:34 lp:2600")
    bassline(t, seq_(cut=260, amt=2.4, dec=0.12, res=0.8, sub=0.6), p, "Xxxxxxxx", 38, v=0.8, length=0.7)
    t = s.track("tension", "hat and shaker", -30, stage=0.12, pan=0.3, fx="hp:3500")
    beat(t, "shaker down", "x.-.x.-.x.-.x.-.", ALL, 0.8)
    beat(t, "shaker up", ".-.o.-.o.-.o.-.o", ALL, 0.7)
    beat(t, "hat", "....x.......x...", span(9, 40), 0.5, choke=0.12)
    t = s.track("tension", "low toms", -23.5, stage=0.3, rm=0.1, fx="hp:50", sat=4)
    beat(t, "low tom", "x.........x.....|x.....o...x.....", ALL, 0.65)
    beat(t, "concert bass", "x...............", span(1, 40, 2), 0.6)
    t = s.track("tension", "snare ghosts", -30, stage=0.35, pan=-0.1, fx="hp:180")
    beat(t, "snare", "....o..-....o.--|....o..-..-.oo-o", span(17, 40), 0.55)

    # battle
    sub, ens = kit(s)
    body = span(1, 32) + span(35, 40)
    beat(sub, "sub", "X.........x.....|X.....x...x.....", body, 0.9)
    beat(ens, "ensemble", "X..x..x...X..x..|X..x..x...X.x.xx", body, 0.85, spread=0.15)
    beat(ens, "ensemble sticks", "..o...o.o...o.o.|..o...o.o.o.xoxo", body, 0.6, spread=0.3)
    beat(ens, "bass drum", "X...............", span(33, 40, 2), 0.8)
    t = s.track("battle", "backbeat", -21, stage=0.3, rm=0.25, fx="hp:120 peak:2200:2", sat=8)
    beat(t, "snare", "........X.......|........X.....o.", body, 0.95)
    beat(t, "claps", "........x.......", body, 0.7)
    beat(t, "snare", "o.o.o.o.x.x.xxxx", [15, 31, 39], 0.8)
    t = s.track("battle", "sixteenths", -28, stage=0.15, pan=-0.25, fx="hp:5000")
    beat(t, "hat", "xoxoxoxoxoxoxoxo", body, 0.6, choke=0.09)
    t = s.track("battle", "crashes", -28, stage=0.3, fx="hp:350")
    beat(t, "crash", "x...............", [0, 8, 16, 24, 34], 0.8)
    for b in (8, 16, 24, 34, 40):
        rise(t, b, "2s", 0.6)
    t = s.track("battle", "synth bass", -21, stage=0.05, fx="hp:36 lp:3500")
    bassline(t, seq_(cut=420, amt=3.2, dec=0.1, res=1.1, sub=0.7, drive=2.2), p, "X.xxx.xxX.xxx.x^", 38, body, 0.85, 0.75)
    t = s.track("battle", "brass tune", -18.5, pan=0.05, stage=0.35, hall=0.15, fx="hp:90 peak:3000:1.5")
    line(t, "horns", tuneA, 0, 0.8)
    line(t, "trombones", tuneA, 0, 0.7, up=-12)
    line(t, "horns", tuneA2, 8, 0.85)
    line(t, "trombones", tuneA2, 8, 0.75, up=-12)
    line(t, "horns", tuneB, 16, 0.9)
    line(t, "trombones", tuneB, 16, 0.8, up=-12)
    t = s.track("battle", "trumpets", -23, pan=0.3, stage=0.35, hall=0.15)
    line(t, "trumpets", tuneB, 16, 0.7)
    t = s.track("battle", "brass chords", -22.5, pan=-0.1, stage=0.35, fx="hp:70")
    figure(t, "trombones stac", p, "0! . . 0 . . 0 . . . 0! . . . . .", 45, body, 0.8)
    figure(t, "horns stac", p, "1! . . 1 . . 1 . . . 1! . . . . .", 50, body, 0.8)
    bassline(t, "tuba", p, "X=======x=======", 33, None, 0.6)
    t = s.track("battle", "high strings", -23.5, pan=-0.25, stage=0.3, hall=0.15, fx="hp:260")
    figure(t, "violins spic", p, "3! 2 3 4 3 2 3 4 3! 2 3 4 5 4 3 2", 62, span(1, 16), 0.75, 0.8)
    line(t, "violins", tuneB, 16, 0.75, up=12)
    line(t, "violins trem", "B4:8 F#5:8 G5:8 A5:4 C#6:4", 32, 0.7)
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
    s = Song(40, "Ashfall Front")
    A = "Dm*4 Bb*2 Gm*2 Dm*2 F*2 C*2 Dm*2"
    B = "Bb*2 C*2 Gm*2 Dm*2 Bb C Dm F Gm*2 A5*2"
    C = "Dm*4 Bb*2 C*2"
    p = chords(" ".join((A, B, C)))

    t = s.track("calm", "burnt drone", -24, hall=0.3, vast=0.15, fx="hp:40 lp:2200")
    for b in range(0, 40, 4):
        for m, g in ((38, 1.0), (45, 0.6), (50, 0.4)):
            t.add(E.pad(m, 16, cut=420, voices=5, spread=14, a=2.5, r=3, res=0.9, move=0.6, seed=b) * g, b * 4)
    t = s.track("calm", "metal air", -30, vast=0.6, pan=0.25, fx="hp:300 lp:6000")
    from players import samples, I
    bow = [np.load(samples.CACHE + "/" + q["file"]) for q in samples.index(I + "Brake Drum") if "Bowed" in q["name"]]
    for i, b in enumerate((1, 9, 14, 22, 27, 34)):
        t.hit(bow[i % 2], b * 4 + 1.0, 1.0 / np.abs(bow[i % 2]).max(), 0.5 if i % 3 else 0.75, pan=0.5 * (-1) ** i)
    t = s.track("calm", "strings bed", -26.5, hall=0.4, fx="hp:100 shelf:4000:-3")
    hold(t, "cellos", p, 43, 57, 2, 0.35)
    hold(t, "violas", p, 53, 67, 2, 0.3, bars=[b for b in ALL if b >= 8])
    tuneA = ("r:4 | A3:2.67 G3:1.33 | F3:2 E3:1 D3:1 | D3:4 | D4:2.67 C4:.67 Bb3:.66 | F3:4 | G3:1.33 A3:1.33 Bb3:1.34 | Bb3:2 G3:2 |"
             "F3:2.67 G3:1.33 | A3:4 | C4:2.67 A3:1.33 | F3:4 | E3:1.33 F3:1.33 G3:1.34 | C4:2.67 Bb3:1.33 | A3:2 F3:1 E3:1 | D3:4")
    tuneB = ("D4:2.67 Eb4:1.33 | D4:2 Bb3:2 | C4:1.33 D4:1.33 E4:1.34 | G4:4 | F4:2.67 D4:1.33 | Bb3:2 D4:2 | A3:2.67 G3:.67 F3:.66 | A3:4 |"
             "D4:1.33 F4:1.33 Bb4:1.34 | G4:2.67 E4:1.33 | F4:2.67 E4:.67 D4:.66 | C4:4 | Bb3:1.33 D4:1.33 G4:1.34 | F4:2 D4:2 | E4:4 | A3:4")
    t = s.track("calm", "cello alone", -22, pan=-0.08, hall=0.35, stage=0.25, fx="hp:70 shelf:5000:-1")
    line(t, "cellos", tuneA, 0, 0.5, loose=0.012)
    line(t, "cellos", tuneB, 16, 0.55, loose=0.012)
    t = s.track("calm", "plucks", -26, pan=0.3, stage=0.3, hall=0.2, fx="hp:120 lp:6500")
    figure(t, "strumstick", p, "0 . . 2 . 1 . . 3 . . .|. . 2 . . . 1 . . . 0 .", 50, v=0.45, length=3)
    t = s.track("calm", "frame drum", -28, stage=0.4, fx="hp:45")
    beat(t, "frame drum", "x.........o.", ALL, 0.5)

    t = s.track("tension", "frame drums", -20.5, stage=0.25, rm=0.15, fx="hp:50 peak:300:-2", sat=4)
    beat(t, "frame drum", "X..o.oX..x.o|X..o.oX.xx.x", ALL, 0.8, -0.1)
    beat(t, "frame muted", "..o..x..o.xo|.oo..x.oo.xx", ALL, 0.55, 0.2)
    t = s.track("tension", "cajon", -23, stage=0.12, rm=0.25, pan=0.25, fx="hp:60", sat=4)
    beat(t, "cajon low", "x.....o..o..", ALL, 0.7)
    beat(t, "cajon slap", "...x..-..x.-|...x.--..x-o", ALL, 0.6)
    t = s.track("tension", "shaker", -30, stage=0.15, pan=-0.35, fx="hp:3000")
    beat(t, "shaker down", "x.-x.-x.-x.-", ALL, 0.7)
    beat(t, "shaker up", ".o..o..o..o.", ALL, 0.6)
    t = s.track("tension", "scrap", -29, stage=0.4, pan=0.4, fx="hp:500 lp:7000")
    beat(t, "brake drum", "..........o.|....o.....o-", ALL, 0.5, 0, 0.75)
    t = s.track("tension", "low riff", -21, stage=0.1, fx="hp:36 lp:2400")
    bassline(t, seq_(cut=300, amt=2.6, dec=0.16, res=1.2, sub=0.6, drive=2.6), p, "X=.x.xX=.x.^|X=.x.xX=xx.x", 38, v=0.85, length=0.9)
    t = s.track("tension", "strum", -23.5, pan=-0.3, stage=0.25, fx="hp:130")
    figure(t, "strumstick", p, "0! . 2 1 . 2 0! . 2 3 . 2", 50, v=0.6, length=1.2)
    t = s.track("tension", "cello riff", -23, stage=0.25, pan=0.1, fx="hp:60")
    figure(t, "cellos spic", p, "0! . 0 1 . 0 2! . 1 0 . 1", 43, [b for b in ALL if b >= 8], 0.7, 0.8)
    t = s.track("tension", "trembling", -27, hall=0.35, pan=-0.2, fx="hp:200")
    hold(t, "violins trem", p, 62, 77, 2, 0.4, bars=span(17, 32), most=2)

    sub, ens = kit(s)
    body = span(1, 16) + span(19, 40)
    beat(sub, "sub", "X.....X.....|X.....X..x..", body, 0.9)
    beat(ens, "ensemble", "X..x.xX..x.x|X..x.xX.xx.x", body, 0.85, spread=0.2)
    beat(ens, "ensemble sticks", "..o..xo.o.xo|.oo.oxo.ooxx", body, 0.65, spread=0.4)
    t = s.track("battle", "clap and slap", -21.5, stage=0.2, rm=0.3, fx="hp:180", sat=6)
    beat(t, "claps", "...X.....X..|...X.....X.x", body, 0.8)
    beat(t, "cajon slap", "...X.....X..", body, 0.9)
    t = s.track("battle", "scrap yard", -24, stage=0.35, rm=0.15, fx="hp:350 lp:8000 peak:1050:-3:2", sat=6)
    beat(t, "brake drum", "x....x..x...|x..x....x.x.", body, 0.75, 0.4, 0.7)
    beat(t, "anvil", "......x.....", span(2, 40, 2), 0.6, -0.4, 0.6)
    beat(t, "brake ring", "X...........", span(1, 40, 8), 0.8, 0, 0.55)
    t = s.track("battle", "frame drums hard", -21.5, stage=0.25, rm=0.2, fx="hp:60 shelf:2500:4", sat=7)
    beat(t, "frame drum", "X.xx.xX.xx.x|X.xx.xXxxxxx", body, 0.95, 0.15)
    t = s.track("battle", "dirt bass", -19.5, stage=0.08, fx="hp:38 lp:3800")
    bassline(t, seq_(cut=700, amt=2.4, dec=0.2, res=1.5, sub=0.8, drive=4.5), p, "X=.x.xX=.x.^|X=.xx.X=xx.x", 38, v=0.9, length=0.95)
    t.buf = E.dirt(t.buf, 3.0, 3200)
    t = s.track("battle", "low strings riff", -20.5, stage=0.25, pan=0.1, fx="hp:60 peak:2000:2")
    figure(t, "cellos spic", p, "0! 0 1 0! 0 2 1! 0 1 2! 1 0", 43, v=0.85, length=0.85)
    figure(t, "violas spic", p, "0! 0 1 0! 0 2 1! 0 1 2! 1 0", 55, v=0.85, length=0.85)
    bassline(t, "bass spic", p, "X..x..X..x..", 28, v=0.9)
    t = s.track("battle", "tune", -19.5, stage=0.3, hall=0.15, pan=-0.1, fx="hp:160 peak:2600:2")
    line(t, "violas", tuneA, 0, 0.85, up=12)
    line(t, "violins", tuneB, 16, 0.85, up=12)
    line(t, "violas", tuneB, 16, 0.85)
    line(t, "violins", "A4:2.67 G4:1.33 | F4:2 E4:1 D4:1 | A4:4 | D5:4 | D5:2.67 C5:.67 Bb4:.66 | F5:4 | E5:2.67 D5:1.33 | C5:4", 32, 0.85)
    line(t, "violas", "A3:2.67 G3:1.33 | F3:2 E3:1 D3:1 | A3:4 | D4:4 | D4:2.67 C4:.67 Bb3:.66 | F4:4 | E4:2.67 D4:1.33 | C4:4", 32, 0.85)
    t = s.track("battle", "horns and trombones", -22, stage=0.35, pan=0.15, fx="hp:70 peak:1800:2")
    figure(t, "horns", p, "1! . . . . . 2! . . . . .|1! . . . . . 0! . . 1 . .", 50, v=0.8, length=2.8)
    figure(t, "trombones stac", p, "0! . . 0 . 0 0! . . 0 . .", 45, v=0.85)
    t = s.track("battle", "crashes", -29, stage=0.3, fx="hp:350")
    beat(t, "crash", "x...........", [0, 8, 16, 24, 32], 0.7)
    for b in (16, 32, 40):
        rise(t, b, "2s", 0.6)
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
