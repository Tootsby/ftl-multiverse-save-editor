use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VanillaAchEntry {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Difficulty")]
    pub difficulty: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VanillaShipUnlock {
    #[serde(rename = "UnlockedA")]
    pub unlocked_a: i32,
    #[serde(rename = "UnlockedC")]
    pub unlocked_c: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileStats {
    #[serde(rename = "MostShipsDefeated")]
    pub most_ships_defeated: i32,
    #[serde(rename = "TotalShipsDefeated")]
    pub total_ships_defeated: i32,
    #[serde(rename = "MostBeaconsExplored")]
    pub most_beacons_explored: i32,
    #[serde(rename = "TotalBeaconsExplored")]
    pub total_beacons_explored: i32,
    #[serde(rename = "MostScrapCollected")]
    pub most_scrap_collected: i32,
    #[serde(rename = "TotalScrapCollected")]
    pub total_scrap_collected: i32,
    #[serde(rename = "MostCrewHired")]
    pub most_crew_hired: i32,
    #[serde(rename = "TotalCrewHired")]
    pub total_crew_hired: i32,
    #[serde(rename = "TotalGamesPlayed")]
    pub total_games_played: i32,
    #[serde(rename = "TotalVictories")]
    pub total_victories: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CrewRecordEntry {
    #[serde(rename = "Value")]
    pub value: i32,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Race")]
    pub race: String,
    #[serde(rename = "Male")]
    pub male: i32,
}

impl Default for CrewRecordEntry {
    fn default() -> Self {
        Self {
            value: 0,
            name: String::new(),
            race: String::new(),
            male: 1,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TopScoreData {
    #[serde(rename = "ShipName")]
    pub ship_name: String,
    #[serde(rename = "ShipBlueprint")]
    pub ship_blueprint: String,
    #[serde(rename = "Score")]
    pub score: i32,
    #[serde(rename = "Sector")]
    pub sector: i32,
    #[serde(rename = "Victory")]
    pub victory: i32,
    #[serde(rename = "Difficulty")]
    pub difficulty: i32,
    #[serde(rename = "AdvEdition")]
    pub adv_edition: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShipScoreEntry {
    #[serde(rename = "ShipId")]
    pub ship_id: String,
    #[serde(rename = "Scores")]
    pub scores: Vec<TopScoreData>,
}

#[derive(Debug, Clone)]
pub struct HsProfile {
    pub file_version: i32,
    pub newbie: i32,
    pub vanilla_achievements: Vec<VanillaAchEntry>,
    pub unlocked_ships: Vec<String>,
    pub ship_quests: IndexMap<String, i32>,
    pub ship_victories: IndexMap<String, i32>,
    pub type_victories: IndexMap<String, IndexMap<String, i32>>,
    pub custom_achievements: IndexMap<String, i32>,
    pub ship_scores: Vec<ShipScoreEntry>,
    pub meta_variables: IndexMap<String, i32>,

    pub tail_parsed: bool,
    pub vanilla_ship_unlocks: Vec<VanillaShipUnlock>,
    pub top_scores: Vec<TopScoreData>,
    pub ship_best_scores: Vec<TopScoreData>,
    pub stats: ProfileStats,
    pub crew_records: Vec<CrewRecordEntry>,
    pub vanilla_layout_b_unlocks: Vec<i32>,
    pub vanilla_tail_bytes: Vec<u8>,
}

impl Default for HsProfile {
    fn default() -> Self {
        let mut type_victories = IndexMap::new();
        for k in ["nexus", "true", "chaos", "peace", "flagship", "slug"] {
            type_victories.insert(k.to_string(), IndexMap::new());
        }
        Self {
            file_version: 9,
            newbie: 2,
            vanilla_achievements: Vec::new(),
            unlocked_ships: Vec::new(),
            ship_quests: IndexMap::new(),
            ship_victories: IndexMap::new(),
            type_victories,
            custom_achievements: IndexMap::new(),
            ship_scores: Vec::new(),
            meta_variables: IndexMap::new(),
            tail_parsed: true,
            vanilla_ship_unlocks: (0..12)
                .map(|i| VanillaShipUnlock {
                    unlocked_a: if i == 0 { 1 } else { 0 },
                    unlocked_c: 0,
                })
                .collect(),
            top_scores: Vec::new(),
            ship_best_scores: Vec::new(),
            stats: ProfileStats::default(),
            crew_records: (0..5).map(|_| CrewRecordEntry::default()).collect(),
            vanilla_layout_b_unlocks: vec![0; 12],
            vanilla_tail_bytes: Vec::new(),
        }
    }
}

pub(crate) struct BinReader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> BinReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    pub fn read_i32(&mut self) -> io::Result<i32> {
        if self.pos + 4 > self.data.len() {
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                format!("Unexpected EOF reading i32 at offset {}", self.pos),
            ));
        }
        let bytes: [u8; 4] = self.data[self.pos..self.pos + 4].try_into().unwrap();
        self.pos += 4;
        Ok(i32::from_le_bytes(bytes))
    }

    pub fn read_string(&mut self) -> io::Result<String> {
        let len_i32 = self.read_i32()?;
        if len_i32 < 0 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Negative string length {} at offset {}", len_i32, self.pos - 4),
            ));
        }
        let len = len_i32 as usize;
        if self.pos + len > self.data.len() {
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                format!(
                    "String length {} exceeds buffer at offset {}",
                    len,
                    self.pos - 4
                ),
            ));
        }
        let slice = &self.data[self.pos..self.pos + len];
        self.pos += len;
        String::from_utf8(slice.to_vec()).map_err(|e| {
            io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid UTF-8 string near offset {}: {}", self.pos - len, e),
            )
        })
    }
}

pub(crate) struct BinWriter {
    pub buf: Vec<u8>,
}

impl BinWriter {
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    pub fn write_i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_string(&mut self, s: &str) {
        let b = s.as_bytes();
        self.write_i32(b.len() as i32);
        self.buf.extend_from_slice(b);
    }

    pub fn write_bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
    }
}

impl HsProfile {
    pub fn load<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let data = fs::read(path)?;
        Self::from_bytes(&data)
    }

    pub fn from_bytes(data: &[u8]) -> io::Result<Self> {
        let mut r = BinReader::new(data);
        let file_version = r.read_i32()?;
        let newbie = r.read_i32()?;

        let n_vanilla_ach = r.read_i32()?;
        if !(0..=10_000).contains(&n_vanilla_ach) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid vanilla achievement count: {}", n_vanilla_ach),
            ));
        }
        let mut vanilla_achievements = Vec::with_capacity(n_vanilla_ach as usize);
        for _ in 0..n_vanilla_ach {
            let id = r.read_string()?;
            let difficulty = r.read_i32()?;
            vanilla_achievements.push(VanillaAchEntry { id, difficulty });
        }

        let n_unlocked = r.read_i32()?;
        if !(0..=50_000).contains(&n_unlocked) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid unlocked ship count: {}", n_unlocked),
            ));
        }
        let mut unlocked_ships = Vec::with_capacity(n_unlocked as usize);
        for _ in 0..n_unlocked {
            unlocked_ships.push(r.read_string()?);
        }

        let n_quests = r.read_i32()?;
        if !(0..=50_000).contains(&n_quests) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid ship quest count: {}", n_quests),
            ));
        }
        let mut ship_quests = IndexMap::with_capacity(n_quests as usize);
        for _ in 0..n_quests {
            let k = r.read_string()?;
            let v = r.read_i32()?;
            ship_quests.insert(k, v);
        }

        let n_vict = r.read_i32()?;
        if !(0..=50_000).contains(&n_vict) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid ship victory count: {}", n_vict),
            ));
        }
        let mut ship_victories = IndexMap::with_capacity(n_vict as usize);
        for _ in 0..n_vict {
            let k = r.read_string()?;
            let v = r.read_i32()?;
            ship_victories.insert(k, v);
        }

        let n_type_vict = r.read_i32()?;
        if !(0..=1_000).contains(&n_type_vict) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid type victory count: {}", n_type_vict),
            ));
        }
        let mut type_victories = IndexMap::with_capacity(n_type_vict as usize);
        for _ in 0..n_type_vict {
            let v_type = r.read_string()?;
            let sub_count = r.read_i32()?;
            if !(0..=50_000).contains(&sub_count) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid sub victory count: {}", sub_count),
                ));
            }
            let mut sub_map = IndexMap::with_capacity(sub_count as usize);
            for _ in 0..sub_count {
                let s = r.read_string()?;
                let d = r.read_i32()?;
                sub_map.insert(s, d);
            }
            type_victories.insert(v_type, sub_map);
        }

        let n_custom_ach = r.read_i32()?;
        if !(0..=50_000).contains(&n_custom_ach) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid custom achievement count: {}", n_custom_ach),
            ));
        }
        let mut custom_achievements = IndexMap::with_capacity(n_custom_ach as usize);
        for _ in 0..n_custom_ach {
            let k = r.read_string()?;
            let v = r.read_i32()?;
            custom_achievements.insert(k, v);
        }

        // CustomScoreKeeper::LoadShipScores -> Sector precedes Score!
        let n_scores = r.read_i32()?;
        if !(0..=50_000).contains(&n_scores) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid ship scores count: {}", n_scores),
            ));
        }
        let mut ship_scores = Vec::with_capacity(n_scores as usize);
        for _ in 0..n_scores {
            let ship_id = r.read_string()?;
            let sc = r.read_i32()?;
            if !(0..=10_000).contains(&sc) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid inner score count: {}", sc),
                ));
            }
            let mut scores = Vec::with_capacity(sc as usize);
            for _ in 0..sc {
                let ship_name = r.read_string()?;
                let ship_blueprint = r.read_string()?;
                let sector = r.read_i32()?;
                let score = r.read_i32()?;
                let victory = r.read_i32()?;
                let difficulty = r.read_i32()?;
                let adv_edition = r.read_i32()?;
                scores.push(TopScoreData {
                    ship_name,
                    ship_blueprint,
                    score,
                    sector,
                    victory,
                    difficulty,
                    adv_edition,
                });
            }
            ship_scores.push(ShipScoreEntry { ship_id, scores });
        }

        let n_meta = r.read_i32()?;
        if !(0..=100_000).contains(&n_meta) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid meta variable count: {}", n_meta),
            ));
        }
        let mut meta_variables = IndexMap::with_capacity(n_meta as usize);
        for _ in 0..n_meta {
            let k = r.read_string()?;
            let v = r.read_i32()?;
            meta_variables.insert(k, v);
        }

        let tail_start = r.pos;
        let mut prof = Self {
            file_version,
            newbie,
            vanilla_achievements,
            unlocked_ships,
            ship_quests,
            ship_victories,
            type_victories,
            custom_achievements,
            ship_scores,
            meta_variables,
            tail_parsed: false,
            vanilla_ship_unlocks: Vec::new(),
            top_scores: Vec::new(),
            ship_best_scores: Vec::new(),
            stats: ProfileStats::default(),
            crew_records: Vec::new(),
            vanilla_layout_b_unlocks: Vec::new(),
            vanilla_tail_bytes: Vec::new(),
        };

        // Attempt to parse the standard 272-byte ScoreKeeper tail
        let tail_res: io::Result<()> = (|| {
            for _ in 0..12 {
                let unlocked_a = r.read_i32()?;
                let unlocked_c = if file_version == 9 { r.read_i32()? } else { 0 };
                prof.vanilla_ship_unlocks.push(VanillaShipUnlock {
                    unlocked_a,
                    unlocked_c,
                });
            }

            let read_vanilla_scores = |r: &mut BinReader<'_>| -> io::Result<Vec<TopScoreData>> {
                let cnt = r.read_i32()?;
                if !(0..=500).contains(&cnt) {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("Invalid vanilla score list count: {}", cnt),
                    ));
                }
                let mut list = Vec::with_capacity(cnt as usize);
                for _ in 0..cnt {
                    let ship_name = r.read_string()?;
                    let ship_blueprint = r.read_string()?;
                    // Vanilla ScoreKeeper -> Score precedes Sector!
                    let score = r.read_i32()?;
                    let sector = r.read_i32()?;
                    let victory = r.read_i32()?;
                    let difficulty = r.read_i32()?;
                    let adv_edition = if file_version == 9 { r.read_i32()? } else { 0 };
                    list.push(TopScoreData {
                        ship_name,
                        ship_blueprint,
                        score,
                        sector,
                        victory,
                        difficulty,
                        adv_edition,
                    });
                }
                Ok(list)
            };

            prof.top_scores = read_vanilla_scores(&mut r)?;
            prof.ship_best_scores = read_vanilla_scores(&mut r)?;

            prof.stats = ProfileStats {
                most_ships_defeated: r.read_i32()?,
                total_ships_defeated: r.read_i32()?,
                most_beacons_explored: r.read_i32()?,
                total_beacons_explored: r.read_i32()?,
                most_scrap_collected: r.read_i32()?,
                total_scrap_collected: r.read_i32()?,
                most_crew_hired: r.read_i32()?,
                total_crew_hired: r.read_i32()?,
                total_games_played: r.read_i32()?,
                total_victories: r.read_i32()?,
            };

            for _ in 0..5 {
                let value = r.read_i32()?;
                let name = r.read_string()?;
                let race = r.read_string()?;
                let male = r.read_i32()?;
                prof.crew_records.push(CrewRecordEntry {
                    value,
                    name,
                    race,
                    male,
                });
            }

            if r.remaining() >= 48 {
                for _ in 0..12 {
                    prof.vanilla_layout_b_unlocks.push(r.read_i32()?);
                }
            }

            prof.vanilla_tail_bytes = data[r.pos..].to_vec();
            prof.tail_parsed = true;
            Ok(())
        })();

        if tail_res.is_err() {
            prof.tail_parsed = false;
            prof.vanilla_ship_unlocks.clear();
            prof.top_scores.clear();
            prof.ship_best_scores.clear();
            prof.stats = ProfileStats::default();
            prof.crew_records.clear();
            prof.vanilla_layout_b_unlocks.clear();
            prof.vanilla_tail_bytes = data[tail_start..].to_vec();
        }

        Ok(prof)
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut w = BinWriter::with_capacity(4096);
        w.write_i32(self.file_version);
        w.write_i32(self.newbie);

        w.write_i32(self.vanilla_achievements.len() as i32);
        for va in &self.vanilla_achievements {
            w.write_string(&va.id);
            w.write_i32(va.difficulty);
        }

        w.write_i32(self.unlocked_ships.len() as i32);
        for s in &self.unlocked_ships {
            w.write_string(s);
        }

        w.write_i32(self.ship_quests.len() as i32);
        for (k, v) in &self.ship_quests {
            w.write_string(k);
            w.write_i32(*v);
        }

        w.write_i32(self.ship_victories.len() as i32);
        for (k, v) in &self.ship_victories {
            w.write_string(k);
            w.write_i32(*v);
        }

        w.write_i32(self.type_victories.len() as i32);
        for (k, sub) in &self.type_victories {
            w.write_string(k);
            w.write_i32(sub.len() as i32);
            for (sk, sv) in sub {
                w.write_string(sk);
                w.write_i32(*sv);
            }
        }

        w.write_i32(self.custom_achievements.len() as i32);
        for (k, v) in &self.custom_achievements {
            w.write_string(k);
            w.write_i32(*v);
        }

        // CustomScoreKeeper::SaveShipScores -> Sector precedes Score!
        w.write_i32(self.ship_scores.len() as i32);
        for entry in &self.ship_scores {
            w.write_string(&entry.ship_id);
            w.write_i32(entry.scores.len() as i32);
            for ts in &entry.scores {
                w.write_string(&ts.ship_name);
                w.write_string(&ts.ship_blueprint);
                w.write_i32(ts.sector);
                w.write_i32(ts.score);
                w.write_i32(ts.victory);
                w.write_i32(ts.difficulty);
                w.write_i32(ts.adv_edition);
            }
        }

        w.write_i32(self.meta_variables.len() as i32);
        for (k, v) in &self.meta_variables {
            w.write_string(k);
            w.write_i32(*v);
        }

        if self.tail_parsed {
            for vsu in &self.vanilla_ship_unlocks {
                w.write_i32(vsu.unlocked_a);
                if self.file_version == 9 {
                    w.write_i32(vsu.unlocked_c);
                }
            }

            let write_vanilla_scores = |w: &mut BinWriter, list: &[TopScoreData]| {
                w.write_i32(list.len() as i32);
                for ts in list {
                    w.write_string(&ts.ship_name);
                    w.write_string(&ts.ship_blueprint);
                    // Vanilla ScoreKeeper -> Score precedes Sector!
                    w.write_i32(ts.score);
                    w.write_i32(ts.sector);
                    w.write_i32(ts.victory);
                    w.write_i32(ts.difficulty);
                    if self.file_version == 9 {
                        w.write_i32(ts.adv_edition);
                    }
                }
            };

            write_vanilla_scores(&mut w, &self.top_scores);
            write_vanilla_scores(&mut w, &self.ship_best_scores);

            w.write_i32(self.stats.most_ships_defeated);
            w.write_i32(self.stats.total_ships_defeated);
            w.write_i32(self.stats.most_beacons_explored);
            w.write_i32(self.stats.total_beacons_explored);
            w.write_i32(self.stats.most_scrap_collected);
            w.write_i32(self.stats.total_scrap_collected);
            w.write_i32(self.stats.most_crew_hired);
            w.write_i32(self.stats.total_crew_hired);
            w.write_i32(self.stats.total_games_played);
            w.write_i32(self.stats.total_victories);

            for i in 0..5 {
                let cr = self
                    .crew_records
                    .get(i)
                    .cloned()
                    .unwrap_or_default();
                w.write_i32(cr.value);
                w.write_string(&cr.name);
                w.write_string(&cr.race);
                w.write_i32(cr.male);
            }

            for lb in &self.vanilla_layout_b_unlocks {
                w.write_i32(*lb);
            }
        }

        if !self.vanilla_tail_bytes.is_empty() {
            w.write_bytes(&self.vanilla_tail_bytes);
        }

        w.buf
    }

    pub fn strip_bogus_achievement_keys(&mut self) {
        for key in ["nexus", "true", "chaos", "peace", "flagship", "slug"] {
            self.custom_achievements.shift_remove(key);
        }
    }

    pub fn ensure_canonical_type_victories(&mut self) {
        for key in ["nexus", "true", "chaos", "peace", "flagship", "slug"] {
            self.type_victories
                .entry(key.to_string())
                .or_insert_with(IndexMap::new);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_profile_binary_roundtrip() {
        // Synthetic profile round-trip (always runs in CI / fresh checkouts)
        let mut prof = HsProfile::default();
        prof.unlocked_ships.push("PLAYER_SHIP_MVKESTREL".to_string());
        prof.unlocked_ships.push("PLAYER_SHIP_MVKESTREL_2".to_string());
        prof.ship_quests.insert("PLAYER_SHIP_MVKESTREL".to_string(), 2);
        prof.ship_victories.insert("PLAYER_SHIP_MVKESTREL".to_string(), 2);
        prof.meta_variables.insert("prof_judges_met".to_string(), 1);
        prof.stats.total_victories = 4;
        prof.stats.total_scrap_collected = 12345;
        let bytes = prof.serialize();
        let parsed = HsProfile::from_bytes(&bytes).expect("parse serialized profile");
        assert!(parsed.tail_parsed);
        assert_eq!(parsed.unlocked_ships, prof.unlocked_ships);
        assert_eq!(parsed.stats.total_victories, 4);
        assert_eq!(parsed.stats.total_scrap_collected, 12345);
        assert_eq!(bytes, parsed.serialize(), "Profile roundtrip must be byte-identical");

        // Optional real-save byte-exact check when FTL_REF_SAVES_DIR is provided
        if let Ok(dir) = std::env::var("FTL_REF_SAVES_DIR") {
            let ref_path = PathBuf::from(dir).join("hs_mv_prof.sav");
            if ref_path.exists() {
                let orig = fs::read(&ref_path).expect("read ref hs_mv_prof.sav");
                let real_prof = HsProfile::from_bytes(&orig).expect("parse ref hs_mv_prof.sav");
                assert!(real_prof.tail_parsed);
                assert_eq!(orig, real_prof.serialize());
            }
        }
    }
}
