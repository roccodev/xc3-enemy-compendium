use crate::tables::{BdatName, FromBdat, TableRow};

impl<'t> FromBdat<'t> for proto::effect_capnp::effect_instance::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> crate::error::Result<()> {
        self.set_effect(bdat.get(const_hash!("EnhanceEffect")).to_integer());
        self.set_par1(bdat.get(const_hash!("Param1")).get_as::<f32>());
        self.set_par2(bdat.get(const_hash!("Param2")).get_as::<f32>());

        let caption = bdat.get(const_hash!("Caption")).to_integer();
        if caption != 0 {
            if let Some(caption) = bdat
                .tables
                .msg_btl_enhance_cap
                .get_row(caption)
                .and_then(|row| row.get_name())
            {
                self.set_format(&caption);
            }
        }
        Ok(())
    }
}

impl<'t> FromBdat<'t> for proto::effect_capnp::effect::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> crate::error::Result<()> {
        self.set_par3(bdat.get(const_hash!("Param")).to_integer() as u16);
        let name = bdat.get(const_hash!("Name")).to_integer();
        if name != 0 {
            if let Some(name) = bdat
                .tables
                .msg_btl_enhance_name
                .get_row(name)
                .and_then(|row| row.get_name())
            {
                self.set_name(&name);
            }
        }
        Ok(())
    }
}

impl<'t> FromBdat<'t> for proto::effect_capnp::stance::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> crate::error::Result<()> {
        self.set_time(bdat.get(const_hash!("BaseTime")).to_integer());
        let mut effects = self.reborrow().init_effects(3);
        for i in 1..=3 {
            effects.set(i - 1, bdat.get(hash!(&format!("Enhance{i}"))).to_integer());
        }
        Ok(())
    }
}

impl<'t> FromBdat<'t> for proto::effect_capnp::buff::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> crate::error::Result<()> {
        let name = bdat.get(const_hash!("Name")).to_integer();
        if name != 0 {
            if let Some(name) = bdat
                .tables
                .msg_btl_buffdebuff_name
                .get_row(name)
                .and_then(|row| row.get_name())
            {
                self.set_name(&name);
            }
        }
        Ok(())
    }
}
