use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TableListProps<V: Into<Html> + PartialEq> {
    pub entries: Vec<(AttrValue, V)>,
}

#[function_component]
pub fn TableListGroup<V: Into<Html> + PartialEq + Clone>(props: &TableListProps<V>) -> Html {
    let entries = props
        .entries
        .iter()
        .map(|(name, value)| {
            html! {
                <li class="list-group-item" key={&**name}>
                    <div class="d-flex w-100 justify-content-between">
                        <span class="text-muted">{name}</span>
                        <span>{value.clone().into()}</span>
                    </div>
                </li>
            }
        })
        .collect::<Html>();
    html! {
        <ul class="list-group list-group-flush">
            {entries}
        </ul>
    }
}
