use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_color::*;
#[component]
pub async fn color_picker(cx: &Cx, data: Palette) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-color">
                <div class="tools">
                    <strong>"Palette"</strong>
                    <label>
                        "Ink "
                        <input type="color" value=(data.ink.hex())>
                    </label>
                    <label>
                        "Paper "
                        <input type="color" value=(data.paper.hex())>
                    </label>
                </div>
                <div class="sample">"Open water"</div>
                <div class="strip"></div>
                <div class="tools">
                    <input aria-label="Hex" maxlength="7">
                    <label>
                        "Angle "
                        <input type="range" min="0" max="360" value="120">
                    </label>
                    <button type="button" data-add-swatch="">"Add swatch"</button>
                    <button type="button" data-remove-swatch="" disabled=(true)>"Remove swatch"</button>
                </div>
                <div class="swatches"></div>
                <output></output>
                <code></code>
            </section>
        },
    )
}
