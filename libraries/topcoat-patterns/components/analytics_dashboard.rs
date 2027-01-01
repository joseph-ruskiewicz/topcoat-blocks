use super::button::{ButtonType, ButtonVariant, button};
use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// Compare periods across a set of metrics and inspect the trend for one measure.
#[component]
pub async fn analytics_dashboard(
    cx: &Cx,
    /// Dashboard heading.
    title: &str,
    /// Metrics in display order.
    metrics: &[(&str, i32, i32, i32)],
    /// Compare against the earliest period initially.
    #[default]
    compare_first: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="analytics-dashboard">
            <div class="tp-stack">
                <div class="tp-row">
                    <h2>(title)</h2>
                    select(
                        attrs: attributes! { aria-label="Compare with" },
                        <option value="1" selected=(!compare_first)>
                            "Previous period"
                        </option>
                        <option value="0" selected=(compare_first)>
                            "First period"
                        </option>
                    )
                </div>
                if metrics.is_empty() {
                    <p>"No readings yet."</p>
                } else {
                    <div class="tp-tiles">
                        for &(name, a, b, c) in metrics {
                            button(
                                button_type: ButtonType::Button,
                                variant: ButtonVariant::Outline,
                                attrs: attributes! { class="tp-btn" data-readings=(format!("{a},{b},{c}")) },
                                <span>(name)</span>
                                <strong>(c.to_string())</strong>
                                <span data-delta=""></span>
                            )
                        }
                    </div>
                    <h3></h3>
                    <div class="tp-bars" aria-live="polite"></div>
                }
            </div>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    const emit = (name,detail) => root.dispatchEvent(new CustomEvent(name,{detail,bubbles:true,cancelable:true}));
                    const cards = [...root.querySelectorAll("[data-readings]")];
                    let active = 0;
                    function draw() {
                        if (!cards.length) return;
                        const period = Number(get("select").value);
                        cards.forEach((card,i) => {
                            const values = card.dataset.readings.split(",").map(Number);
                            const diff = values[2]-values[period];
                            card.setAttribute("aria-pressed",String(active===i));
                            card.lastElementChild.textContent = (diff>0?"+":"")+diff;
                            if (active !== i) return;
                            get("h3").textContent = card.firstElementChild.textContent+" by period";
                            const max = Math.max(1,...values.map(Math.abs));
                            get(".tp-bars").replaceChildren(...values.map((value,j) => {
                                const row = document.createElement("div");
                                const bar = document.createElement("i");
                                bar.style.width = Math.abs(value)*100/max+"%";
                                row.append(["First","Previous","Latest"][j],bar,String(value));
                                return row;
                            }));
                        });
                    }
                    cards.forEach((card,i) => card.onclick = () => {active=i; draw(); emit("dashboardchange",{index:i,period:Number(get("select").value)});});
                    get("select").onchange = () => cards[active]?.click();
                    draw();
                })();
            "#,
                ))
            </script>
        </section>
    })
}
