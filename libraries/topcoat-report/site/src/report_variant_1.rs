use crate::components::print_report::print_report;
use crate::components::topcoat_report::Report;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Report::new("Costs", "March")
        .line("Rent", "$950")
        .line("Supplies", "$150");
    Ok(view! { print_report(data: data, title: "Monthly costs") })
}
