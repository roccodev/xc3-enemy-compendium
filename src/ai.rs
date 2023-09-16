use crate::{
    error::Result,
    tables::{FromBdat, TableRow},
};

impl<'t> FromBdat<'t> for proto::ai_capnp::ai_profile::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()> {
        self.set_min_level(bdat.get(0xa5c654a0.into()).into_integer() as u16);
        self.set_hp_threshold(bdat.get(0x42074031.into()).into_integer());
        self.set_enraged(bdat.get(0x9184a789.into()).into_integer() != 0);
        self.set_time_elapsed(bdat.get(0xb461bfb1.into()).into_integer());
        self.set_art_used(bdat.get(0x6b28f42e.into()).into_integer());
        self.set_number_of_enemies(bdat.get(0xcaf0dbf3.into()).into_integer());
        self.set_nearby_enemy(bdat.get(0x1716b5cd.into()).into_integer());
        self.set_fld_cond(bdat.get(0x0751d751.into()).into_integer());
        let mut enabled_arts = 0u16;
        let en_arts_1 = bdat.get(const_hash!("EnemyUseArts01")).into_integer();
        if en_arts_1 != 255 {
            if en_arts_1 < 16 {
                enabled_arts |= 1 << en_arts_1;
            }
        }
        for id in 2..=16 {
            let art_idx = bdat
                .get(hash!(&format!("EnemyUseArts{id:02}")))
                .into_integer();
            if art_idx != 0 && art_idx != 255 {
                if art_idx >= 16 {
                    continue;
                }
                enabled_arts |= 1 << art_idx;
            }
        }
        self.set_enabled_arts(enabled_arts);
        Ok(())
    }
}
