/* Four hill forts around a valley, with the one refinery where their main roads cross. The sector is the north-west
   base and the north side: its ridge is climbed from the side road at the west end and from the north-east base's
   terrace at the other. */
export const CROSS = {
  id: 'crossroads2', name: 'Crossroads', players: 4, N: 208, biome: 'temperate', sym: 4, seed: 31,
  flood: 'the side roads under the ridge flood', desc: 'Four hill forts above a market town. The only refinery stands on its square, where the four main roads meet. The ridges between the forts overlook the side roads and the edge of the valley.',
  sector: {
    starts: [[-150, -150]],
    plateaus: [
      [-150, -150, 65, 65, 8], [-182, -182, 52, 52, 8],
      [-98, -98, 41, 41, 4],
      [6, -130, 34, 14, 10], [30, -124, 26, 15, 10],
    ],
    ramps: [
      { pts: [[-114, -114], [-97, -97]], w: 18, h: [8, 4] },
      { pts: [[-79, -79], [-60, -60]], w: 18, h: [4, 0] },
      { pts: [[-98, -168], [-60, -172]], w: 9, h: [8, 0] },
      { pts: [[66, -148], [76, -121]], w: 9, h: [0, 4] },
      { pts: [[-50, -156], [-14, -132]], w: 11, h: [0, 10] },
      { pts: [[70, -100], [44, -119]], w: 11, h: [4, 10] },
    ],
    lakes: [[-4, -192, 24, 10], [-54, -22, 11, 9]],
    /* the side road floods between the ridge and the terrace */
    hollows: [[-46, -117, 15, .55]],
    roads: [
      { pts: [[-150, -150], [-114, -114], [-60, -60], [-24, -24], [0, 0]], w: 7 },
      { pts: [[-150, -150], [-124, -164], [-98, -168], [-60, -172], [-30, -166], [10, -160], [48, -160], [66, -148], [76, -121], [86, -86]], w: 5 },
      { pts: [[-60, -172], [-68, -152], [-46, -118], [-30, -88], [-22, -56], [-24, -24]], w: 5 },
    ],
    forests: [[34, -188, 18, .5], [-54, -22, 20, .45], [28, -88, 12, .45], [-44, -190, 10, .45]],
    towns: [[46, -80, 12, 4]],
    piles: [[-182, -136], [-136, -182], [-78, -116], [-50, -84]],
    derricks: [[22, -127], [64, -184]],
    yards: [[4, -62, 1]],
    forts: [[-69, -93]],
  },
  center: { towns: [[0, 0, 34, 16]], refineries: [[0, 0]] },
};
