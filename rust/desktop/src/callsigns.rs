//! Callsigns for veterans: the same unit gets the same name everywhere, from
//! its own nation's list. A captured or defected unit keeps its name.

use crate::cat;
use faultline_core::Faction;

const NAMES: [(Faction, [&str; 40]); 6] = [
    (Faction::Coalition, [
        "Reyes", "Kowalski", "Brennan", "Calloway", "Castillo", "Nakamura", "Mercer", "Harlan", "Duarte", "Rourke",
        "Hollis", "Whitaker", "Delgado", "Tran", "Okafor", "Boone", "Garrity", "Lindqvist", "Maddox", "Pruitt",
        "Salazar", "Dawson", "Tillman", "Yazzie", "Kessler", "Ibarra", "Monroe", "Stroud", "Beckett", "Fontaine",
        "Ochoa", "Ramsey", "Sutter", "Nguyen", "Holloway", "Trujillo", "Barlow", "Jensen", "McCall", "Winslow",
    ]),
    (Faction::Meridian, [
        "Wang", "Li", "Zhang", "Liu", "Yang", "Huang", "Wu", "Zhou", "Xu", "Sun",
        "Ma", "Zhu", "Hu", "Guo", "He", "Gao", "Luo", "Zheng", "Liang", "Xie",
        "Song", "Tang", "Deng", "Feng", "Cao", "Peng", "Zeng", "Xiao", "Tian", "Dong",
        "Pan", "Yuan", "Jiang", "Cai", "Yu", "Du", "Ye", "Cheng", "Wei", "Su",
    ]),
    (Faction::Ashfall, [
        "Haddad", "Darwish", "Khalil", "Saleh", "Mansour", "Rashid", "Jaber", "Hamdan", "Qasim", "Zaydan",
        "Farouk", "Sabbagh", "Tariq", "Bakri", "Najjar", "Khoury", "Yasin", "Aziz", "Barakat", "Dabbagh",
        "Ghanem", "Jundi", "Karam", "Latif", "Masri", "Nouri", "Omari", "Qadri", "Rafiq", "Samara",
        "Shadid", "Taha", "Wahbi", "Younis", "Zaki", "Hakim", "Fares", "Atwan", "Basri", "Kanaan",
    ]),
    (Faction::Uk, [
        "Ashby", "Thorne", "Lowe", "Pemberton", "Hargreaves", "Whitlock", "Ellery", "Cartwright", "Fairfax", "Okoro",
        "Llewellyn", "Macrae", "Sutcliffe", "Bexley", "Holt", "Penrose", "Gallagher", "Drummond", "Wainwright", "Iqbal",
        "Shah", "Adeyemi", "Blackwood", "Cavendish", "Morrow", "Stirling", "Tennant", "Redfern", "Kerr", "Pryce",
        "Langley", "Ormond", "Barrow", "Chadwick", "Fenwick", "Quinn", "Swann", "Hobbs", "Alder", "Rowntree",
    ]),
    (Faction::Russia, [
        "Petrov", "Sokolov", "Morozov", "Lebedev", "Kozlov", "Novikov", "Pavlov", "Semyonov", "Golubev", "Vinogradov",
        "Bogdanov", "Vorobyov", "Fyodorov", "Mikhailov", "Belyaev", "Tarasov", "Belov", "Komarov", "Kiselyov", "Makarov",
        "Andreev", "Kovalyov", "Ilyin", "Gusev", "Titov", "Kuzmin", "Baranov", "Kulikov", "Alekseev", "Stepanov",
        "Yakovlev", "Sorokin", "Sergeev", "Romanov", "Zakharov", "Borisov", "Korolyov", "Ponomaryov", "Grigoryev", "Lazarev",
    ]),
    (Faction::Korea, [
        "Pak", "Choe", "Jong", "Jo", "Yun", "Jang", "Rim", "Sin", "So", "Kwon",
        "Hwang", "Ryu", "Hong", "Jon", "Ko", "Mun", "Son", "Pae", "Paek", "Ho",
        "Nam", "Sim", "Ro", "Ha", "Kwak", "Cha", "Ju", "Ku", "Min", "Om",
        "Pyon", "Chae", "Won", "Pang", "Kong", "Ham", "Ryom", "Tae", "Chu", "Kil",
    ]),
];

/// The nation a unit was made for, whoever drives it now.
fn nation(def: &str) -> Option<Faction> {
    let d = cat::cat().unit(def)?;
    // Some American robots are listed without a nation.
    d["f"].as_str().and_then(Faction::from_key).or_else(|| def.starts_with("c_").then_some(Faction::Coalition))
}

/// The name of unit `id`, a `def`. Agents recruited from the towns could
/// come from anywhere.
pub fn callsign(id: u32, def: &str) -> &'static str {
    let roll = id.wrapping_mul(2_654_435_761) as usize;
    let list = nation(def).and_then(|f| NAMES.iter().find(|n| n.0 == f)).unwrap_or(&NAMES[roll / 40 % NAMES.len()]);
    list.1[roll % list.1.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_nation_has_its_own_names() {
        let all: Vec<&str> = NAMES.iter().flat_map(|n| n.1).collect();
        assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), all.len(), "a name is on two lists");
        for f in cat::PLAYABLE {
            assert!(NAMES.iter().any(|n| n.0 == f), "{f:?} has no names");
        }
        // No veteran is mistaken for a general.
        for f in cat::PLAYABLE {
            for g in faultline_core::Game::generals_of(f) {
                let name = cat::general(&g).map_or("", |g| cat::s(g, "name"));
                assert!(!name.split_whitespace().any(|w| all.contains(&w)), "{name}");
            }
        }
    }

    #[test]
    fn a_unit_is_named_by_the_nation_that_made_it() {
        let units = cat::cat().raw()["units"].as_object().unwrap();
        for (id, d) in units {
            let Some(f) = d["f"].as_str().and_then(Faction::from_key) else { continue };
            let list = &NAMES.iter().find(|n| n.0 == f).unwrap().1;
            assert!((0..200).all(|n| list.contains(&callsign(n, id))), "{id}");
        }
        assert_eq!(callsign(7, "c_abrams"), callsign(7, "c_abrams"));
    }
}
