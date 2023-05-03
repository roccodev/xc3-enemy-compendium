use crate::bootstrap::Modal;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlElement};
use yew::prelude::*;

pub struct DialogModal {
    modal: Option<Modal>,
    modal_container: NodeRef,
    bootstrap_hide_listener: Option<Closure<dyn Fn(Event)>>,
}

#[derive(Properties, PartialEq)]
pub struct ModalProps {
    pub id: AttrValue,
    pub open: bool,
    pub hide_callback: Callback<()>,
    #[prop_or_default]
    pub children: Children,
}

pub enum ModalMessage {
    Hide,
    Show,
}

impl Component for DialogModal {
    type Message = ModalMessage;
    type Properties = ModalProps;

    fn create(ctx: &Context<Self>) -> Self {
        Self {
            modal: None,
            modal_container: NodeRef::default(),
            bootstrap_hide_listener: None,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            ModalMessage::Hide => {
                self.modal.as_ref().unwrap().hide();
                ctx.props().hide_callback.emit(());
            }
            ModalMessage::Show => {
                self.modal.as_ref().unwrap().show();
            }
        }
        true
    }

    fn changed(&mut self, ctx: &Context<Self>, old_props: &Self::Properties) -> bool {
        let new_props = ctx.props();
        if old_props.open != new_props.open {
            if new_props.open {
                ctx.link().send_message(ModalMessage::Show);
            } else {
                ctx.link().send_message(ModalMessage::Hide);
            }
        }
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let on_click_close = ctx.link().callback(|_: _| ModalMessage::Hide);
        html! {
            <div class="modal" id={ctx.props().id.clone()} tabindex="-1"
                ref={self.modal_container.clone()}
                data-bs-backdrop="static" data-bs-keyboard="false">
                <div class="modal-dialog modal-dialog-centered">
                    <div class="modal-content">
                        <div class="modal-body">
                            {for ctx.props().children.iter()}
                        </div>
                        <div class="modal-footer">
                            <button type="button"
                                onclick={on_click_close}
                                class="btn btn-primary">{ "Close" }</button>
                        </div>
                    </div>
                </div>
            </div>
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, first_render: bool) {
        if first_render {
            self.modal = Some(crate::bootstrap::modal_ref(ctx.props().id.as_str()));
            if let Some(element) = self.modal_container.cast::<HtmlElement>() {
                let callback = ctx.link().callback(|_: Event| ModalMessage::Hide);
                let listener =
                    Closure::<dyn Fn(Event)>::wrap(Box::new(move |e: Event| callback.emit(e)));
                // We disable automatic closing (when the user clicks outside the modal or presses the escape key)
                // to close it from the Yew side, while also updating the parent's state
                element
                    .add_event_listener_with_callback(
                        "hidePrevented.bs.modal",
                        listener.as_ref().unchecked_ref(),
                    )
                    .unwrap();
                self.bootstrap_hide_listener = Some(listener);
            }
            if ctx.props().open {
                ctx.link().send_message(ModalMessage::Show);
            }
        }
    }
}
