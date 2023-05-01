use bdat::{Label, RawTable, RowRef};
use proto::drops_capnp::{self, ItemType, Rarity};

use crate::tables::{BdatInt, TableRow, TablesPtr};

struct ItemDrop<'a> {
    rate: f32,
    lucky_rate: f32,
    item: &'a str,
    rarity: Rarity,
    item_type: ItemType,
    first_named: bool,
}

pub fn write_drop_tables(
    mut builder: drops_capnp::enemy_drop_tables::Builder<'_>,
    enemy_row: &TableRow,
    levels: &[u16],
    family: u32,
    dlc4: bool,
) {
    let drop_params = enemy_row
        .tables
        .enemy_drop_params
        .get_row(enemy_row.get(Label::Hash(0xC6717CFE)).into_integer() as usize)
        .unwrap();
    let no_reward = drop_params.get_int(const_hash!("FlagNoReward")) == 1;
    builder.set_no_reward(no_reward);

    let mut normal_rate = builder.reborrow().init_normal_rate();
    let rate_int = drop_params.get_int(const_hash!("NormalDropProb"));
    normal_rate.set_rate(rate_int as f32 / 10.0);
    normal_rate.set_qty_min(
        drop_params
            .get_int(const_hash!("NormalDropNumMin"))
            .try_into()
            .unwrap(),
    );
    normal_rate.set_qty_max(
        drop_params
            .get_int(const_hash!("NormalDropNumMax"))
            .try_into()
            .unwrap(),
    );
    let drops_accessory = rate_int != 0 && normal_rate.get_qty_min() > 0;

    let mut material_rate = builder.reborrow().init_material_rate();
    let rate_int = drop_params.get_int(const_hash!("MaterialDropProb"));
    material_rate.set_rate(rate_int as f32 / 10.0);
    material_rate.set_qty_min(
        drop_params
            .get_int(const_hash!("MaterialDropNumMin"))
            .try_into()
            .unwrap(),
    );
    material_rate.set_qty_max(
        drop_params
            .get_int(const_hash!("MaterialDropNumMax"))
            .try_into()
            .unwrap(),
    );
    let drops_material = rate_int != 0 && material_rate.get_qty_min() > 0;

    let mut tables = builder.reborrow().init_tables(levels.len() as u32);

    for (i, &level) in levels.iter().enumerate() {
        let mut entry = tables.reborrow().get(i as u32);
        entry.set_level(level);
        write_level_table(
            entry.init_table(),
            &enemy_row.tables,
            enemy_row,
            &drop_params,
            no_reward,
            drops_accessory,
            drops_material,
            level,
            family,
            dlc4 && enemy_row.tables.btl_enemy_drop_normal_dlc4.is_some(),
        )
    }
}

fn write_level_table(
    mut builder: drops_capnp::drop_table::Builder<'_>,
    bdat: &TablesPtr,
    fld_enemy_data: &TableRow,
    drop_params: &RowRef,
    no_reward: bool,
    drops_accessory: bool,
    drops_material: bool,
    level: u16,
    family: u32,
    dlc4: bool,
) {
    let level_base = bdat.btl_grow.get_row(level as usize).unwrap();

    let exp_mod = drop_params.get_int(const_hash!("RevExpLevel")) as f32 / 100.0;
    let cp_mod = drop_params.get_int(const_hash!("RevExpTalent")) as f32 / 100.0;
    let gold_mod = drop_params.get_int(const_hash!("RevGold")) as f32 / 100.0;

    let enemy_exp_rate = fld_enemy_data.get(const_hash!("ExpRate")).into_integer() as f32 / 100.0;
    let enemy_gold_rate = fld_enemy_data.get(const_hash!("GoldRate")).into_integer() as f32 / 100.0;

    builder.set_exp(
        (level_base.get_int(const_hash!("EnemyExp")) as f32 * exp_mod * enemy_exp_rate) as u32,
    );
    // ExpRate also affects CP
    builder.set_cp(
        (level_base.get_int(const_hash!("EnemyTalentExp")) as f32 * cp_mod * enemy_exp_rate) as u32,
    );
    builder.set_gold(
        (level_base.get_int(const_hash!("EnemyGold")) as f32 * gold_mod * enemy_gold_rate) as u32,
    );
    builder.set_sp(drop_params.get_int(const_hash!("SP")));

    if no_reward {
        return;
    }

    let level = level as u32 + drop_params.get_int(const_hash!("DropLvRev"));
    let (mut normal_drops, normal_rate, normal_lucky_rate) = if drops_accessory {
        parse_items(
            bdat,
            if dlc4 {
                bdat.btl_enemy_drop_normal_dlc4.as_ref().unwrap()
            } else {
                &bdat.btl_enemy_drop_normal
            },
            ItemType::Accessory,
            None,
            level,
        )
    } else {
        (vec![], 0.0, 0.0)
    };
    for item in &mut normal_drops {
        item.rate = item.rate / normal_rate * 100.0;
        item.lucky_rate = item.lucky_rate / normal_lucky_rate * 100.0;
    }
    let (mut material_drops, material_rate, material_lucky_rate) = if drops_material {
        parse_items(
            bdat,
            if dlc4 {
                bdat.btl_enemy_drop_material_dlc4.as_ref().unwrap()
            } else {
                &bdat.btl_enemy_drop_material
            },
            ItemType::Material,
            Some(family),
            level,
        )
    } else {
        (vec![], 0.0, 0.0)
    };
    for item in &mut material_drops {
        item.rate = item.rate / material_rate * 100.0;
        item.lucky_rate = item.lucky_rate / material_lucky_rate * 100.0;
    }

    let appoint_id = drop_params.get_int(Label::Hash(0x791E2B72));
    let appoint_drops = if appoint_id != 0 {
        let appoint_row = bdat.btl_enemy_drop_appoint.row(appoint_id as usize);
        // ItemID1 	DropProb1 	FirstNamed1 	Conditon1
        (1..=8)
            .into_iter()
            .filter_map(|idx| {
                let (name, rarity) =
                    bdat.get_item_info(appoint_row.get_int(hash!(&format!("ItemID{idx}"))))?;
                let rate = appoint_row.get_int(hash!(&format!("DropProb{idx}"))) as f32 / 10.0;
                let first_named = appoint_row.get_int(hash!(&format!("FirstNamed{idx}"))) == 1;
                // TODO: condition
                Some(ItemDrop {
                    rate,
                    lucky_rate: rate,
                    item: name,
                    rarity,
                    item_type: ItemType::Extra,
                    first_named,
                })
            })
            .collect()
        // Get appoint drop tables
    } else {
        vec![]
    };

    let mut drops_writer = builder.init_item_drops(
        material_drops.len() as u32 + normal_drops.len() as u32 + appoint_drops.len() as u32,
    );
    for (i, drop) in normal_drops
        .into_iter()
        .chain(material_drops.into_iter())
        .chain(appoint_drops.into_iter())
        .enumerate()
    {
        let mut builder = drops_writer.reborrow().get(i as u32);
        builder.set_item(&drop.item);
        builder.set_rate(drop.rate);
        builder.set_lucky_rate(drop.lucky_rate);
        builder.set_rarity(drop.rarity);
        builder.set_type(drop.item_type);
        builder.set_first_named(drop.first_named);
    }
}

fn parse_items<'a>(
    tables: &'a TablesPtr,
    drop_table: &RawTable,
    item_type: ItemType,
    family: Option<u32>,
    level: u32,
) -> (Vec<ItemDrop<'a>>, f32, f32) {
    let mut total_rate = 0.0;
    let mut total_lucky_rate = 0.0;
    let mut drops = vec![];
    for idx in 1..=drop_table.row_count() {
        let row = drop_table.row(idx);
        if level >= row.get_int(const_hash!("LvMin")) && level <= row.get_int(const_hash!("LvMax"))
        {
            if let Some(family) = family {
                if family != row.get_int(const_hash!("EnFamily")) {
                    continue;
                }
            }
            let rate = row.get_int(const_hash!("Param")) as f32;
            if rate == 0.0 {
                continue;
            }
            let lucky_rate = if row.get_int(Label::Hash(0x36D6C799)) == 0 {
                0.0
            } else {
                rate
            };

            let (item_name, rarity) = match tables.get_item_info(row.get_int(const_hash!("ItemID")))
            {
                Some(res) => res,
                _ => continue,
            };

            total_rate += rate;
            total_lucky_rate += lucky_rate;
            drops.push(ItemDrop {
                rate,
                lucky_rate,
                item: item_name,
                rarity,
                item_type,
                first_named: false,
            })
        }
    }
    (drops, total_rate, total_lucky_rate)
}
