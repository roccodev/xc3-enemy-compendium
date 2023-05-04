use once_cell::sync::Lazy;
use std::borrow::Cow;

use proto::arts_capnp::{self, enemy_art::Which};
use yew_octicons::{Icon, IconKind};

use crate::error::Error;

use super::{ArtAccessor, ArtLink, DataStorage, RefLink};

pub static COMBO_ICONS: Lazy<[Option<Icon>; 7]> = Lazy::new(|| {
    [
        Some(Icon::new(IconKind::Columns)),
        Some(Icon::new(IconKind::Sync)),
        Some(Icon::new(IconKind::ArrowUp)),
        Some(Icon::new(IconKind::ArrowDown)),
        Some(Icon::new(IconKind::StarFill)),
        Some(Icon::new(IconKind::Gear)),
        None,
    ]
});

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
                            Cow::Borrowed(name)
                        }
                    }
                    Some(Which::AutoAttack(_)) => Cow::Owned(format!("Auto-Attack #{id}")),
                    _ => Cow::Owned(format!("Unknown Art #{id}")),
                },
            },
            combo_flags: art_data
                .map(|art| art.get_combo_flags())
                .unwrap_or_default(),
        }
    }
}
