use crate::components::live_chart::live_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-3">
            live_chart(
                label: "Requests per second",
                area: true,
                color: "#0d9488",
                samples: vec![
                    ("1".into(), 18.),
                    ("2".into(), 26.),
                    ("3".into(), 22.),
                    ("4".into(), 34.),
                ]
            )
            <button
                type="button"
                data-next=""
                class="justify-self-center rounded-md border px-3 py-1 text-sm"
            >
                "Next reading"
            </button>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"(() => {
 const card = document.currentScript.parentElement;
 const chart = card.querySelector("[data-live-chart]");
 let i = 4;
 const next = () => TopcoatGraph.append(chart, String(++i), Math.round(28 + 9*Math.sin(i) + 6*Math.cos(i/3)));
 card.querySelector("[data-next]").onclick = next;
 setInterval(() => { if (!document.hidden && card.getClientRects().length) next() }, 2000);
 })()"#,
                ))
            </script>
        </div>
    })
}
