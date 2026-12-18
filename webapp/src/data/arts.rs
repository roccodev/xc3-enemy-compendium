use once_cell::sync::Lazy;
use std::borrow::Cow;

use proto::arts_capnp::{self, enemy_art::Which};
use yew_octicons::{Icon, IconKind};

use crate::error::Error;

use super::{ArtAccessor, ArtLink, DataStorage, RefLink};

#[derive(Clone)]
pub struct ArtIconData {
    pub combo_flags: u8,
}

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
        let art_data = self.get_art_data(id).ok();
        ArtLink {
            art: RefLink {
                id,
                name: match art_data.as_ref().and_then(|art| art.which().ok()) {
                    Some(Which::Art(art)) => {
                        let name = art.get_name().unwrap();
                        if name.is_empty() {
                            Cow::Owned(format!("Unnamed Art #{id}"))
                        } else {
                            Cow::Borrowed(name.to_str().unwrap())
                        }
                    }
                    Some(Which::AutoAttack(_)) => Cow::Owned(format!("Auto-Attack #{id}")),
                    _ => Cow::Owned(format!("Unknown Art #{id}")),
                },
            },
            icon_data: ArtIconData {
                combo_flags: art_data
                    .map(|art| art.get_combo_flags())
                    .unwrap_or_default(),
            },
        }
    }
}
