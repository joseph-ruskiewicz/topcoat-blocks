use super::button::{ButtonType, ButtonVariant, button};
use super::input::input;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// Add tasks, mark work complete and filter the remaining list.
#[component]
pub async fn task_planner(
    cx: &Cx,
    /// List heading.
    title: &str,
    /// Initial items.
    #[default]
    tasks: &[(&str, bool)],
    /// Initially hide completed items.
    #[default]
    pending_only: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="task-planner">
            <div class="tp-stack">
                <h2>(title)</h2>
                <form class="tp-row" method="dialog">
                    input(
                        name: "task",
                        placeholder: "New task",
                        required: true,
                        attrs: attributes! { aria-label="New task" }
                    )
                    button(
                        button_type: ButtonType::Submit,
                        variant: ButtonVariant::Primary,
                        attrs: attributes! { class="tp-primary" },
                        "Add"
                    )
                </form>
                <div class="tp-row">
                    <output aria-live="polite"></output>
                    button(
                        button_type: ButtonType::Button,
                        variant: ButtonVariant::Outline,
                        attrs: attributes! {
                            class="tp-btn"
                            aria-pressed=(if pending_only { "true" } else { "false" })
                        },
                        "Pending only"
                    )
                </div>
                <div class="tp-tasks">
                    for &(text, done) in tasks {
                        <label>
                            <input type="checkbox" checked=(done)>
                            <span>(text)</span>
                        </label>
                    }
                </div>
            </div>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    const emit = (name,detail) => root.dispatchEvent(new CustomEvent(name,{detail,bubbles:true,cancelable:true}));
                    const list=get(".tp-tasks"), filter=get("[aria-pressed]"), input=get("input");
                    function refresh(changed=false){
                        const tasks=[...list.children].map(row=>{
                            const complete=row.firstElementChild.checked;
                            row.hidden=complete&&filter.getAttribute("aria-pressed")==="true";
                            return {title:row.lastElementChild.textContent,complete};
                        });
                        get("output").textContent=tasks.filter(t=>t.complete).length+" of "+tasks.length+" complete";
                        if(changed) emit("taskschange",{tasks});
                    }
                    filter.onclick=()=>{
                        filter.setAttribute("aria-pressed",String(filter.getAttribute("aria-pressed")!=="true"));
                        refresh();
                    };
                    list.onchange=()=>refresh(true);
                    get("form").onsubmit=e=>{
                        e.preventDefault();
                        if(!input.value.trim()) return;
                        const row=document.createElement("label"), box=document.createElement("input"), title=document.createElement("span");
                        box.type="checkbox";
                        title.textContent=input.value.trim();
                        row.append(box,title);
                        list.append(row);
                        input.value="";
                        input.focus();
                        refresh(true);
                    };
                    refresh();
                })();
            "#,
                ))
            </script>
        </section>
    })
}
