/* The capturable heavy battery. Stand-in until the real guns are built. */
export function battery(b) {
  b.box(9, .5, 9, 0, .25, 0, 0x8a867c); b.at(0, .5, 0, 0, () => { b.box(5, 2.2, 5, 0, 1.1, 0, 0x5d6157); for (const x of [-.9, .9]) b.cyl(.28, 7, x, 1.5, 5, 0x3a3d40, { rx: Math.PI / 2 }); });
  b.meta.h = 4;
}
