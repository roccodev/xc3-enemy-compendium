use std::borrow::Cow;

use proto::arts_capnp::{self, enemy_art::Which};

use crate::error::Error;

use super::{ArtAccessor, ArtLink, DataStorage, RefLink};

impl<'b> ArtAccessor<'b> for DataStorage<'b> {
    type Data = arts_capnp::enemy_art::Reader<'b>;

    fn get_art_data(&'b self, id: u32) -> crate::error::Result<Self::Data> {
        self.get()
            .get_arts()
            .unwrap()
            .try_get(id - 1)
            .ok_or(Error::NotFound)
    }

    fn get_art_link(&'b self, id: u32) -> ArtLink<'b> {
        ArtLink(RefLink {
            id,
            name: match self.get_art_data(id).ok().and_then(|art| art.which().ok()) {
                Some(Which::Art(art)) => Cow::Borrowed(art.get_name().unwrap()),
                Some(Which::AutoAttack(_)) => Cow::Owned(format!("Auto-Attack #{id}")),
                _ => Cow::Owned(format!("Unknown Art #{id}")),
            },
        })
    }
}
