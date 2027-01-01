use crate::examples::account_settings_1::example as account_settings_1;
use crate::examples::account_settings_2::example as account_settings_2;
use crate::examples::account_settings_3::example as account_settings_3;
use crate::examples::ai_workflow_builder_1::example as ai_workflow_builder_1;
use crate::examples::ai_workflow_builder_2::example as ai_workflow_builder_2;
use crate::examples::ai_workflow_builder_3::example as ai_workflow_builder_3;
use crate::examples::analytics_dashboard_1::example as analytics_dashboard_1;
use crate::examples::analytics_dashboard_2::example as analytics_dashboard_2;
use crate::examples::analytics_dashboard_3::example as analytics_dashboard_3;
use crate::examples::app_navigation_1::example as app_navigation_1;
use crate::examples::app_navigation_2::example as app_navigation_2;
use crate::examples::app_navigation_3::example as app_navigation_3;
use crate::examples::chat_workspace_1::example as chat_workspace_1;
use crate::examples::chat_workspace_2::example as chat_workspace_2;
use crate::examples::chat_workspace_3::example as chat_workspace_3;
use crate::examples::login_form_1::example as login_form_1;
use crate::examples::login_form_2::example as login_form_2;
use crate::examples::login_form_3::example as login_form_3;
use crate::examples::order_checkout_1::example as order_checkout_1;
use crate::examples::order_checkout_2::example as order_checkout_2;
use crate::examples::order_checkout_3::example as order_checkout_3;
use crate::examples::registration_form_1::example as registration_form_1;
use crate::examples::registration_form_2::example as registration_form_2;
use crate::examples::registration_form_3::example as registration_form_3;
use crate::examples::task_planner_1::example as task_planner_1;
use crate::examples::task_planner_2::example as task_planner_2;
use crate::examples::task_planner_3::example as task_planner_3;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{Unescaped, View, ViewExt, view},
};
#[route(GET "./patterns.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(crate::components::topcoat_patterns::CSS))?)
}
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let params =
        parse_query_params::<std::collections::HashMap<String, String>>(cx).unwrap_or_default();
    let id = params
        .get("block")
        .cloned()
        .unwrap_or_else(|| "login_form".into());
    // Only instantiate the requested block. Keep the other preview futures off the worker stack.
    let content = match id.as_str() {
        "login_form" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="login_form_1" hidden=(false)>login_form_1()</main>
                        <main id="login_form_2" hidden=(true)>login_form_2()</main>
                        <main id="login_form_3" hidden=(true)>login_form_3()</main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "registration_form" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="registration_form_1" hidden=(false)>
                            registration_form_1()
                        </main>
                        <main id="registration_form_2" hidden=(true)>
                            registration_form_2()
                        </main>
                        <main id="registration_form_3" hidden=(true)>
                            registration_form_3()
                        </main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "analytics_dashboard" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="analytics_dashboard_1" hidden=(false)>
                            analytics_dashboard_1()
                        </main>
                        <main id="analytics_dashboard_2" hidden=(true)>
                            analytics_dashboard_2()
                        </main>
                        <main id="analytics_dashboard_3" hidden=(true)>
                            analytics_dashboard_3()
                        </main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "chat_workspace" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="chat_workspace_1" hidden=(false)>
                            chat_workspace_1()
                        </main>
                        <main id="chat_workspace_2" hidden=(true)>
                            chat_workspace_2()
                        </main>
                        <main id="chat_workspace_3" hidden=(true)>
                            chat_workspace_3()
                        </main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "ai_workflow_builder" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="ai_workflow_builder_1" hidden=(false)>
                            ai_workflow_builder_1()
                        </main>
                        <main id="ai_workflow_builder_2" hidden=(true)>
                            ai_workflow_builder_2()
                        </main>
                        <main id="ai_workflow_builder_3" hidden=(true)>
                            ai_workflow_builder_3()
                        </main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "order_checkout" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="order_checkout_1" hidden=(false)>
                            order_checkout_1()
                        </main>
                        <main id="order_checkout_2" hidden=(true)>
                            order_checkout_2()
                        </main>
                        <main id="order_checkout_3" hidden=(true)>
                            order_checkout_3()
                        </main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "account_settings" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="account_settings_1" hidden=(false)>
                            account_settings_1()
                        </main>
                        <main id="account_settings_2" hidden=(true)>
                            account_settings_2()
                        </main>
                        <main id="account_settings_3" hidden=(true)>
                            account_settings_3()
                        </main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "app_navigation" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="app_navigation_1" hidden=(false)>
                            app_navigation_1()
                        </main>
                        <main id="app_navigation_2" hidden=(true)>
                            app_navigation_2()
                        </main>
                        <main id="app_navigation_3" hidden=(true)>
                            app_navigation_3()
                        </main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        "task_planner" => {
            Box::pin(async {
                Ok::<_, topcoat::Error>(
                    view! {
                        <main id="task_planner_1" hidden=(false)>task_planner_1()</main>
                        <main id="task_planner_2" hidden=(true)>task_planner_2()</main>
                        <main id="task_planner_3" hidden=(true)>task_planner_3()</main>
                    }
                    .single()
                    .await?
                    .render(cx),
                )
            })
            .await?
        }
        _ => String::new(),
    };
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>"Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/patterns/patterns.css">
            </head>
            <body class="embed">(Unescaped::new_unchecked(content))</body>
        </html>
    })
}
