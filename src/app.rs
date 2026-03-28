use yew::prelude::*;
use yew_hooks::use_click_away;

#[function_component]
pub fn App() -> Html {
    let first_open = use_state(|| false);
    let second_open = use_state(|| false);
    let first_ref = use_node_ref();
    let second_ref = use_node_ref();

    {
        let first_open = first_open.clone();
        use_click_away(first_ref.clone(), move |_: Event| {
            first_open.set(false);
        });
    }
    {
        let second_open = second_open.clone();
        use_click_away(second_ref.clone(), move |_: Event| {
            second_open.set(false);
        });
    }

    let toggle_first = {
        let first_open = first_open.clone();
        Callback::from(move |_: MouseEvent| first_open.set(!*first_open))
    };
    let toggle_second = {
        let second_open = second_open.clone();
        Callback::from(move |_: MouseEvent| second_open.set(!*second_open))
    };

    html! {
        <div>
            <h1>{"use_click_away bug: second hook silently fails"}</h1>
            <p>{"Open each dropdown, then click this text to dismiss."}</p>

            <div style="display:flex; gap:1rem; margin:2rem 0;">
                <div ref={first_ref} style="position:relative;">
                    <button onclick={toggle_first}>
                        {"First (works)"}
                    </button>
                    if *first_open {
                        <ul style="position:absolute; top:100%; background:#fff; border:1px solid #ccc; padding:0.5rem; list-style:none;">
                            <li>{"Option A"}</li>
                            <li>{"Option B"}</li>
                        </ul>
                    }
                </div>

                <div ref={second_ref} style="position:relative;">
                    <button onclick={toggle_second}>
                        {"Second (broken)"}
                    </button>
                    if *second_open {
                        <ul style="position:absolute; top:100%; background:#fff; border:1px solid #ccc; padding:0.5rem; list-style:none;">
                            <li>{"Option X"}</li>
                            <li>{"Option Y"}</li>
                        </ul>
                    }
                </div>
            </div>

            <p style="margin-top:4rem; color:#888;">
                {"Click anywhere here. The first dropdown closes, the second does not."}
            </p>
        </div>
    }
}
