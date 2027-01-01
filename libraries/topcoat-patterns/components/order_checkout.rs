use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::label::label;
use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// Review an item, change its quantity and compare delivery costs before confirming.
#[component]
pub async fn order_checkout(
    cx: &Cx,
    /// Product name.
    item: &str,
    /// Unit price in cents.
    price: u32,
    /// Delivery choices and fees in cents.
    #[default]
    delivery: &[(&str, u32)],
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="order-checkout">
            <form class="tp-stack" method="dialog" data-price=(price)>
                <small>"Order summary"</small>
                <h2>(item)</h2>
                label(
                    "Quantity"
                    input(
                        input_type: InputType::Number,
                        name: "quantity",
                        value: "1",
                        required: true,
                        attrs: attributes! { min="1" max="99" }
                    )
                )
                if !delivery.is_empty() {
                    label(
                        "Delivery"
                        select(
                            for &(name, fee) in delivery {
                                <option value=(fee)>
                                    (name)
                                    " · "
                                    (format!("${:.2}", fee as f64 / 100.0))
                                </option>
                            }
                        )
                    )
                }
                <div class="tp-row">
                    <h3>"Total"</h3>
                    <strong></strong>
                </div>
                button(
                    button_type: ButtonType::Submit,
                    variant: ButtonVariant::Primary,
                    attrs: attributes! { class="tp-primary" },
                    "Confirm details"
                )
                <output aria-live="polite"></output>
            </form>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    const emit = (name,detail) => root.dispatchEvent(new CustomEvent(name,{detail,bubbles:true,cancelable:true}));
                    const form=get("form"), shipping=get("select"), quantity=get("input");
                    function update(){
                        const count=quantity.valueAsNumber;
                        const total=Number(form.dataset.price)*count+Number(shipping?.value||0);
                        get("strong").textContent=quantity.validity.valid?"$"+(total/100).toFixed(2):"—";
                        get("output").textContent="";
                        return {item:get("h2").textContent,quantity:count,delivery:shipping?.selectedIndex??null,total};
                    }
                    form.oninput=update;
                    update();
                    form.onsubmit=e=>{
                        e.preventDefault();
                        if(emit("orderrequest",update())) get("output").textContent="Details confirmed locally. No order placed.";
                    };
                })();
            "#,
                ))
            </script>
        </section>
    })
}
