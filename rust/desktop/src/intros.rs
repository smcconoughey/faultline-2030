//! What the flight over a map says: a line under its name, the places it stops
//! at, and what the line where the sides meet is called there. What a site pays
//! and does comes from the rules, so no figures here. A map without a text of
//! its own gets one made from its sites (`flyover.rs`).
use faultline_core::ObjectiveKind::{self, *};

pub enum At {
    /// The site of a kind nearest to a point.
    Site(ObjectiveKind, f32, f32),
    /// The one nearest to the player's base.
    Own(ObjectiveKind),
    /// Of several places alike, the nearest to the player's base.
    Place(&'static [(f32, f32)]),
}

pub struct Stop {
    pub at: At,
    pub name: &'static str,
    pub say: &'static str,
    /// How far off the camera stands.
    pub dist: f32,
}

pub struct Text {
    pub map: &'static str,
    pub line: &'static str,
    pub stops: &'static [Stop],
    /// Its name and why they fight there, when the sides are the map's own.
    pub fault: (&'static str, &'static str),
    /// How the views from high up are turned.
    pub yaw: f32,
}

const fn stop(at: At, name: &'static str, say: &'static str, dist: f32) -> Stop {
    Stop { at, name, say, dist }
}

pub fn of(map: &str) -> Option<&'static Text> {
    TEXTS.iter().find(|t| t.map == map)
}

const TEXTS: &[Text] = &[
    Text {
        map: "panama",
        line: "Two oceans. One canal. Everybody wants it.",
        stops: &[
            stop(At::Own(Lockhouse), "The canal locks", "Whoever holds the gates decides who sails.", 100.0),
            stop(At::Own(Refinery), "The canal refineries", "Built in pairs, and never shared for long.", 100.0),
            stop(At::Site(Bank, 0.0, 0.0), "The bank at Gamboa", "An island of gold, equally far from everybody.", 88.0),
        ],
        fault: ("The Canal Cross", "Four teams, four corners, and all the money in the middle."),
        yaw: -std::f32::consts::FRAC_PI_4,
    },
    Text {
        map: "frostline",
        line: "One frozen river. Three ways over it.",
        stops: &[
            stop(At::Place(&[(0.0, 0.0)]), "The middle bridge", "The short way over, and the first to get crowded.", 90.0),
            stop(At::Place(&[(-100.0, -14.0), (100.0, 14.0)]), "The side bridges", "Quieter. Until somebody else has the same idea.", 95.0),
            stop(At::Own(Derrick), "The river wells", "Drill on the bank, within sight of the other side.", 82.0),
        ],
        fault: ("The Frozen River", "Three bridges, two armies, and very thin ice."),
        yaw: 0.0,
    },
    Text {
        map: "serpent",
        line: "One road, plenty of corners, somebody round each of them.",
        stops: &[
            stop(At::Place(&[(0.0, 2.0)]), "The canyon road", "Fast, straight to the enemy, and watched from above.", 95.0),
            stop(At::Own(Refinery), "The far refineries", "Rich, and a long drive home for whoever takes them.", 90.0),
            stop(At::Own(Derrick), "The desert wells", "Easy to take, and just as easy to lose.", 82.0),
        ],
        fault: ("The Serpent Line", "It crosses the road where the canyon is at its tightest."),
        yaw: 0.0,
    },
    Text {
        map: "tidewater",
        line: "Two islands, one causeway, a lot of deep water.",
        stops: &[
            stop(At::Site(Refinery, 0.0, 0.0), "The oil platform", "The only road across runs right through it.", 95.0),
            stop(At::Own(Derrick), "The coast wells", "Close to home, and close to enemy ships.", 85.0),
        ],
        fault: ("The Deep Strait", "Bring boats, bring aircraft, or queue on the causeway."),
        yaw: 0.0,
    },
    Text {
        map: "dustdevil2",
        line: "Two mesas, and a very unlucky town in between.",
        stops: &[
            stop(At::Site(Refinery, 0.0, 0.0), "The canyon town", "Everybody drives down here. Not everybody drives back up.", 95.0),
            stop(At::Own(Derrick), "The side wells", "The quiet way round, and it pays.", 82.0),
        ],
        fault: ("Dust Alley", "It runs through the town, under guns on every side."),
        yaw: std::f32::consts::FRAC_PI_4,
    },
    Text {
        map: "breakwater",
        line: "Containers, cranes and nowhere to turn a tank.",
        stops: &[
            stop(At::Site(Pad, 0.0, 0.0), "The container yard", "A maze of steel boxes. Send people on foot.", 90.0),
            stop(At::Own(Refinery), "The quay refineries", "Equally far from both bases, so be first.", 92.0),
            stop(At::Own(Derrick), "The harbour wells", "Handy money beside the quay road.", 82.0),
        ],
        fault: ("The Breakwater", "Two headlands look down on one very crowded yard."),
        yaw: std::f32::consts::FRAC_PI_4,
    },
    Text {
        map: "tripoint2",
        line: "Three valleys. One mountain. Room for one at the top.",
        stops: &[
            stop(At::Own(Derrick), "The terrace wells", "Half way up, and a good place for a rest.", 80.0),
            stop(At::Site(Refinery, 0.0, 0.0), "The summit", "The best money and the best view on the map.", 92.0),
        ],
        fault: ("The Three-Way Split", "It meets on the summit. So will you."),
        yaw: 0.0,
    },
    Text {
        map: "whiteout",
        line: "A wall of rock, two gaps, and a lot of snow.",
        stops: &[
            stop(At::Place(&[(0.0, -51.0), (0.0, 51.0)]), "The passes", "Short, narrow, and never empty.", 140.0),
            stop(At::Own(Derrick), "The mountain wells", "They stand on the way to the enemy. Of course.", 82.0),
        ],
        fault: ("The Whiteout Wall", "Hold a pass, or take the long way round it."),
        yaw: 0.0,
    },
    Text {
        map: "crossroads2",
        line: "Four roads, one market square, no traffic lights.",
        stops: &[
            stop(At::Site(Refinery, 0.0, 0.0), "The market square", "All four roads end here, right at the refinery.", 90.0),
            stop(At::Own(Derrick), "The valley wells", "Between two hill forts, and seen from both.", 82.0),
        ],
        fault: ("The Crossroads", "Every main road ends at the same square."),
        yaw: 0.0,
    },
    Text {
        map: "slagworks",
        line: "A steel town at the bottom of a very big hole.",
        stops: &[
            stop(At::Own(Derrick), "The mine wells", "Yours if you hurry down the ramp.", 82.0),
            stop(At::Site(Refinery, 0.0, 0.0), "The steelworks", "Straight down from every base. Coming back up is harder.", 95.0),
        ],
        fault: ("The Pit", "Four ramps down, one refinery, and slag heaps all round."),
        yaw: std::f32::consts::FRAC_PI_4,
    },
    Text {
        map: "atoll",
        line: "Four reefs, four bridges, one little island.",
        stops: &[
            stop(At::Own(Derrick), "The reef passes", "Between you and a neighbour, so say hello.", 85.0),
            stop(At::Site(Refinery, 0.0, 0.0), "The lagoon islet", "Four bridges lead here. None of them is quiet.", 95.0),
        ],
        fault: ("The Broken Ring", "Neighbours meet in the passes, and everybody on the islet."),
        yaw: std::f32::consts::FRAC_PI_4,
    },
    Text {
        map: "manifold",
        line: "Five camps, five refineries, and nobody to share with.",
        stops: &[
            stop(At::Own(Refinery), "The tank farms", "One between every two neighbours. Good fences help.", 92.0),
            stop(At::Own(Derrick), "The camp wells", "Warm up here before you go visiting.", 82.0),
        ],
        fault: ("The Pipeline Star", "Every neighbour wants the refinery next door."),
        yaw: 0.0,
    },
    Text {
        map: "falkenjoch",
        line: "Five quiet valleys, and a very busy mountain.",
        stops: &[
            stop(At::Site(Bank, -60.0, -75.0), "The gold reserve", "Up on the plateau, behind walls and other people.", 92.0),
            stop(At::Site(Armsworks, -15.0, 9.0), "The tank works", "Hold the hall and it works for you.", 90.0),
            stop(At::Site(Airhead, -267.0, -306.0), "The mountain airfield", "A long climb, but the help comes by air.", 100.0),
            stop(At::Own(Refinery), "The valley refineries", "Start with these. The mountain can wait.", 88.0),
        ],
        fault: ("The Great Massif", "The valleys meet at its foot, the armies at the top."),
        yaw: 0.0,
    },
    Text {
        map: "starfall",
        line: "Something big fell here. Something else is about to.",
        stops: &[
            stop(At::Place(&[(25.0, -32.0), (141.0, -145.0), (11.0, 54.0), (-62.0, 25.0)]), "The fallen iron", "Room for one mine beside each. It makes the hardest guns there are.", 88.0),
            stop(At::Site(Refinery, 0.0, 0.0), "The crater floor", "Down in the ruins, under everybody's guns.", 95.0),
            stop(At::Own(Derrick), "The breach wells", "In the gap between you and your neighbour.", 82.0),
        ],
        fault: ("The Crater Star", "Five ramps run down to one ruined city."),
        yaw: 0.0,
    },
    Text {
        map: "sixwinds",
        line: "Six camps, one table mountain, wind from everywhere.",
        stops: &[
            stop(At::Own(Derrick), "The ravine wells", "In the woods, halfway to your neighbour.", 82.0),
            stop(At::Site(Refinery, 0.0, 0.0), "The table mountain", "Six roads lead up. Only one army stays.", 98.0),
        ],
        fault: ("The Six Winds", "It runs through every ravine and up to the table."),
        yaw: 0.0,
    },
    Text {
        map: "circuit",
        line: "Eight bases on one ring road. Mind the traffic.",
        stops: &[
            stop(At::Site(Fab, 0.0, 0.0), "The chip plant", "Whoever holds it builds what nobody else can.", 88.0),
            stop(At::Own(Derrick), "The ring road wells", "Lakes and ridges keep the neighbours out. Mostly.", 82.0),
        ],
        fault: ("The Iron Ring", "Neighbours fight for the ring road, and all of them for the city."),
        yaw: 0.0,
    },
    Text {
        map: "wake",
        line: "Eight bases, three thin islands, no room at all.",
        stops: &[
            stop(At::Place(&[(83.0, -110.0), (-133.0, 66.0)]), "The channel bridges", "The only road off the small islands.", 95.0),
            stop(At::Own(Refinery), "The lagoon refineries", "Close to the water, and to everyone with a boat.", 92.0),
            stop(At::Own(Derrick), "The beach wells", "Oil with a sea view.", 82.0),
        ],
        fault: ("The Wake Line", "The island is thin, so every front is a short one."),
        yaw: 0.0,
    },
    Text {
        map: "frozenisles",
        line: "Four a side, on ice, with bridges in between.",
        stops: &[
            stop(At::Own(HeavyGun), "The ring guns", "Big guns, cold hands, long reach.", 95.0),
            stop(At::Site(Refinery, 0.0, 0.0), "The walled islet", "One bridge from the north, one from the south.", 98.0),
            stop(At::Site(Refinery, 0.0, -300.0), "The far oil islands", "No bridge goes there. Bring a boat.", 95.0),
        ],
        fault: ("The Cold Divide", "Straight across the ring island, and through its richest refinery."),
        yaw: 0.0,
    },
    Text {
        map: "deathvalley",
        line: "Everybody up high, all the oil down below.",
        stops: &[
            stop(At::Site(HeavyGun, 0.0, 0.0), "The river battery", "It reaches almost everything worth having down there.", 100.0),
            stop(At::Own(Pad), "The basin pads", "On the way down, and worth a stop.", 88.0),
            stop(At::Own(Refinery), "The basin refineries", "Good money within range of the big guns.", 88.0),
        ],
        fault: ("The Valley Floor", "Eight armies come down the hill, and the river gets busy."),
        yaw: 0.0,
    },
    Text {
        map: "twinfronts",
        line: "Two bluffs, one river, four a side.",
        stops: &[
            stop(At::Own(Refinery), "The river islands", "Two crossings, two refineries, and no cover.", 95.0),
            stop(At::Own(Derrick), "The bluff wells", "Safe behind the line, as long as there is one.", 82.0),
        ],
        fault: ("The Twin River", "Four crossings. Somebody has to hold every one of them."),
        yaw: 0.0,
    },
    Text {
        map: "sanfrancisco",
        line: "The bay by night. Lovely lights, terrible neighbours.",
        stops: &[
            stop(At::Site(HeavyGun, -279.0, -119.0), "The Golden Gate guns", "They watch the bridge and everything under it.", 100.0),
            stop(At::Site(Landmark, -6.0, -288.0), "The island in the bay", "Everybody has heard of it. Nobody left it easily.", 95.0),
            stop(At::Own(Port), "The bay ports", "Good money, and ships love them.", 92.0),
            stop(At::Site(Refinery, 424.0, 83.0), "The east bay refinery", "The richest site here, and right on the water.", 92.0),
        ],
        fault: ("The Bay Faults", "It runs under the streets, and out into the bay."),
        yaw: 0.0,
    },
];
