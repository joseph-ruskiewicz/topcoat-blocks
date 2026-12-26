use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

use super::trace::{TraceStatus, trace, trace_step};

/// Results for a suite. A failure can include a short diagnostic.
pub struct TestCase<'a> {
    pub name: &'a str,
    pub status: TraceStatus,
    pub detail: &'a str,
}

#[component]
pub async fn test_results(
    cx: &Cx,
    /// Name of the test suite.
    suite: &str,
    /// Test cases used to calculate the result totals.
    cases: &[TestCase<'_>],
    /// Expand the details initially.
    #[default(true)]
    open: bool,
    /// Extra attributes for the outer element.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let passed = cases
        .iter()
        .filter(|t| t.status == TraceStatus::Done)
        .count();
    let failed = cases
        .iter()
        .filter(|t| t.status == TraceStatus::Failed)
        .count();
    let summary = format!("{} tests · {passed} passed · {failed} failed", cases.len());
    let status = if failed > 0 {
        TraceStatus::Failed
    } else if passed == cases.len() && passed > 0 {
        TraceStatus::Done
    } else if cases.iter().any(|t| t.status == TraceStatus::Running) {
        TraceStatus::Running
    } else {
        TraceStatus::Pending
    };
    Ok(view! {
        trace(title: suite, summary: &summary, status: status, open: open, attrs: attrs,
            for test in cases {
                trace_step(title: test.name, status: test.status,
                    if !test.detail.is_empty() {
                        <pre class="mt-1 whitespace-pre-wrap wrap-anywhere">(test.detail)</pre>
                    }
                )
            }
        )
    })
}
