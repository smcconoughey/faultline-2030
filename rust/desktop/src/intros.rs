//! What decides a match on each map, for the flight over it (`flyover.rs`,
//! `facts.rs`): the prize and the ways to it, and the line that parts the land.
//! A flight tells two of these, so over a few matches they teach the map. Never
//! a word about who plays: that is for the players to find out.
use faultline_core::ObjectiveKind::{self, *};

pub enum At {
    /// The nearest of these places; a site standing there tells what it pays.
    Near(&'static [(f32, f32)]),
    /// The nearest site of a kind.
    Own(ObjectiveKind),
}
use At::{Near, Own};

pub struct Point {
    pub at: At,
    pub name: &'static str,
    /// Why it matters, one line a time.
    pub say: &'static [&'static str],
    /// How far off the camera stands.
    pub dist: f32,
}

pub struct Text {
    pub map: &'static str,
    /// The prize first, then the ways.
    pub points: &'static [Point],
    /// The line's name, and what to say about it.
    pub fault: (&'static str, &'static [&'static str]),
    /// How the views from high up are turned.
    pub yaw: f32,
}

pub fn of(map: &str) -> Option<&'static Text> {
    TEXTS.iter().find(|t| t.map == map)
}

const EIGHTH: f32 = std::f32::consts::FRAC_PI_4;

const fn p(at: At, name: &'static str, dist: f32, say: &'static [&'static str]) -> Point {
    Point { at, name, say, dist }
}

const TEXTS: &[Text] = &[
    Text {
        map: "panama",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The bank at Gamboa", 100.0, &["The best pay on the map, on an island.", "Gold, right where the lake meets the cut."]),
            p(Own(Lockhouse), "The canal locks", 105.0, &["Hold the pair, and no enemy ship gets by.", "Whoever has the gates decides who sails."]),
            p(Own(Refinery), "The canal refineries", 100.0, &["Built in pairs. Take both.", "The second best money, on the water's edge."]),
            p(Near(&[(132.0, 85.0)]), "The Culebra Cut", 150.0, &["Ships pass in single file, right below the banks."]),
        ],
        fault: ("The Canal Cross", &["All the big money lies along it.", "Water one way, jungle roads the other."]),
        yaw: -EIGHTH,
    },
    Text {
        map: "frostline",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The middle bridge", 105.0, &["The short way over. It fills up first.", "Block it, and everybody has to go round."]),
            p(Near(&[(-100.0, -14.0), (100.0, 14.0)]), "The side bridge", 115.0, &["Quieter, and it leads into the flank.", "One at each end. Watch them both."]),
            p(Own(Derrick), "The river wells", 95.0, &["All the oil lies along the banks.", "Money, in plain sight of the far bank."]),
        ],
        fault: ("The Frozen River", &["Three bridges are the only way across.", "Hold two bridges, and you choose the fight."]),
        yaw: 0.0,
    },
    Text {
        map: "serpent",
        points: &[
            p(Own(Refinery), "The far refinery", 100.0, &["The real money is a long drive away.", "Rich, and far from any help."]),
            p(Near(&[(0.0, 2.0)]), "The canyon road", 110.0, &["The fast way, and watched from above.", "Straight through, under fire all along."]),
            p(Near(&[(-62.0, -72.0), (62.0, 72.0)]), "The plateau", 125.0, &["Guns up here outrange the whole road.", "Take the rim first, then the road."]),
            p(Near(&[(-83.0, 84.0), (83.0, -84.0)]), "The gorge", 105.0, &["One tank wide, and easy to forget.", "The back way to a refinery."]),
        ],
        fault: ("The Serpent Line", &["The canyon is tightest right here.", "Who holds the rim holds the road."]),
        yaw: 0.0,
    },
    Text {
        map: "tidewater",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The oil platform", 105.0, &["The only refinery, on the only road.", "Hold it, and nobody walks across."]),
            p(Near(&[(-105.0, 0.0), (105.0, 0.0)]), "The open strait", 170.0, &["Ships reach every harbour from here.", "No road here. Bring boats or aircraft."]),
            p(Own(Derrick), "The coast wells", 100.0, &["Close to home, and in range of ships."]),
        ],
        fault: ("The Deep Strait", &["One causeway. The rest goes by sea or air.", "Win the water, and the coast is open."]),
        yaw: 0.0,
    },
    Text {
        map: "dustdevil2",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The canyon town", 105.0, &["The only refinery, under four overlooks.", "Easy to enter, hard to keep."]),
            p(Near(&[(48.0, -11.0), (-49.0, 9.0)]), "The overlook", 120.0, &["Guns up here reach the whole town.", "Take the rock first, then the town."]),
            p(Own(Derrick), "The side wells", 100.0, &["The back way down leads past this well.", "The quiet way round, and it pays."]),
        ],
        fault: ("Dust Alley", &["It runs through the town, under the guns.", "High ground on both sides, money below."]),
        yaw: EIGHTH,
    },
    Text {
        map: "breakwater",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The container yard", 105.0, &["A maze of steel. Send people on foot.", "Its landing pad flies in free vehicles."]),
            p(Own(Refinery), "The quay refineries", 105.0, &["As far from one base as from the other.", "The quay road leads straight to it."]),
            p(Own(Derrick), "The harbour wells", 100.0, &["Quick money beside the quay road."]),
        ],
        fault: ("The Breakwater", &["Quay roads on both sides, a maze between.", "Go through the yard, or go round it."]),
        yaw: EIGHTH,
    },
    Text {
        map: "tripoint2",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The summit", 110.0, &["The only refinery, with the best view.", "Hold the top, and you hold the middle."]),
            p(Own(Derrick), "The terrace", 95.0, &["Half way up, and it pays for the climb.", "Take the terrace first, then the top."]),
            p(Near(&[(124.0, -71.0), (-124.0, -71.0), (0.0, 143.0)]), "The valley road", 150.0, &["It leads round the mountain, into the flank."]),
        ],
        fault: ("The Three-Way Split", &["It meets on the summit. So will you.", "Three valleys, and one top."]),
        yaw: 0.0,
    },
    Text {
        map: "whiteout",
        points: &[
            p(Near(&[(0.0, -51.0), (0.0, 51.0)]), "The pass", 140.0, &["Short, narrow, and easy to block.", "One of two. A rock stands between them."]),
            p(Near(&[(0.0, -176.0), (0.0, 176.0)]), "The long way round", 160.0, &["Slow and quiet, round the whole wall.", "It comes out behind the mountains."]),
            p(Own(Derrick), "The mountain wells", 100.0, &["Oil, right beside the pass."]),
        ],
        fault: ("The Whiteout Wall", &["Two passes, or the long way round.", "Hold a pass, and the wall works for you."]),
        yaw: 0.0,
    },
    Text {
        map: "crossroads2",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The market square", 105.0, &["The only refinery. All four roads end here.", "Real money, and four ways to lose it."]),
            p(Near(&[(22.0, -127.0), (127.0, 22.0), (-22.0, 127.0), (-127.0, -22.0)]), "The ridge", 130.0, &["It looks down on the side roads.", "High ground, with a well on top."]),
            p(Near(&[(-69.0, -93.0), (93.0, -69.0), (69.0, 93.0), (-93.0, 69.0)]), "The strongpoint", 105.0, &["Good walls, close to the main road."]),
        ],
        fault: ("The Crossroads", &["Over the ridges, down to the square.", "Four hills, and one square between them."]),
        yaw: 0.0,
    },
    Text {
        map: "slagworks",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The steelworks", 110.0, &["The only refinery, at the bottom of the pit.", "Quick to get down. Slow to get out."]),
            p(Near(&[(96.0, -96.0), (96.0, 96.0), (-96.0, 96.0), (-96.0, -96.0)]), "The slag heaps", 130.0, &["Guns up here cover the rim and the pit.", "High ground beside the rim road."]),
            p(Near(&[(58.0, -58.0), (58.0, 58.0), (-58.0, 58.0), (-58.0, -58.0)]), "The side ramp", 115.0, &["It leads into the flank of the works.", "Off the main road, down into the pit."]),
        ],
        fault: ("The Pit", &["Eight ramps down, one refinery at the bottom.", "Watch the rim, or be watched from it."]),
        yaw: EIGHTH,
    },
    Text {
        map: "atoll",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The lagoon islet", 115.0, &["The only refinery, with four bridges to it.", "Hold the islet, and you cut every bridge."]),
            p(Own(Derrick), "The reef pass", 110.0, &["The low way along the reef, and a well in it.", "Hold the pass, and your flank is safe."]),
        ],
        fault: ("The Broken Ring", &["Through every pass, and over the islet.", "Go round by the reef, or straight over."]),
        yaw: EIGHTH,
    },
    Text {
        map: "manifold",
        points: &[
            p(Own(Refinery), "The tank farm", 105.0, &["One between every two camps. Try for both.", "Half way to the next camp. Be quick."]),
            p(Near(&[(-34.0, -112.0), (96.0, -67.0), (93.0, 71.0), (-38.0, 111.0), (-117.0, -2.0)]), "The strongpoint", 105.0, &["It covers the refinery next to it."]),
            p(Near(&[(0.0, 0.0)]), "The pipeline hub", 130.0, &["Five wells round one strongpoint.", "Every road crosses here."]),
        ],
        fault: ("The Pipeline Star", &["Every arm of it passes a refinery.", "Five arms, five refineries."]),
        yaw: 0.0,
    },
    Text {
        map: "falkenjoch",
        points: &[
            p(Near(&[(-60.0, -75.0)]), "The mountain town", 120.0, &["Gold, guns and a tank works, all up here.", "Four ramps lead up. Choose one."]),
            p(Near(&[(-15.0, 9.0)]), "The tank works", 105.0, &["Hold the hall, and it builds you tanks."]),
            p(Near(&[(-267.0, -306.0)]), "The mountain airfield", 120.0, &["Fresh troops land here for its holder."]),
            p(Own(Refinery), "The valley refinery", 105.0, &["Start with your valley. The mountain can wait."]),
        ],
        fault: ("The Great Massif", &["Five valleys, and one mountain between them.", "Round the foot, or over the top."]),
        yaw: 0.0,
    },
    Text {
        map: "starfall",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The crater floor", 110.0, &["The only refinery, in a ruined city.", "Five ramps lead down to it."]),
            p(Near(&[(25.0, -32.0), (141.0, -145.0), (11.0, 54.0), (-62.0, 25.0)]), "The crash site", 105.0, &["Star metal buys what money cannot.", "Room for one mine. Take it, or tear it down."]),
            p(Near(&[(95.0, -126.0), (149.0, 51.0), (-3.0, 158.0), (-151.0, 46.0), (-90.0, -129.0)]), "The breach", 115.0, &["The narrow way round, with a well in it.", "A gap in the rim. Guard it, or use it."]),
        ],
        fault: ("The Crater Star", &["Through every breach, down to the city.", "Take the wide ramp, or the narrow breach."]),
        yaw: 0.0,
    },
    Text {
        map: "sixwinds",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The table mountain", 115.0, &["The only refinery. Six roads lead up.", "Hold the top, and all roads end at you."]),
            p(Own(Derrick), "The ravine well", 105.0, &["Woods and a well, off the main roads.", "Good cover for people on foot."]),
            p(Near(&[(31.0, -54.0), (62.0, 0.0), (31.0, 54.0), (-31.0, 54.0), (-62.0, 0.0), (-31.0, -54.0)]), "The rim", 110.0, &["A strongpoint between two of the roads."]),
        ],
        fault: ("The Six Winds", &["Down the ravines, and over the table.", "Six roads up, six ravines between."]),
        yaw: 0.0,
    },
    Text {
        map: "circuit",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The great chip plant", 110.0, &["Chips buy robots that money cannot.", "The biggest plant, in the middle of the city."]),
            p(Near(&[(51.0, -124.0), (124.0, -51.0), (124.0, 51.0), (51.0, 124.0), (-51.0, 124.0), (-124.0, 51.0), (-124.0, -51.0), (-51.0, -124.0)]), "The ring road", 145.0, &["It leads into every flank. Yours too.", "The quick way round the city."]),
            p(Own(Fab), "The chip plant", 105.0, &["The closest to your base. Take it early."]),
            p(Own(Derrick), "The ring road well", 100.0, &["Easy money on your way to the ring."]),
        ],
        fault: ("The Iron Ring", &["Eight roads in, one ring, one city.", "Every road ends at the same plant."]),
        yaw: 0.0,
    },
    Text {
        map: "wake",
        points: &[
            p(Own(Refinery), "The lagoon refinery", 110.0, &["One of two, and in reach of every boat.", "The best money on three thin islands."]),
            p(Near(&[(83.0, -110.0), (-133.0, 66.0)]), "The channel bridge", 125.0, &["The only road off the small island.", "Ships enter the lagoon right below it."]),
            p(Near(&[(20.0, 0.0)]), "The lagoon", 185.0, &["A short trip by boat, a very long drive.", "The far shore is closer than it looks."]),
        ],
        fault: ("The Wake Line", &["The island is thin. Every front is short.", "Long by road, short by water."]),
        yaw: 0.0,
    },
    Text {
        map: "frozenisles",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The walled islet", 120.0, &["The richest refinery, and only two bridges.", "One way in from the north, one from the south."]),
            p(Own(HeavyGun), "The ring guns", 115.0, &["They shell everybody but their owner.", "Take the guns, then take the islet."]),
            p(Near(&[(-118.0, -134.0), (118.0, -134.0), (-118.0, 134.0), (118.0, 134.0)]), "The ring bridge", 130.0, &["The road to the oil. Keep it open.", "Close this, and the ring is yours."]),
            p(Near(&[(0.0, -300.0), (0.0, 300.0)]), "The far oil island", 125.0, &["No bridge goes there. Take a boat."]),
        ],
        fault: ("The Cold Divide", &["Across the ring, through its best refinery.", "Bridges first. Then the ring."]),
        yaw: 0.0,
    },
    Text {
        map: "deathvalley",
        points: &[
            p(Near(&[(0.0, 0.0)]), "The river battery", 115.0, &["It reaches most of the oil down there.", "Take the guns, and the basin is yours."]),
            p(Near(&[(-132.0, 0.0), (132.0, 0.0)]), "The long bridge", 130.0, &["The way past the island, over the river."]),
            p(Own(Pad), "The basin pad", 105.0, &["On your way down, and it sends vehicles.", "Free vehicles, right beside the road."]),
            p(Own(Refinery), "The basin refineries", 105.0, &["Good money, right under the big guns."]),
        ],
        fault: ("The Valley Floor", &["Four bridges over one river.", "High ground at home, money at the bottom."]),
        yaw: 0.0,
    },
    Text {
        map: "twinfronts",
        points: &[
            p(Own(Refinery), "The river island", 110.0, &["Two islands, and the only two refineries.", "A bridge on either side, and no cover."]),
            p(Near(&[(-4.0, -178.0), (2.0, 176.0)]), "The outer crossing", 125.0, &["The long way over, into the flank.", "Far from the islands, and quieter."]),
            p(Near(&[(-58.0, 0.0), (58.0, 0.0)]), "The bluff", 120.0, &["It looks down on both islands.", "A strongpoint above the river."]),
        ],
        fault: ("The Twin River", &["Four roads, four crossings.", "Whoever leaves one open regrets it."]),
        yaw: 0.0,
    },
    Text {
        map: "sanfrancisco",
        points: &[
            p(Near(&[(-319.0, -205.0)]), "The Golden Gate", 175.0, &["One bridge, and big guns beside it.", "The only road to the north."]),
            p(Own(Port), "The bay ports", 115.0, &["Good money, and they mend your ships.", "Seven ports. Every one of them pays."]),
            p(Own(Landmark), "The landmark", 115.0, &["It pays nothing, and scores the most."]),
            p(Near(&[(257.0, -47.0)]), "The Bay Bridge", 165.0, &["The only road to the east shore."]),
            p(Near(&[(424.0, 83.0)]), "The east bay refinery", 115.0, &["The only refinery, right on the water."]),
        ],
        fault: ("The Bay Faults", &["Under the streets, and out into the bay.", "The city lies between two bridges."]),
        yaw: 0.0,
    },
];
