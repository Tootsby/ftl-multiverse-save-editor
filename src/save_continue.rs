use crate::save_profile::{BinReader, BinWriter};
use indexmap::IndexMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct StartingCrewPair {
    pub race: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ContinueCrewMember {
    pub name: String,
    pub race: String,
    pub enemy_boarding_drone: i32,
    pub health: i32,
    pub sprite_x: i32,
    pub sprite_y: i32,
    pub room_id: i32,
    pub room_square: i32,
    pub player_controlled: i32,
    pub clone_ready: i32,
    pub death_order: i32,
    pub sprite_tint_indices: Vec<i32>,
    pub mind_controlled: i32,
    pub saved_room_square: i32,
    pub saved_room_id: i32,

    pub pilot_skill: i32,
    pub engine_skill: i32,
    pub shield_skill: i32,
    pub weapon_skill: i32,
    pub repair_skill: i32,
    pub combat_skill: i32,
    pub male: i32,

    pub repairs: i32,
    pub combat_kills: i32,
    pub piloted_evasions: i32,
    pub jumps_survived: i32,
    pub skill_masteries_earned: i32,

    // Hyperspace CrewMember_Extend prefix (floats stored as i32 * 1000)
    pub hs_self_id: i32,
    pub hs_health_curr: i32,
    pub hs_health_max: i32,
    pub hs_middle_raw_bytes: Vec<u8>,

    // Vanilla CrewMember::SaveState (super(file))
    pub stun_ticks: i32,
    pub health_boost: i32,
    pub clonebay_priority: i32,
    pub damage_boost: i32,
    pub unknown_lambda: i32,
    pub universal_death_count: i32,
    pub mastery_bools: Vec<i32>,
    pub vanilla_tail_raw_bytes: Vec<u8>,
}

impl ContinueCrewMember {
    pub fn max_health_display(&self) -> i32 {
        if self.hs_health_max > 0 {
            (self.hs_health_max / 1000).max(1)
        } else {
            100
        }
    }

    pub fn set_health_synced(&mut self, hp: i32) {
        let clamped = hp.max(1);
        self.health = clamped;
        self.hs_health_curr = clamped * 1000;
        if clamped * 1000 > self.hs_health_max {
            self.hs_health_max = clamped * 1000;
        }
    }

    pub fn sync_mastery_bools(&mut self) {
        if self.mastery_bools.len() < 12 {
            self.mastery_bools.resize(12, 0);
        }
        self.mastery_bools[0] = i32::from(self.pilot_skill >= 15);
        self.mastery_bools[1] = i32::from(self.pilot_skill >= 30);
        self.mastery_bools[2] = i32::from(self.engine_skill >= 15);
        self.mastery_bools[3] = i32::from(self.engine_skill >= 30);
        self.mastery_bools[4] = i32::from(self.shield_skill >= 55);
        self.mastery_bools[5] = i32::from(self.shield_skill >= 110);
        self.mastery_bools[6] = i32::from(self.weapon_skill >= 65);
        self.mastery_bools[7] = i32::from(self.weapon_skill >= 130);
        self.mastery_bools[8] = i32::from(self.repair_skill >= 18);
        self.mastery_bools[9] = i32::from(self.repair_skill >= 36);
        self.mastery_bools[10] = i32::from(self.combat_skill >= 8);
        self.mastery_bools[11] = i32::from(self.combat_skill >= 16);
    }

    pub fn max_all_skills(&mut self) {
        self.pilot_skill = 30;
        self.engine_skill = 30;
        self.shield_skill = 110;
        self.weapon_skill = 130;
        self.repair_skill = 36;
        self.combat_skill = 16;
        self.sync_mastery_bools();
    }
}

#[derive(Debug, Clone)]
pub struct ContinueSave {
    pub file_format: i32,
    pub random_native: i32,
    pub dlc_enabled: i32,
    pub difficulty: i32,
    pub total_ships_defeated: i32,
    pub total_beacons_explored: i32,
    pub total_scrap_collected: i32,
    pub total_crew_hired: i32,
    pub player_ship_name: String,
    pub player_ship_blueprint_id: String,
    pub sector_number: i32,
    pub unknown_beta: i32,
    pub state_vars: IndexMap<String, i32>,

    pub custom_ship_id: i32,
    pub custom_ship_variant: i32,
    pub ship_blueprint_id_2: String,
    pub ship_name_2: String,
    pub ship_gfx_base_name: String,
    pub starting_crew: Vec<StartingCrewPair>,
    pub ship_pre_hull_ints: Vec<i32>,

    pub hull_amt: i32,
    pub fuel_amt: i32,
    pub drone_parts_amt: i32,
    pub missiles_amt: i32,
    pub scrap_amt: i32,
    pub crew: Vec<ContinueCrewMember>,
    pub reserve_power_capacity: i32,
    pub tail_bytes: Vec<u8>,
}

impl ContinueSave {
    pub fn load<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let data = fs::read(path)?;
        Self::from_bytes(&data)
    }

    pub fn from_bytes(data: &[u8]) -> io::Result<Self> {
        let mut r = BinReader::new(data);
        let file_format = r.read_i32()?;
        if file_format != 11 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Unsupported continue.sav file format: {} (expected 11)", file_format),
            ));
        }

        let random_native = r.read_i32()?;
        let dlc_enabled = r.read_i32()?;
        let difficulty = r.read_i32()?;
        let total_ships_defeated = r.read_i32()?;
        let total_beacons_explored = r.read_i32()?;
        let total_scrap_collected = r.read_i32()?;
        let total_crew_hired = r.read_i32()?;
        let player_ship_name = r.read_string()?;
        let player_ship_blueprint_id = r.read_string()?;
        let sector_number = r.read_i32()?;
        let unknown_beta = r.read_i32()?;

        let n_vars = r.read_i32()?;
        if !(0..=100_000).contains(&n_vars) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid state var count: {}", n_vars),
            ));
        }
        let mut state_vars = IndexMap::with_capacity(n_vars as usize);
        for _ in 0..n_vars {
            let k = r.read_string()?;
            let v = r.read_i32()?;
            state_vars.insert(k, v);
        }

        let custom_ship_id = r.read_i32()?;
        let custom_ship_variant = r.read_i32()?;
        let ship_blueprint_id_2 = r.read_string()?;
        let ship_name_2 = r.read_string()?;
        let ship_gfx_base_name = r.read_string()?;

        let n_start_crew = r.read_i32()?;
        if !(0..=200).contains(&n_start_crew) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid starting crew count: {}", n_start_crew),
            ));
        }
        let mut starting_crew = Vec::with_capacity(n_start_crew as usize);
        for _ in 0..n_start_crew {
            let race = r.read_string()?;
            let name = r.read_string()?;
            starting_crew.push(StartingCrewPair { race, name });
        }

        let mut ship_pre_hull_ints = Vec::with_capacity(4);
        for _ in 0..4 {
            ship_pre_hull_ints.push(r.read_i32()?);
        }

        let hull_amt = r.read_i32()?;
        let fuel_amt = r.read_i32()?;
        let drone_parts_amt = r.read_i32()?;
        let missiles_amt = r.read_i32()?;
        let scrap_amt = r.read_i32()?;

        let crew_count = r.read_i32()?;
        if !(0..=150).contains(&crew_count) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid crew count: {}", crew_count),
            ));
        }
        let mut crew = Vec::with_capacity(crew_count as usize);
        for _ in 0..crew_count {
            let name = r.read_string()?;
            let race = r.read_string()?;
            let enemy_boarding_drone = r.read_i32()?;
            let health = r.read_i32()?;
            let sprite_x = r.read_i32()?;
            let sprite_y = r.read_i32()?;
            let room_id = r.read_i32()?;
            let room_square = r.read_i32()?;
            let player_controlled = r.read_i32()?;
            let clone_ready = r.read_i32()?;
            let death_order = r.read_i32()?;

            let tint_count = r.read_i32()?;
            if !(0..=64).contains(&tint_count) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid crew tint count: {}", tint_count),
                ));
            }
            let mut sprite_tint_indices = Vec::with_capacity(tint_count as usize);
            for _ in 0..tint_count {
                sprite_tint_indices.push(r.read_i32()?);
            }
            let mind_controlled = r.read_i32()?;
            let saved_room_square = r.read_i32()?;
            let saved_room_id = r.read_i32()?;

            let pilot_skill = r.read_i32()?;
            let engine_skill = r.read_i32()?;
            let shield_skill = r.read_i32()?;
            let weapon_skill = r.read_i32()?;
            let repair_skill = r.read_i32()?;
            let combat_skill = r.read_i32()?;
            let male = r.read_i32()?;

            let repairs = r.read_i32()?;
            let combat_kills = r.read_i32()?;
            let piloted_evasions = r.read_i32()?;
            let jumps_survived = r.read_i32()?;
            let skill_masteries_earned = r.read_i32()?;

            let hs_self_id = r.read_i32()?;
            let hs_health_curr = r.read_i32()?;
            let hs_health_max = r.read_i32()?;

            let hs_mid_start = r.pos;
            r.read_i32()?; // noSlot
            r.read_i32()?;
            r.read_i32()?; // passiveHealTimer
            r.read_i32()?;
            r.read_i32()?; // deathTimer
            let n_pow = r.read_i32()?;
            if !(0..=100).contains(&n_pow) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid crew power count: {}", n_pow),
                ));
            }
            for _ in 0..n_pow {
                for _ in 0..15 {
                    r.read_i32()?;
                }
                for _ in 0..3 {
                    let an = r.read_string()?;
                    if !an.is_empty() {
                        for _ in 0..7 {
                            r.read_i32()?;
                        }
                    }
                }
                let n_ex = r.read_i32()?;
                if !(0..=100).contains(&n_ex) {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("Invalid extra anim count: {}", n_ex),
                    ));
                }
                for _ in 0..n_ex {
                    r.read_string()?;
                    for _ in 0..7 {
                        r.read_i32()?;
                    }
                }
                for _ in 0..4 {
                    r.read_i32()?;
                }
            }

            let n_res = r.read_i32()?;
            if !(0..=100).contains(&n_res) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid crew resource count: {}", n_res),
                ));
            }
            for _ in 0..n_res {
                for _ in 0..7 {
                    r.read_i32()?;
                }
            }
            r.read_string()?; // originalColorRace
            r.read_string()?; // originalRace
            for _ in 0..4 {
                r.read_i32()?; // customTele
            }
            let n_boost = r.read_i32()?;
            if !(0..=500).contains(&n_boost) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Invalid stat boost count: {}", n_boost),
                ));
            }
            for _ in 0..(n_boost * 6) {
                r.read_i32()?;
            }
            let hs_middle_raw_bytes = data[hs_mid_start..r.pos].to_vec();

            // Vanilla CrewMember::SaveState
            let stun_ticks = r.read_i32()?;
            let health_boost = r.read_i32()?;
            let clonebay_priority = r.read_i32()?;
            let damage_boost = r.read_i32()?;
            let unknown_lambda = r.read_i32()?;
            let universal_death_count = r.read_i32()?;
            let mut mastery_bools = Vec::with_capacity(12);
            for _ in 0..12 {
                mastery_bools.push(r.read_i32()?);
            }

            let van_tail_start = r.pos;
            r.read_i32()?; // unknownNu
            for _ in 0..7 {
                r.read_i32()?; // teleportAnim
            }
            r.read_i32()?; // unknownPhi
            if race == "crystal" {
                r.read_i32()?;
                r.read_i32()?;
                r.read_i32()?;
            }
            let vanilla_tail_raw_bytes = data[van_tail_start..r.pos].to_vec();

            crew.push(ContinueCrewMember {
                name,
                race,
                enemy_boarding_drone,
                health,
                sprite_x,
                sprite_y,
                room_id,
                room_square,
                player_controlled,
                clone_ready,
                death_order,
                sprite_tint_indices,
                mind_controlled,
                saved_room_square,
                saved_room_id,
                pilot_skill,
                engine_skill,
                shield_skill,
                weapon_skill,
                repair_skill,
                combat_skill,
                male,
                repairs,
                combat_kills,
                piloted_evasions,
                jumps_survived,
                skill_masteries_earned,
                hs_self_id,
                hs_health_curr,
                hs_health_max,
                hs_middle_raw_bytes,
                stun_ticks,
                health_boost,
                clonebay_priority,
                damage_boost,
                unknown_lambda,
                universal_death_count,
                mastery_bools,
                vanilla_tail_raw_bytes,
            });
        }

        let reserve_power_capacity = r.read_i32()?;
        let tail_bytes = data[r.pos..].to_vec();

        Ok(Self {
            file_format,
            random_native,
            dlc_enabled,
            difficulty,
            total_ships_defeated,
            total_beacons_explored,
            total_scrap_collected,
            total_crew_hired,
            player_ship_name,
            player_ship_blueprint_id,
            sector_number,
            unknown_beta,
            state_vars,
            custom_ship_id,
            custom_ship_variant,
            ship_blueprint_id_2,
            ship_name_2,
            ship_gfx_base_name,
            starting_crew,
            ship_pre_hull_ints,
            hull_amt,
            fuel_amt,
            drone_parts_amt,
            missiles_amt,
            scrap_amt,
            crew,
            reserve_power_capacity,
            tail_bytes,
        })
    }

    pub fn set_ship_name_synced(&mut self, name: String) {
        if !name.is_empty() {
            self.player_ship_name = name.clone();
            self.ship_name_2 = name;
        }
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut w = BinWriter::with_capacity(self.tail_bytes.len() + 4096);
        w.write_i32(self.file_format);
        w.write_i32(self.random_native);
        w.write_i32(self.dlc_enabled);
        w.write_i32(self.difficulty);
        w.write_i32(self.total_ships_defeated);
        w.write_i32(self.total_beacons_explored);
        w.write_i32(self.total_scrap_collected);
        w.write_i32(self.total_crew_hired);
        w.write_string(&self.player_ship_name);
        w.write_string(&self.player_ship_blueprint_id);
        w.write_i32(self.sector_number);
        w.write_i32(self.unknown_beta);

        w.write_i32(self.state_vars.len() as i32);
        for (k, v) in &self.state_vars {
            w.write_string(k);
            w.write_i32(*v);
        }

        w.write_i32(self.custom_ship_id);
        w.write_i32(self.custom_ship_variant);
        w.write_string(&self.ship_blueprint_id_2);
        w.write_string(&self.ship_name_2);
        w.write_string(&self.ship_gfx_base_name);

        w.write_i32(self.starting_crew.len() as i32);
        for sc in &self.starting_crew {
            w.write_string(&sc.race);
            w.write_string(&sc.name);
        }

        for ph in &self.ship_pre_hull_ints {
            w.write_i32(*ph);
        }

        w.write_i32(self.hull_amt);
        w.write_i32(self.fuel_amt);
        w.write_i32(self.drone_parts_amt);
        w.write_i32(self.missiles_amt);
        w.write_i32(self.scrap_amt);

        w.write_i32(self.crew.len() as i32);
        for cm in &self.crew {
            w.write_string(&cm.name);
            w.write_string(&cm.race);
            w.write_i32(cm.enemy_boarding_drone);
            w.write_i32(cm.health);
            w.write_i32(cm.sprite_x);
            w.write_i32(cm.sprite_y);
            w.write_i32(cm.room_id);
            w.write_i32(cm.room_square);
            w.write_i32(cm.player_controlled);
            w.write_i32(cm.clone_ready);
            w.write_i32(cm.death_order);
            w.write_i32(cm.sprite_tint_indices.len() as i32);
            for ti in &cm.sprite_tint_indices {
                w.write_i32(*ti);
            }
            w.write_i32(cm.mind_controlled);
            w.write_i32(cm.saved_room_square);
            w.write_i32(cm.saved_room_id);

            w.write_i32(cm.pilot_skill);
            w.write_i32(cm.engine_skill);
            w.write_i32(cm.shield_skill);
            w.write_i32(cm.weapon_skill);
            w.write_i32(cm.repair_skill);
            w.write_i32(cm.combat_skill);
            w.write_i32(cm.male);

            w.write_i32(cm.repairs);
            w.write_i32(cm.combat_kills);
            w.write_i32(cm.piloted_evasions);
            w.write_i32(cm.jumps_survived);
            w.write_i32(cm.skill_masteries_earned);

            w.write_i32(cm.hs_self_id);
            w.write_i32(cm.hs_health_curr);
            w.write_i32(cm.hs_health_max);
            w.write_bytes(&cm.hs_middle_raw_bytes);

            w.write_i32(cm.stun_ticks);
            w.write_i32(cm.health_boost);
            w.write_i32(cm.clonebay_priority);
            w.write_i32(cm.damage_boost);
            w.write_i32(cm.unknown_lambda);
            w.write_i32(cm.universal_death_count);
            for m in 0..12 {
                w.write_i32(cm.mastery_bools.get(m).copied().unwrap_or(0));
            }
            w.write_bytes(&cm.vanilla_tail_raw_bytes);
        }

        w.write_i32(self.reserve_power_capacity);
        if !self.tail_bytes.is_empty() {
            w.write_bytes(&self.tail_bytes);
        }

        w.buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_reference_continue_byte_exact_roundtrip() {
        let Ok(dir) = std::env::var("FTL_REF_SAVES_DIR") else {
            return;
        };
        let ref_path = PathBuf::from(dir).join("hs_mv_continue.sav");
        if !ref_path.exists() {
            return;
        }
        let orig = fs::read(&ref_path).expect("read ref hs_mv_continue.sav");
        let cs = ContinueSave::from_bytes(&orig).expect("parse ref hs_mv_continue.sav");
        let reserialized = cs.serialize();
        assert_eq!(orig.len(), reserialized.len());
        assert_eq!(orig, reserialized, "ContinueSave roundtrip must be 100% byte-identical");
    }
}
