# Nation doctrine notes

Every nation is a different answer to the game's one sentence: *Faultline
2030 is the RTS where you win by seeing first, striking at range, and
holding the ground.* Each faction's `answer` and `force` in `src/data.js`
say which answer, and which named task force it sends to the Faultline.

How each nation's real-world way of war is meant to show up in the game, the
same way on land, in the air, at sea, in its buildings and tech, and in how
its bot plays. When you add a unit, upgrade or power for a nation, check it
against its line here. Sources are at the end.

## United States (`coalition`)

**Doctrine.** Multi-domain operations: see first through networked sensors,
strike at range with precision fires and air power, then close with armor.
The 2026 "How the Army Fights" guidance names convergence, long-range strike,
close battle and endurance over long distances.
**Weakness.** Everything is expensive, so losses hurt.

| Domain | How it shows |
| --- | --- |
| Faction | Everything sees 10% farther (ISR network); aircraft build 15% faster (sortie generation). |
| Land | Datalinked marking, Excalibur and guided rockets; Abrams now carries Trophy active protection (M1A2 SEPv3). |
| High ground | Howitzer Firebase, an upgrade of the Firebase: an M777A2 that fires guided shells at targets a datalink has painted, 20% farther. |
| Air | Raptor is now stealthy like every other 5th-gen fighter in the game; widest aircraft roster. |
| Sea | Aegis Burke, Virginia, Zumwalt shore fire. |
| Logistics | Chinook lift raised 80 to 110; second depot comes earlier in every bot build order. At 95 the US bot still won 5 of 20 scan seats (8 of 20 at 110). |
| Bot | Leans on Precision Strike doctrine (3 : 1.5 : 1). |

### Gen. Thackeray, Autonomous Systems Command (`c_auto`)

A fourth American general, Rust only (`data/autonomous.json`, merged at load
by `data::merge_autonomous`), and the only one with a roster of his own. The
other generals build, train, buy and order exactly what they did before: his
units and buildings carry `gen`, his orders and doctrine too, and nothing in
the simulation treats another force as networked (`Game::smart`).

**Doctrine.** No infantry and no crews. The robots are cheap to repeat rather
than strong: nothing they get raises damage or armor. What they have is
judgment (`src/sim/fleet.rs`).
**Weakness.** Power and bandwidth. A short grid halves both production and
the network, jamming cuts robots off from the plan, and units never gain rank.
Past the bandwidth cap the cheapest robots sit out strikes and only defend.

| Domain | How it shows |
| --- | --- |
| Strike plan | New units join by themselves. The network scouts, picks a target it can beat, sends enough and no more, forms up out of range, attacks together and leaves when the fight turns. A base too well defended to storm is shelled by CAMLs from out of its reach until the odds turn. Damaged robots drive home, repair and return, unless the group is winning or the workshop itself is under attack. A raid on the headquarters calls back every strike that isn't going well. Shots are shared out so that they don't all go into one dying target. |
| Attrition | Every unit of a type built makes the next 3% cheaper, to 15%. Bolt-Ms go for a tank when the trade is about even, and for anything else only when it is worth more than they cost, counting the ones that will be shot down on the way. |
| Land | Ripsaw M5 packs instead of tanks, CODiAQ quadrupeds, CAML launchers (four rockets for soft targets, one heavy missile for a tank or a building), Pulsar jammers, Roadrunner interceptors, ULTRAs that repair the group. |
| Optimus | Built at the Robotics Factory, not a barracks. Goes wherever infantry can, captures oil sites, nests in buildings and trenches with the best view and moves on before they fall. Takes one kit: Javelin, Sapper or Signals. |
| Air | YFQ-44A Fury and Altius, plus the X-BAT, which needs no pad, and U-Hawk haulers. They fight enemy aircraft over the base and the strike group. Ground air defenses keep them away until there are two Furies ready for each missile site; those go in together and hit the sites first. The X-BAT's infrared search finds stealth jets. A direct order takes a drone off the strike plan and it flies what it is told; a Fury rejoins the plan when it lands to rearm. |
| Home defense | Any robot or aircraft standing idle near the base answers a raid, whether or not it is on the strike plan, then goes back to its post. Roadrunners spread out over the reactors, data centers and factories. |
| Sea | No crews afloat either. Corsair packs scout and swarm, the Marauder fires containerized missiles from behind them, the Dive-XL lies in wait with Copperhead torpedoes, and the ALPV lands Optimus squads almost unseen. Ships get their own strike plan: at least two together, and only against what they can reach from the water. |
| Power | Reactors upgraded where they stand (8, 16, 30 power), solar farms (3 each), and data centers instead of supply drops: cash and bandwidth for 5 power each, or 12 as a Compute Campus that earns two and a half times as much. Short of power they slow down instead of stopping. |
| Powers | Firmware Push, Barracuda Salvo, Arsenal Drop. |

Some liberties. The Army halted the Robotic Combat Vehicle program in 2025;
here the Ripsaw M5 went ahead, and its guided missile is our addition. The X-BAT has been announced, not fielded. Optimus is a factory
robot, and arming it is this game's invention. Saronic names no weapon for the
Corsair, so its 25 mm mount is ours, as is the Marauder's four-cell launcher
(the ship itself is built around container payloads). The Dive-XL's looks come
from Ghost Shark, the Australian version.

## China (`meridian`)

**Doctrine.** Systems confrontation and systems-destruction warfare: blind
and paralyse the enemy's network with information-firepower strikes, the
Rocket Force, and a dense integrated air defense, backed by the largest
shipbuilding industry in the world.
**Weakness.** No combat since 1979 and a centralised command culture.

| Domain | How it shows |
| --- | --- |
| Faction | Ships build 20% faster; air defense vehicles and ships reach 10% farther; units gain veterancy 25% slower. |
| Land | Command Track aura, PHL-16 weighted higher in the bot's mix, fewer pure tank spam picks (Type 96B weight 6 to 4.5, ZBL-08 2 to 2.5). |
| High ground | Mountain Gun, an upgrade of the Bastion Gun: PL-66 howitzers that reload faster for every other one within 30 m, a battery rather than a gun. |
| Powers | Rocket Force general now speeds Dongfeng and hypersonic strikes too, no longer a copy of Russia's artillery general. |
| Sea | Maritime militia swarms, Houbei packs, Renhai. |
| Air | High-Altitude Balloon (`data/airships.json`), after the balloon that crossed North America in 2023: unarmed, slow and high, its payload hacks enemy buildings it drifts over (shut down, or with upgrades drain credits, or both). Information-first systems warfare from the stratosphere. |

## Ashfall Front (`ashfall`)

**Who.** Jabhat al-Ramad, the Ashfall Front: a fictional militia, drone and
missile network dug into the Sabkha Rift, a fictional stretch of Gulf oil
coast where the 2027 refinery fires never went out. It is one named
network with one home, not a stand-in for a region, and it fights every
task force that comes to the Faultline. Its playbook is modelled on how
real militia-and-missile networks fight (see the MEI source), not on any
one group.
**Doctrine.** Be everywhere: decentralised militias, drones and missiles as
the main striking arm, tunnels, ATGMs and anti-ship harassment.
**Weakness.** No air force and little air defense.

| Domain | How it shows |
| --- | --- |
| Faction | No grid, rubble rebuilds, scrap, tunnels (unchanged). |
| Buildings | Inflatable decoys no longer block movement. Bots used to ring their own base with them and wall their own vehicles in. |
| High ground | Hidden Howitzer, an upgrade of the Gun Nest: a captured D-30 under netting that nobody without a detector sees until it fires. |
| Bot | Attacks earlier with smaller waves (first wave x0.85, wave size x0.9); prefers AP Rockets and Camo Netting over EMP. |

## United Kingdom (`uk`)

**Doctrine.** A small, highly trained professional force. The 2025 Strategic
Defence Review's 20-40-40 model puts 20% of combat power in crewed platforms,
40% in reusable drones and 40% in expendable ones, to make the army ten
times more lethal.
**Weakness.** Very little mass.

| Domain | How it shows |
| --- | --- |
| Faction | Veterans with 10% more health (unchanged); now counted as a drone user. |
| Land | New 20-40-40 Strike Drones upgrade at the Signals Hub: every M270 salvo launches two loitering munitions and drones see 25% farther. |
| High ground | Commando Battery, an upgrade of the Firebase: two L118 light guns firing in turn, light enough to be laid steeply, so their dead ground grows only half as fast with the height. |
| Logistics | MAN SV lift 100 to 110 (it was the weakest truck among the conventional armies). |
| Bot | Fewer Challengers (5 to 4), more Archer, M270 and Protector; prefers RAF Precision doctrine. |

## Russia (`russia`)

**Doctrine.** Reconnaissance-fires: drones find targets, massed artillery,
glide bombs and loitering munitions strike, then small infiltration and
assault groups take the ground. Armor use has fallen sharply since 2023.
**Weakness.** Under-trained infantry and heavy losses; poor combined arms.

| Domain | How it shows |
| --- | --- |
| Faction | Infantry 15% cheaper (was 10%); the 10% health cut was dropped in the Dec 19 balance pass; artillery fires 15% faster; units gain veterancy 20% faster (battle-hardened). |
| Generals | Guards Tank Army is now cope cages and ERA (tanks +15% health, 10% cheaper) and Rocket Troops add Iskander recharge, no longer copies of China's. |
| High ground | Giatsint Position, an upgrade of the Gun Emplacement: the longest gun of all in the deepest pit, with the widest dead ground in front of it. |
| Bot | Counts as a mass army; more Shturm, Msta, Lancet, Orlan and Krasukha, fewer tanks; prefers Fire Superiority, then Glide Bombs. |
| Air | Atlant-B armored bombardment airship (`data/airships.json`), a fictional 2030 military build of RosAeroSystems' Atlant heavy-lift airship: crawls in at 4.5 m/s, armor plate cuts rifle and autocannon damage by 65%, carpet-bombs the ground beneath (pins infantry) and falls in a fireball. Massed fires, delivered from the sky. |

## North Korea (`korea`)

**Doctrine.** Military-first mass: the world's densest artillery and rocket
belt, missiles, a huge special operations force, infiltration tunnels and a
large coastal submarine fleet. Kursk taught it small-team tactics and drones.
**Weakness.** Old vehicles and aircraft, fuel and logistics shortages.

| Domain | How it shows |
| --- | --- |
| Faction | Cheaper and faster infantry, weaker vehicles and aircraft (unchanged); submarines build 20% faster. |
| High ground | The M-46 battery it always had now gains reach from a cliff; no new gun. |
| Bot | Counts as a mass army; attacks earlier with smaller waves; prefers Artillery Belt. |

## Openings: the first five minutes

Every nation opens differently (`factions.<f>.opening`, data.js `OPENING`,
`src/sim/opening.rs`). A few units start beside the builder, and for the
first 300 s opening prices and ranks apply on top of the standing national
traits. The briefing card gives the nation's line as the match starts, a
message gives the plan, the top bar shows the line with a countdown (hover for
the plan), and the setup screen shows both. The bot leans its army mix (`armyW` multipliers) and build order the
same way.

| Nation | Line | Starts with | First five minutes | Bot opens with |
| --- | --- | --- | --- | --- |
| USA | You win by marking. | Humvee with a recon drone kit, Raider | Humvees -30%, drones -30%, Airfield -25% cost and 30% faster; tanks +20% | Airfield right after the first production building; Humvees, Apaches, few Abrams |
| China | You win by staying together. | Command Track | Infantry -10% cost and 30% faster; air defense (vehicles and HQ-9 sites) -20% | Conscripts around Command Tracks, PGL-625s |
| Ashfall Front | You win by being everywhere. | Three militia, FPV drone | Tunnel Entrances half price, drones -25%, infantry 25% faster; no grid (standing) | Quads, Technicals, FPVs; tunnels as before |
| UK | Every loss is a decision. | Jackal, Rifle Section (Elite) | Everything trained arrives Elite instead of Veteran but takes 25% longer to train (30 s grace for late queues) | Jackals and Ajax, fewer riflemen |
| Russia | You win by fires. | Orlan-10, two motor riflemen | Orlans -40%, artillery -15% cost and 20% faster | Orlans, Msta-S, Tornado (build order unchanged: an earlier air base cost the bot its second depot) |
| North Korea | You win by weight of fire. | Three riflemen, mortar team | Hardened Artillery Sites -25%, Infiltration Tunnels -40%, mortar teams -20% | A dug-in gun before (or right after) the factory; mortars, Koksan |

Tuned on 8-seed Dust Devil bot matches (hard): a 25% UK price rise left the UK
bot at 9 wins in 40, so its cost became training time. Win rates span 37-61%,
the same spread as before the openings (38-61%).

Russia and North Korea both win with artillery, so they open apart: Russia's
fires are mobile and found by drones, North Korea's are dug in, fed by mass
infantry and tunnels.

## Civilians and covert assets

Civilians walk the towns of every map with civilian buildings
(`data/covert.json`, `src/sim/covert.rs`). Select infantry can talk one
round into an agent; what the agent does follows the nation's doctrine.
A dormant agent looks like any civilian and no detector, radar, scout or
infiltrator can find it; it shows only while it acts and a few seconds
after. Up to 4 agents per player.

| Nation | Recruiters | Agent | Role | Disguise |
| --- | --- | --- | --- | --- |
| USA | Raiders | Local Partner | Lookout: Spot reveals 36 m for 20 s and marks targets for precision fires (by, with and through; partners feed the ISR net) | No |
| China | Cyber Specialist, Conscript | Informant | Lookout: widest net, 44 m for 25 s, no marking (information-first systems warfare) | No |
| UK | SAS Patrol | Local Source | Lookout: 34 m for 20 s, marks targets for the 20-40-40 drones | No |
| Ashfall Front | Militia, Saboteur | Sleeper Cell | Saboteur: charge takes 35% health, 20 s offline | Militia, RPG, Saboteur, Sapper |
| Russia | Spetsnaz | DRG Agent | Saboteur: 25% health, 30 s offline (rail and power sabotage) | Spetsnaz |
| North Korea | Storm Corps | Sleeper Agent | Saboteur: 30% health, 25 s offline | Storm Corps |

Disguised soldiers hold fire, walk at a civilian pace and are invisible to
sensors; an enemy soldier within 6 m sees through it, and an attack order
or a shot drops it. France (hidden, not on the faction lists) has no army, so no agents.

## Engine pieces this added

* `factions.<f>.ai.first` / `.wave`: bot tempo multipliers for the first
  attack time and wave size.
* `choices.<f>.opts[].bot`: how likely the bot is to commit to that doctrine.
* `factions.<f>.mods.xp`: how fast kills turn into veterancy.
* Trait `mass`: the bot keeps the large standing army floor of a mass army.

## Sources

* Breaking Defense, Army halts the Robotic Combat Vehicle award: https://breakingdefense.com/2025/05/army-to-cancel-planned-robotic-combat-vehicle-award-pause-howitzer-competition-sources/
* TWZ, the rise of X-BAT: https://www.twz.com/air/the-rise-of-x-bat
* US Army, Common Autonomous Multi-Domain Launcher: https://www.army.mil/article/294997/army_selects_systems_integration_partner_for_multi_domain_launcher
* US Army, the launcher's sizes and what they fire: https://www.army.mil/article/287739/army_developing_new_iterations_of_autonomous_missile_launcher
* Lockheed Martin, U-Hawk: https://lockheedmartin.com/uhawk
* Defense News, Anduril Pulsar: https://www.defensenews.com/industry/techwatch/2024/05/06/anduril-touts-pulsar-jammers-that-rapidly-adapt-to-changing-threats/
* TWZ, Bolt-M: https://www.twz.com/uncategorized/inside-andurils-bolt-m-kamikaze-drone-program
* Janes, Ghost-X: https://janes.com/defence-news/dsei-2023-anduril-industries-develops-enhanced-ghost-uas
* Janes, Roadrunner: https://www.janes.com/defence-intelligence-insights/defence-news/air/anduril-unveils-roadrunner-vtol-and-c-uas
* Army Recognition, Barracuda-500: https://www.armyrecognition.com/news/aerospace-news/2026/u-s-air-force-backs-anduril-barracuda-500-for-up-to-8000-affordable-cruise-missiles-a-year
* The Defense Post, Overland AI ULTRA: https://thedefensepost.com/2026/05/18/overland-ai-test-ultra-vehicles/
* Saronic, Corsair and the other boats: https://www.saronic.com/vessels
* The Defense Post, Saronic's vessels: https://thedefensepost.com/2025/12/15/saronic-autonomous-vessels/amp/
* PortNews, Marauder: https://en.portnews.ru/news/392219/
* New Atlas, Copperhead torpedoes for uncrewed submarines: https://newatlas.com/military/copperhead-torpedoes-autonomous-submarines/
* The Aviationist, YFQ-44A Fury: https://theaviationist.com/2026/09/16/andurils-yfq-44a-fury-air-to-ground-munitions/
* US Army, "Army releases 'How the Army Fights' operational warfighting guidance": https://www.army.mil/article/295971
* NIDS China Security Report 2025, chapter 1: https://www.nids.mod.go.jp/english/publication/perspectives/pdf/2025/3_eChapter01.pdf
* SCMP, PLA shift to systems warfare: https://www.scmp.com/news/china/military/article/3365761/pla-shift-systems-warfare-means-taiwans-defences-need-change-experts
* MEI, Axis of Resistance backgrounder: https://mei.edu/backgrounder/axis-of-resistance/
* Forces News, 20-40-40 explainer: https://www.forcesnews.com/services/army/explainer-what-20-40-40-and-how-will-it-transform-battlefield
* RUSI, Emergent Approaches to Combined Arms Manoeuvre in Ukraine: https://www.rusi.org/explore-our-research/publications/insights-papers/emergent-approaches-combined-arms-manoeuvre-ukraine
* 38 North, North Korea's intervention in Kursk: https://www.38north.org/2025/02/north-koreas-military-intervention-in-kursk-a-high-casualty-learning-curve/
* RUSI, How North Korea is modernising its defence: https://www.rusi.org/explore-our-research/publications/commentary/how-north-korea-modernising-its-defence
