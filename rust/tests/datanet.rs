//! China's Data Net keeps radar echoes in sight, also when what made one is gone.
use faultline_core::theater::Echo;
use faultline_core::*;

#[test]
fn an_echo_of_something_destroyed_does_not_end_the_match() {
    let p = |faction, team| PlayerConfig { faction, team, starting_credits: 100_000 };
    let mut g = Game::new_on_map(Config { seed: 7, half_extent_milli: 1, players: vec![p(Faction::Meridian, 0), p(Faction::Coalition, 1)] }, "frostline").unwrap();
    g.set_theater(true, 7);
    let (x, z) = g.starts[0];
    let (x, z) = (x - x / 4, z - z / 4);
    g.command(0, Command::SpawnCatalogUnit { unit_id: "m_command".into(), x, z }).unwrap();
    let track = *g.entities.keys().max().unwrap();
    g.command(0, Command::Craft { ids: vec![track], at: None, on: true }).unwrap();
    for _ in 0..30 * 6 {
        g.step();
    }
    let gone = EntityId::MAX;
    let mut echoed = false;
    for _ in 0..30 {
        g.theater.echoes.push(Echo { team: 0, who: gone, what: "c_abrams".into(), x, z, dir: (0, 0), tick: g.tick });
        g.step();
        echoed |= g.theater.echoes.iter().any(|e| e.who == gone);
    }
    assert!(echoed && g.entities.contains_key(&track));
}
