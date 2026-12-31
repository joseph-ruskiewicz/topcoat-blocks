use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Choose a microphone from browser inputs or a list supplied by your app.
#[component]
pub async fn mic_selector(
    cx: &Cx,
    /// Form field name.
    #[default("microphone")]
    name: &str,
    /// Fixed (device ID, label) pairs. Empty uses browser discovery.
    #[default]
    devices: &[(&str, &str)],
    /// Initially selected device ID.
    #[default]
    selected: &str,
    /// Offer a permission request for device labels in browser mode.
    #[default]
    request_access: bool,
    /// Prevent changes and discovery.
    #[default]
    disabled: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="mic-selector"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            data-initial=(selected)
        >
            <label class="grid gap-2">
                "Microphone"
                <select
                    name=(name)
                    class="min-w-0 w-full rounded-lg border bg-background px-3 py-2"
                    disabled=(disabled)
                >
                    <option value="">"System default"</option>
                    for &(id, label) in devices {
                        <option value=(id) selected=(selected == id)>(label)</option>
                    }
                </select>
            </label>
            if devices.is_empty() && !disabled {
                <div class="flex flex-wrap gap-2">
                    <button type="button" class="rounded-lg border px-3 py-1.5">
                        "Refresh devices"
                    </button>
                    if request_access {
                        <button
                            type="button"
                            data-access=""
                            class="rounded-lg border px-3 py-1.5"
                        >
                            "Allow microphone access"
                        </button>
                    }
                </div>
                <p role="status" class="text-xs text-muted-foreground"></p>
                <script>
                    (topcoat::view::Unescaped::new_unchecked(
                        r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const api = navigator.mediaDevices;
                    const select = root.querySelector("select");
                    const note = root.querySelector("[role=status]");
                    const refresh = root.querySelector("button");
                    const allow = root.querySelector("[data-access]");
                    let preferred = root.dataset.initial;
                    select.onchange = () => preferred = select.value;
                    async function update() {
                        try {
                            const devices = (await api.enumerateDevices()).filter(d => d.kind === "audioinput" && d.deviceId);
                            select.length = 1;
                            devices.forEach((d, i) => select.add(new Option(d.label || "Microphone " + (i+1), d.deviceId)));
                            select.value = devices.some(d => d.deviceId === preferred) ? preferred : "";
                            note.textContent = devices.length ? "Available inputs: " + devices.length : "No named inputs available. Using the system default.";
                        } catch {
                            note.textContent = "Device discovery unavailable. Check browser permissions.";
                        }
                    }
                    if (allow) allow.onclick = async () => {
                        allow.disabled = true;
                        try {
                            const stream = await api.getUserMedia({audio:true});
                            try { await update(); } finally { stream.getTracks().forEach(track => track.stop()); }
                        } catch {
                            note.textContent = "Microphone unavailable. Check your device and browser permissions.";
                        } finally { allow.disabled = false; }
                    };
                    if (api?.enumerateDevices) {
                        refresh.onclick = update;
                        update();
                    } else {
                        refresh.disabled = true;
                        if (allow) allow.disabled = true;
                        note.textContent = "Device selection requires a supported browser and a secure connection.";
                    }
                })();
            "#,
                    ))
                </script>
            }
        </div>
    })
}
