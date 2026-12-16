//! Portable career progression primitives mirrored from `src/career.js`.

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Career {
    pub xp: u64,
    pub played: u32,
    pub wins: u32,
    pub losses: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub medals: std::collections::BTreeMap<String, u32>,
    pub totals: std::collections::BTreeMap<String, u32>,
    pub best_score: u32,
    pub best_kills: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchAward {
    pub xp: u64,
    pub level_before: u32,
    pub level_after: u32,
    pub grade: char,
}

pub fn xp_for_level(level: u32) -> u64 {
    300 * u64::from(level) * u64::from(level.saturating_sub(1))
}
pub fn level_for_xp(xp: u64) -> u32 {
    let mut lo = 1;
    let mut hi = 2;
    while xp_for_level(hi) <= xp && hi < 1_000_000 {
        hi *= 2;
    }
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if xp_for_level(mid) <= xp {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}
pub fn title_for_level(level: u32) -> &'static str {
    [
        (40, "General of the Army"),
        (32, "General"),
        (27, "Major General"),
        (23, "Brigadier"),
        (19, "Colonel"),
        (16, "Lieutenant Colonel"),
        (13, "Major"),
        (10, "Captain"),
        (8, "Lieutenant"),
        (6, "Staff Sergeant"),
        (4, "Sergeant"),
        (3, "Corporal"),
        (2, "Private"),
        (1, "Recruit"),
    ]
    .into_iter()
    .find(|(l, _)| level >= *l)
    .unwrap()
    .1
}
pub fn finish_match(
    career: &mut Career,
    win: bool,
    quit: bool,
    score: u32,
    minutes: f64,
    dealt: u32,
    lost: u32,
    enemy_difficulty: u8,
    medals: &[String],
) -> MatchAward {
    let before = level_for_xp(career.xp);
    let per_minute = f64::from(score) / minutes.max(4.0);
    let kd = f64::from(dealt + 1) / f64::from(lost + 1);
    let points = (if win { 40.0 } else { 0.0 })
        + (35.0_f64).min(per_minute / 30.0)
        + (25.0_f64).min(kd * 10.0);
    let grade = if points >= 85.0 {
        'S'
    } else if points >= 70.0 {
        'A'
    } else if points >= 55.0 {
        'B'
    } else if points >= 40.0 {
        'C'
    } else {
        'D'
    };
    let multiplier: f64 = [0.6_f64, 1.0, 1.4, 1.8][usize::from(enemy_difficulty.min(3))];
    let earned = (f64::from(score) * 0.4).round() as u64
        + if win {
            (800.0 * multiplier).round() as u64
        } else {
            0
        }
        + if quit { 0 } else { 150 }
        + medals.len() as u64 * 100;
    career.xp = career.xp.saturating_add(earned);
    career.played += 1;
    if win {
        career.wins += 1;
        career.streak += 1;
        career.best_streak = career.best_streak.max(career.streak);
    } else {
        career.losses += 1;
        career.streak = 0;
    }
    for medal in medals {
        *career.medals.entry(medal.clone()).or_default() += 1;
    }
    career.best_score = career.best_score.max(score);
    career.best_kills = career.best_kills.max(dealt);
    MatchAward {
        xp: earned,
        level_before: before,
        level_after: level_for_xp(career.xp),
        grade,
    }
}
