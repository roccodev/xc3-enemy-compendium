use crate::tables::BdatInt;
use crate::{
    error::Error,
    tables::{BdatName, FromBdat, Tables},
};

impl<'t> FromBdat<'t> for proto::arts_capnp::enemy_art::Builder<'_> {
    fn from_bdat(&mut self, bdat: &crate::tables::TableRow) -> crate::error::Result<()> {
        self.set_id(bdat.row_id as u32);

        match bdat.get(const_hash!("ArtsCategory")).into_integer() {
            0 => self.set_auto_attack(()),
            // 2 = talent art, for enemy NPCs, 3 = chain art (used by the queens in the final fight)
            1 | 2 | 3 => self.reborrow().init_art().set_name(
                get_enemy_art_name(&bdat.tables, bdat.get(const_hash!("Name")).into_integer())
                    .ok_or(Error::NoNameFound)?,
            ),
            c => panic!("unknown ArtsCategory {c}"),
        }

        self.set_special_effect(bdat.get(const_hash!("ArtsSpEffect")).into_integer() as u8);

        let buffs = [
            const_hash!("ArtsBuffDebuff"),
            const_hash!("ArtsBuffDebuff2"),
        ]
        .into_iter()
        .filter_map(|hash| {
            let buff = bdat.get(hash).into_integer();
            (buff != 0).then_some(buff)
        })
        .collect::<Vec<_>>();
        self.reborrow()
            .init_buff_debuffs(buffs.len().try_into().unwrap())
            .as_slice()
            .unwrap()
            .copy_from_slice(&buffs);

        // TODO: BuffDebuff & SetUp name
        self.set_accuracy_mod(bdat.get(const_hash!("HitRev")).into_integer() as u8);
        self.set_crit_mod(bdat.get(const_hash!("CriRev")).into_integer() as u8);
        self.set_charge_gauge(bdat.get(const_hash!("CastStartFrm")).into_integer() > 0);
        self.set_area_of_effect(bdat.get(const_hash!("RangeType")).into_integer() != 0);

        let mut combo_flags = 0u8;
        {
            let mut hits = self.reborrow().init_hits(16);
            for hit in 1u32..=16 {
                let mut hit_data = hits.reborrow().get(hit - 1);
                let reaction = bdat.get(hash!(&format!("ReAct{hit:02}"))).into_integer() as u16;
                if (1..8).contains(&reaction) {
                    combo_flags |= 1 << reaction;
                }
                hit_data.set_reaction(reaction);
                hit_data
                    .set_frame(bdat.get(hash!(&format!("HitFrm{hit:02}"))).into_integer() as u16);
                hit_data
                    .set_split(bdat.get(hash!(&format!("DmgRt{hit:02}"))).into_integer() as u16);
            }
        }

        self.set_dmg_multiplier(bdat.get(const_hash!("DmgMgn1")).into_integer());
        self.set_combo_flags(combo_flags);

        let mut effects = vec![];
        let mut stances = vec![];

        for id in 1..=5 {
            let effect = bdat.get(hash!(&format!("Enhance{id}"))).into_integer();
            let stance = bdat.get(hash!(&format!("Stance{id}"))).into_integer();
            if effect > 0 {
                effects.push(effect);
            }
            if stance > 0 {
                stances.push(stance);
            }
        }

        self.reborrow()
            .init_effects(effects.len() as u32)
            .as_slice()
            .unwrap()
            .copy_from_slice(&effects);
        self.reborrow()
            .init_stances(stances.len() as u32)
            .as_slice()
            .unwrap()
            .copy_from_slice(&stances);

        let summon_id = bdat.get(const_hash!("SummonData")).into_integer();
        if summon_id != 0 {
            let summons = get_summons(&bdat.tables, summon_id as usize);
            self.reborrow()
                .init_summons(summons.len() as u32)
                .as_slice()
                .unwrap()
                .copy_from_slice(&summons);
        }

        self.set_recharge_time(bdat.get(const_hash!("Recast1")).into_integer());
        self.set_initial_recharge(bdat.get(const_hash!("RecastRate")).into_integer() as u8);

        Ok(())
    }
}

pub fn get_enemy_art_name(tables: &Tables, msg_id: u32) -> Option<&str> {
    if msg_id == 0 {
        return None;
    }
    tables
        .msg_btl_arts_en_name
        .get_row(msg_id as usize)?
        .get_name()
}

pub fn get_pc_art_name(tables: &Tables, art_id: u32) -> Option<&str> {
    if art_id == 0 {
        return None;
    }
    let msg_id = tables.btl_arts_pc.get_row(art_id as usize)?[const_hash!("Name")]
        .as_single()
        .unwrap()
        .clone()
        .into_integer();
    tables
        .msg_btl_arts_name
        .get_row(msg_id as usize)?
        .get_name()
}

pub fn get_pc_skill_name(tables: &Tables, skill_id: u32) -> Option<&str> {
    if skill_id == 0 {
        return None;
    }
    let msg_id = tables.btl_skill_pc.get_row(skill_id as usize)?[const_hash!("Name")]
        .as_single()
        .unwrap()
        .clone()
        .into_integer();
    tables
        .msg_btl_skill_name
        .get_row(msg_id as usize)?
        .get_name()
}

fn get_summons(tables: &Tables, row_id: usize) -> Vec<u32> {
    let row = match tables.btl_en_summon.get_row(row_id) {
        Some(row) => row,
        None => return Vec::new(),
    };
    let mut enemies: Vec<u32> = (1..=3)
        .map(|i| row.get_int(hash!(&format!("EnemyID{i:02}"))))
        .filter(|&en| en != 0)
        .collect();
    let gimmick = row.get_int(const_hash!("SummonEnemyPop"));
    if gimmick != 0 {
        enemies.extend(tables.gimmick_enemies.get(&gimmick).into_iter().flatten());
    }
    enemies
}
