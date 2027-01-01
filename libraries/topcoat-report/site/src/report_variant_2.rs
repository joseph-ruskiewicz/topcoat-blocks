use crate::components::print_report::print_report;
use crate::components::topcoat_report::Report;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Report::new("Launch", "Week 3")
        .line("Done", "14")
        .line("In review", "3")
        .line("Open", "5");
    Ok(view! { print_report(data: data, title: "Project summary") })
}
