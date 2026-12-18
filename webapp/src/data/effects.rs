use crate::data::{DataStorage, EffectAccessor, StanceAccessor};
use crate::error::Error;
use proto::effect_capnp;
use std::borrow::Cow;
use yew::{html, Html};

pub struct EffectInstance<'b> {
    id: u32,
    eff_id: u32,
    description: EffectDescription<'b>,
}

enum EffectDescription<'b> {
    Instance(Cow<'b, str>),
    Effect(&'b str, f32, f32),
    Unnamed(f32, f32),
}

impl<'b> EffectAccessor<'b> for DataStorage<'b> {
    type Data = EffectInstance<'b>;

    fn get_effect_instance(&'b self, id: u32) -> crate::error::Result<Self::Data> {
        if id == 0 {
            return Err(Error::NotFound);
        }
        let instance = self.get().get_effect_instances().unwrap().get(id - 1);
        let eff_id = instance.get_effect();
        let effect = self.get().get_effects().unwrap().get(eff_id - 1);

        let description;
        if instance.has_format() {
            description = EffectDescription::Instance(format_caption(
                instance.get_format().unwrap().to_str().unwrap(),
                instance.get_par1(),
                instance.get_par2(),
                effect.get_par3(),
            ));
        } else {
            if effect.has_name() {
                description = EffectDescription::Effect(
                    effect.get_name().unwrap().to_str().unwrap(),
                    instance.get_par1(),
                    instance.get_par2(),
                );
            } else {
                description = EffectDescription::Unnamed(instance.get_par1(), instance.get_par2());
            }
        }

        Ok(EffectInstance {
            id,
            eff_id,
            description,
        })
    }

    fn get_buff_name(&'b self, id: u32) -> Cow<'b, str> {
        self.get()
            .get_buffs()
            .unwrap()
            .try_get(id.saturating_sub(1))
            .and_then(|buff| {
                buff.has_name()
                    .then(|| Cow::Borrowed(buff.get_name().unwrap().to_str().unwrap()))
            })
            .unwrap_or_else(|| Cow::Owned(format!("Unnamed Buff #{id}")))
    }
}

impl<'b> StanceAccessor<'b> for DataStorage<'b> {
    type Data = effect_capnp::stance::Reader<'b>;

    fn get_stance(&'b self, id: u32) -> crate::error::Result<Self::Data> {
        if id == 0 {
            return Err(Error::NotFound);
        }
        self.get()
            .get_stances()
            .unwrap()
            .try_get(id - 1)
            .ok_or(Error::NotFound)
    }
}

fn format_caption(format: &str, par1: f32, par2: f32, par3: u16) -> Cow<'_, str> {
    // TODO
    Cow::Owned(
        format
            .replace("[ML:EnhanceParam paramtype=1 ]", &par1.to_string())
            .replace("[ML:EnhanceParam paramtype=2 ]", &par2.to_string())
            .replace("[ML:EnhanceParam paramtype=3 ]", &par3.to_string()),
    )
}

impl<'b> From<EffectInstance<'b>> for Html {
    fn from(value: EffectInstance<'b>) -> Self {
        html! {
            <>
                {match value.description {
                    EffectDescription::Instance(desc) => Html::from(desc),
                    EffectDescription::Effect(desc, p1, p2) => html! {
                        <>
                            <span>{desc}{" ("}{p1}{", "}{p2}{")"}</span>
                        </>
                    },
                    EffectDescription::Unnamed(p1, p2) => html! {
                        <>
                            {"Unnamed Effect #"}{value.eff_id}{" ("}{p1}{", "}{p2}{")"}
                        </>
                    }
                }}
            </>
        }
    }
}
