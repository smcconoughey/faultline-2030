#!/usr/bin/env python3
"""Trace island shorelines from a straight-down satellite image into a JS data file for src/maps.js.

  python3 tools/trace-coast.py IMAGE --name wake --out src/coasts/wake.js --mpp 8.4 --north 163 \
      --sample land:310,275 --sample deep:100,100 ... --preview /tmp/trace.png

Each pixel is classed as land, shallow water (reef flat, lagoon) or deep water. With no --sample the
classes come from colour alone (dark blue is deep, turquoise and pale is shallow, the rest is land).
With --sample CLASS:X,Y points it works like a magic wand: every pixel takes the class of the sample
nearest to it in colour, then water spreads from the water samples through water-coloured pixels and
stops at edges in the image (a beach, the rim of the scrub). Whatever the water cannot reach is land,
so cleared ground the colour of the reef flat stays land as long as a shoreline shows around it. A
body of water with no sample in it comes out as land: look at --preview and add one.
Classes: land, shallow, deep, foam (surf: water whatever its roughness), skip (cloud, text, anything
to be filled in from its neighbours). --paint CLASS:X,Y,X,Y,... forces a polygon to a class for the
places the image cannot decide. --rough X,Y,X,Y,... marks a polygon of broken water (a reef flat behind the
surf, which is as rough as land): inside it colour alone decides and no sample is needed.

The masks are cleaned (specks and small holes removed), their outlines traced with marching squares
and simplified with Douglas-Peucker. Output is metres, x east and y south, centred on the land's
bounding box: `land` rings (even-odd: a ring inside another is a hole) and `reef` rings, the edge of the
shallow platform the land stands on. Needs numpy and Pillow only.
"""
import argparse
import json
import math
import sys
import textwrap

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

CLASSES = {'deep': 0, 'shallow': 1, 'land': 2, 'skip': 3, 'foam': 4}


def box(f, r):
    """Mean over a (2r+1) square window."""
    if r <= 0:
        return f
    k = 2 * r + 1
    c = np.pad(f, ((r + 1, r), (r + 1, r)), mode='edge').astype(np.float64).cumsum(0).cumsum(1)
    return ((c[k:, k:] - c[:-k, k:] - c[k:, :-k] + c[:-k, :-k]) / (k * k)).astype(np.float32)


def roughness(rgb, r):
    lum = rgb.mean(2)
    return np.sqrt(np.maximum(box(lum * lum, r) - box(lum, r) ** 2, 0))


def classify_auto(rgb):
    R, G, B = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    lum = (R + G + B) / 3
    cls = np.full(R.shape, CLASSES['land'], np.uint8)
    cls[(G - R > 20) | ((B - R > 12) & (lum > 70))] = CLASSES['shallow']
    cls[(B - R > 28) & (lum < 60)] = CLASSES['deep']
    cls[(lum > 225) & (np.abs(R - B) < 18)] = CLASSES['skip']
    return cls


def classify_samples(rgb, samples):
    H, W = rgb.shape[:2]
    best = np.full((H, W), np.inf, np.float32)
    cls = np.zeros((H, W), np.uint8)
    for c, x, y in samples:
        x0, y0 = max(int(x) - 1, 0), max(int(y) - 1, 0)
        ref = rgb[y0:y0 + 3, x0:x0 + 3].reshape(-1, 3).mean(0)
        d = ((rgb - ref) ** 2).sum(2)
        m = d < best
        best[m] = d[m]
        cls[m] = c
    return cls


def fill_skipped(cls):
    """Give skipped pixels the commonest class around them, working inwards from their edges."""
    cls = cls.copy()
    for _ in range(200):
        skip = cls == CLASSES['skip']
        if not skip.any():
            break
        votes = np.stack([box((cls == c).astype(np.float32), 2) for c in (0, 1, 2, 4)])
        known = votes.sum(0) > 0
        cls[skip & known] = np.array([0, 1, 2, 4], np.uint8)[votes.argmax(0)][skip & known]
    cls[cls == CLASSES['skip']] = CLASSES['deep']
    return cls


def label(mask):
    """4-connected components by row runs and union-find: (labels, sizes), labels 0 = background."""
    H, W = mask.shape
    parent = [0]

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    rows, prev = [], []
    for y in range(H):
        d = np.diff(np.concatenate(([0], mask[y].view(np.int8), [0])))
        cur = []
        for s, e in zip(np.flatnonzero(d == 1).tolist(), np.flatnonzero(d == -1).tolist()):
            n = len(parent)
            parent.append(n)
            for ps, pe, pid in prev:
                if ps < e and pe > s:
                    a, b = find(pid), find(n)
                    if a != b:
                        parent[max(a, b)] = min(a, b)
            cur.append((s, e, n))
        rows.append(cur)
        prev = cur
    ids, out = {}, np.zeros((H, W), np.int32)
    sizes = [0]
    for y, cur in enumerate(rows):
        for s, e, n in cur:
            r = find(n)
            if r not in ids:
                ids[r] = len(sizes)
                sizes.append(0)
            out[y, s:e] = ids[r]
            sizes[ids[r]] += e - s
    return out, np.array(sizes)


def drop_small(mask, min_area):
    lab, sizes = label(mask)
    return (sizes >= min_area)[lab] & mask


def fill_holes(mask, max_area):
    """Fill enclosed gaps smaller than max_area pixels (None: all of them)."""
    lab, sizes = label(~mask)
    edge = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))
    keep = np.zeros(len(sizes), bool)
    keep[edge] = True
    if max_area is not None:
        keep |= sizes >= max_area
    keep[0] = False
    return ~keep[lab]


def grow(mask, r):
    """Dilate (r > 0) or erode (r < 0) by a disc of radius |r| pixels."""
    if r == 0:
        return mask
    n = int(math.ceil(abs(r)))
    src = mask if r > 0 else ~mask
    out = src.copy()
    p = np.pad(src, n)
    H, W = mask.shape
    for dy in range(-n, n + 1):
        for dx in range(-n, n + 1):
            if (dx or dy) and dx * dx + dy * dy <= r * r + .5:
                out |= p[n + dy:n + dy + H, n + dx:n + dx + W]
    return out if r > 0 else ~out


def contours(field, level=.5):
    """Closed iso-lines of a 2D field by marching squares; points are (x, y) in pixel-centre coordinates."""
    f = np.pad(field.astype(np.float32), 1)
    H, W = f.shape
    b = f > level
    case = b[:-1, :-1] * 1 + b[:-1, 1:] * 2 + b[1:, 1:] * 4 + b[1:, :-1] * 8
    # cell edges: 0 top, 1 right, 2 bottom, 3 left; pairs are joined so the inside lies on the left
    table = {1: [(3, 0)], 2: [(0, 1)], 3: [(3, 1)], 4: [(1, 2)], 6: [(0, 2)], 7: [(3, 2)], 8: [(2, 3)], 9: [(2, 0)],
             11: [(2, 1)], 12: [(1, 3)], 13: [(1, 0)], 14: [(0, 3)]}
    nxt, pos = {}, {}

    def key(y, x, e):
        return (y, x, 0) if e == 0 else (y, x + 1, 1) if e == 1 else (y + 1, x, 0) if e == 2 else (y, x, 1)

    def point(k):
        y, x, v = k
        a, c = f[y, x], (f[y + 1, x] if v else f[y, x + 1])
        t = (level - a) / (c - a) if c != a else .5
        return (x - 1, y + t - 1) if v else (x + t - 1, y - 1)

    ys, xs = np.nonzero((case > 0) & (case < 15))
    for y, x in zip(ys.tolist(), xs.tolist()):
        c = int(case[y, x])
        if c in (5, 10):
            mid = (f[y, x] + f[y, x + 1] + f[y + 1, x] + f[y + 1, x + 1]) / 4 > level
            segs = ([(3, 0), (1, 2)] if not mid else [(3, 2), (1, 0)]) if c == 5 else ([(0, 1), (2, 3)] if not mid else [(0, 3), (2, 1)])
        else:
            segs = table[c]
        for a, e in segs:
            ka, ke = key(y, x, a), key(y, x, e)
            nxt[ka] = ke
            pos.setdefault(ka, point(ka))
    loops = []
    while nxt:
        start, k = next(iter(nxt)), None
        k, loop = start, []
        while k in nxt:
            loop.append(pos[k])
            k = nxt.pop(k)
        if k == start and len(loop) > 2:
            loops.append(np.array(loop, np.float64))
    return loops


def ring_area(p):
    return .5 * float(np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1]))


def simplify(p, tol):
    """Douglas-Peucker on a closed ring."""
    n = len(p)
    if n < 8:
        return p
    far = int(np.argmax(((p - p[0]) ** 2).sum(1)))
    keep = np.zeros(n + 1, bool)
    q = np.vstack([p, p[:1]])
    keep[[0, far, n]] = True
    stack = [(0, far), (far, n)]
    while stack:
        a, b = stack.pop()
        if b - a < 2:
            continue
        d, seg = q[b] - q[a], q[a + 1:b] - q[a]
        L = math.hypot(d[0], d[1])
        dist = np.abs(seg[:, 0] * d[1] - seg[:, 1] * d[0]) / L if L > 1e-9 else np.hypot(seg[:, 0], seg[:, 1])
        i = int(np.argmax(dist))
        if dist[i] > tol:
            m = a + 1 + i
            keep[m] = True
            stack += [(a, m), (m, b)]
    return q[:-1][keep[:-1]]


def trace(mask, blur, tol, min_ring):
    soft = np.asarray(Image.fromarray((mask * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(blur)), np.float32) / 255 if blur > 0 else mask.astype(np.float32)
    rings = [simplify(r, tol) for r in contours(soft) if abs(ring_area(r)) >= min_ring]
    return sorted(rings, key=lambda r: -abs(ring_area(r)))


def parse_points(text, n=None):
    c, _, rest = text.partition(':')
    if c not in CLASSES:
        sys.exit(f'unknown class {c!r}; use one of {", ".join(CLASSES)}')
    v = [float(t) for t in rest.replace(';', ',').split(',')]
    if len(v) % 2 or (n and len(v) != 2 * n):
        sys.exit(f'bad point list {text!r}')
    return CLASSES[c], list(zip(v[::2], v[1::2]))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('image')
    ap.add_argument('--name', required=True, help='identifier, used for the export name')
    ap.add_argument('--out', help='JS file to write (default: print a summary only)')
    ap.add_argument('--mpp', type=float, help='real metres per image pixel')
    ap.add_argument('--ruler', help='X1,Y1,X2,Y2,METRES: a known length in the image, instead of --mpp')
    ap.add_argument('--north', type=float, default=0, help='compass bearing of north in the image, degrees clockwise from up; the output is turned north-up')
    ap.add_argument('--flip', action='store_true', help='mirror the image left to right first')
    ap.add_argument('--coords-width', type=float, help='the image width that --sample/--paint/--crop/--ruler coordinates were measured on')
    ap.add_argument('--crop', help='X0,Y0,X1,Y1 region to trace')
    ap.add_argument('--sample', action='append', default=[], metavar='CLASS:X,Y')
    ap.add_argument('--paint', action='append', default=[], metavar='CLASS:X,Y,X,Y,...')
    ap.add_argument('--rough', action='append', default=[], metavar='X,Y,X,Y,...')
    ap.add_argument('--edge', type=float, default=5, help='brightness variation (0-255) that stops water spreading from a sample; 0 turns edges off')
    ap.add_argument('--jump', type=float, default=2, help='water crosses an edge this many pixels wide if no land-coloured pixel is in the way; 0: it never does')
    ap.add_argument('--denoise', type=int, default=3, help='median filter size before classing (odd, 0 off)')
    ap.add_argument('--open', type=float, default=1.5, dest='open_r', help='remove land thinner than twice this many pixels (surf lines, text)')
    ap.add_argument('--close', type=float, default=1.5, dest='close_r', help='bridge land gaps narrower than twice this many pixels')
    ap.add_argument('--min-width', type=float, default=0, help='drop islands that are nowhere this many pixels wide (a line of surf read as land)')
    ap.add_argument('--min-area', type=float, default=60, help='smallest island kept, pixels')
    ap.add_argument('--keep', type=int, default=0, help='keep only this many of the largest islands')
    ap.add_argument('--min-hole', type=float, default=400, help='smallest lake kept inside land, pixels')
    ap.add_argument('--blur', type=float, default=1.0, help='softening of the mask before tracing, pixels')
    ap.add_argument('--simplify', type=float, default=.6, help='Douglas-Peucker tolerance, pixels')
    ap.add_argument('--credit', default='', help='image title, author, licence and URL for the file header')
    ap.add_argument('--preview-zoom', type=int, help='preview pixels per image pixel')
    ap.add_argument('--preview', help='write a PNG of the image with the traced rings drawn on it')
    a = ap.parse_args()

    im = Image.open(a.image).convert('RGB')
    if a.flip:
        im = im.transpose(Image.FLIP_LEFT_RIGHT)
    cs = im.width / a.coords_width if a.coords_width else 1
    loc = lambda p: (p[0] * cs, p[1] * cs)
    mpp = a.mpp
    if a.ruler:
        x1, y1, x2, y2, m = [float(v) for v in a.ruler.split(',')]
        mpp = m / (math.hypot(x2 - x1, y2 - y1) * cs)
    if not mpp:
        sys.exit('give --mpp or --ruler')

    den = im.filter(ImageFilter.MedianFilter(a.denoise)) if a.denoise > 1 else im
    rgb = np.asarray(den, np.float32)
    if a.sample:
        samples = [(c, *loc(pts[0])) for c, pts in (parse_points(s, 1) for s in a.sample)]
        cls = classify_samples(rgb, samples)
    else:
        cls = classify_auto(rgb)
    painted, cx0, cy0 = np.zeros(cls.shape, bool), 0, 0
    if a.paint:
        cv, pv = Image.fromarray(cls), Image.new('L', im.size, 0)
        for s in a.paint:
            c, pts = parse_points(s)
            ImageDraw.Draw(cv).polygon([loc(p) for p in pts], fill=c)
            ImageDraw.Draw(pv).polygon([loc(p) for p in pts], fill=1)
        cls, painted = np.asarray(cv).copy(), np.asarray(pv) > 0
    if a.rough:
        pv = Image.fromarray(painted)
        for s in a.rough:
            ImageDraw.Draw(pv).polygon([loc(p) for p in parse_points('shallow:' + s)[1]], fill=1)
        painted = np.asarray(pv) > 0
    if a.crop:
        x0, y0, x1, y1 = [int(float(v) * cs) for v in a.crop.split(',')]
        cls, painted, im, cx0, cy0 = cls[y0:y1, x0:x1], painted[y0:y1, x0:x1], im.crop((x0, y0, x1, y1)), x0, y0
        samples = [(c, x - x0, y - y0) for c, x, y in samples if x0 <= x < x1 and y0 <= y < y1] if a.sample else []

    cls = fill_skipped(cls)
    first, stopped = cls.copy(), np.zeros(cls.shape, bool)
    if a.sample:
        water = (cls != CLASSES['land'])
        if a.edge > 0:
            smooth = (roughness(np.asarray(im, np.float32), 1) < a.edge) | (cls == CLASSES['foam']) | painted
            for c, x, y in samples:
                if c != CLASSES['land']:
                    smooth[max(int(y) - 2, 0):int(y) + 3, max(int(x) - 2, 0):int(x) + 3] = True
            stopped = water & ~smooth
            water &= smooth
        lab, sizes = label(water)
        seeds = np.zeros(len(sizes), bool)
        seeds[[lab[int(y), int(x)] for c, x, y in samples if c != CLASSES['land']]] = True
        seeds[np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1], lab[painted & water]]))] = True
        # water crosses an edge up to --jump pixels wide when it is water-coloured all the way through
        def creep(w):
            for _ in range(max(int(a.jump), 2)):
                w = w | (grow(w, 1) & stopped)
            return w
        for _ in range(60 if a.jump > 0 else 0):
            seeds[0] = False
            near = np.unique(lab[creep(seeds[lab])])
            if seeds[near].all():
                break
            seeds[near] = True
        seeds[0] = False
        water = creep(seeds[lab])
        cls = np.where(water, np.where(cls == CLASSES['deep'], 0, 1), CLASSES['land']).astype(np.uint8)
    land = grow(grow(cls == CLASSES['land'], -a.open_r), a.open_r)
    land = grow(grow(land, a.close_r), -a.close_r)
    if a.min_width > 0:
        lab, sizes = label(land)
        wide = np.zeros(len(sizes), bool)
        wide[np.unique(lab[grow(land, -a.min_width / 2)])] = True
        wide[0] = False
        land = wide[lab]
    land = drop_small(land, a.min_area)
    if a.keep:
        lab, sizes = label(land)
        sizes[0] = 0
        top = np.zeros(len(sizes), bool)
        top[np.argsort(-sizes)[:a.keep]] = True
        top[0] = False
        land = top[lab]
    land = fill_holes(land, a.min_hole)
    wet = land | (cls == CLASSES['shallow'])
    wet = grow(grow(wet, a.close_r), -a.close_r)
    lab, sizes = label(wet)
    touch = np.unique(lab[land])
    ok = np.zeros(len(sizes), bool)
    ok[touch] = True
    ok[0] = False
    reef = fill_holes(ok[lab], None)

    land_rings = trace(land, a.blur, a.simplify, a.min_area * .5)
    reef_rings = trace(reef, a.blur * 1.5, a.simplify * 1.5, a.min_area)

    th = math.radians(-a.north)
    co, si = math.cos(th), math.sin(th)
    turn = lambda p: np.column_stack([p[:, 0] * co - p[:, 1] * si, p[:, 0] * si + p[:, 1] * co]) * mpp
    L, Rf = [turn(r) for r in land_rings], [turn(r) for r in reef_rings]
    if not L:
        sys.exit('no land found')
    allp = np.vstack(L)
    mid = (allp.min(0) + allp.max(0)) / 2
    L, Rf = [r - mid for r in L], [r - mid for r in Rf]
    # image coordinates (as given to --sample) to output metres: [a, b, c, d, e, f] for x' = ax + by + c, y' = dx + ey + f
    aff = [co * mpp * cs, -si * mpp * cs, -(cx0 * co - cy0 * si) * mpp - mid[0], si * mpp * cs, co * mpp * cs, -(cx0 * si + cy0 * co) * mpp - mid[1]]
    ext = np.vstack(L + Rf)
    print(f'{a.name}: {mpp:.2f} m/pixel; land {len(L)} rings {[len(r) for r in L]} points, areas {[round(abs(ring_area(r)) / 1e4, 1) for r in L]} ha')
    print(f'  reef {len(Rf)} rings {[len(r) for r in Rf]} points; land extent {np.ptp(allp, 0).round()} m, reef extent {np.ptp(ext, 0).round()} m')

    if a.preview:
        k = a.preview_zoom or max(1, round(1400 / im.width))
        pv = im.resize((im.width * k, im.height * k), Image.LANCZOS)
        dr = ImageDraw.Draw(pv)
        for rings, col in ((reef_rings, (255, 220, 0)), (land_rings, (255, 40, 40))):
            for r in rings:
                dr.line([((x + .5) * k, (y + .5) * k) for x, y in np.vstack([r, r[:1]])], fill=col, width=1)
        for c, x, y in (samples if a.sample else []):
            dr.ellipse([x * k - 3, y * k - 3, x * k + 3, y * k + 3], outline=[(0, 0, 255), (0, 255, 255), (0, 255, 0), (255, 0, 255), (255, 255, 255)][c])
        pv.save(a.preview)
        mk = np.zeros(cls.shape + (3,), np.uint8)
        mk[reef] = (40, 190, 180)
        mk[land] = (200, 180, 120)
        mk[~reef & ~land] = (10, 40, 90)
        Image.fromarray(mk).resize((im.width * k, im.height * k), Image.NEAREST).save(a.preview.rsplit('.', 1)[0] + '-mask.png')
        # the colour classes before water spread: deep, shallow, land, foam; darker where an edge stopped it
        ck = np.array([(10, 40, 90), (40, 190, 180), (200, 180, 120), (255, 0, 255), (255, 255, 255)], np.uint8)[first]
        ck[stopped] //= 2
        Image.fromarray(ck).resize((im.width * k, im.height * k), Image.NEAREST).save(a.preview.rsplit('.', 1)[0] + '-class.png')

    if a.out:
        fmt = lambda rings: '[\n' + ',\n'.join('    [' + ','.join(f'[{x:.0f},{y:.0f}]' for x, y in r) + ']' for r in rings) + ',\n  ]'
        kept, drop = [], False
        for arg in sys.argv[2:]:
            if drop or arg in ('--out', '--credit', '--preview', '--preview-zoom'):
                drop = not drop
                continue
            kept.append(arg)
        cmd = ' '.join(arg if arg.replace('.', '').replace('-', '').replace(',', '').replace(':', '').replace('/', '').replace('_', '').isalnum() else json.dumps(arg) for arg in ['python3', 'tools/trace-coast.py', a.image.rsplit('/', 1)[-1]] + kept)
        head = f'/* Shoreline of {a.name}, traced by tools/trace-coast.py.\n'
        if a.credit:
            head += f'   Source image: {a.credit}\n'
        head += '   Metres, x east and y south (north is up), origin at the centre of the land. `land` rings are the\n   waterline (even-odd), `reef` rings the edge of the shallow reef platform. `fromImage` [a, b, c, d, e, f]\n   turns a pixel of the image (in the coordinates of the options below) into these metres:\n   x = a px + b py + c, y = d px + e py + f. Traced with:\n'
        head += textwrap.fill(cmd, 116, initial_indent='     ', subsequent_indent='       ', break_long_words=False, break_on_hyphens=False) + ' */\n'
        body = f'export const {a.name.upper()}_COAST = {{\n  name: {json.dumps(a.name)}, metresPerPixel: {mpp:.3f}, north: {a.north:g},\n  fromImage: [{', '.join(f'{v:.4f}' for v in aff)}],\n  extent: [{ext[:, 0].min():.0f}, {ext[:, 1].min():.0f}, {ext[:, 0].max():.0f}, {ext[:, 1].max():.0f}],\n  land: {fmt(L)},\n  reef: {fmt(Rf)},\n}};\n'
        with open(a.out, 'w') as f:
            f.write(head + body)
        print(f'  wrote {a.out}')


if __name__ == '__main__':
    main()
