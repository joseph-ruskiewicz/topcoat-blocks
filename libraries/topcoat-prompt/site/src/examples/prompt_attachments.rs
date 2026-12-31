use topcoat::{
    Result,
    context::Cx,
    view::{Unescaped, View, attributes, component, view},
};

use crate::components::{
    attachment::{attachment, attachments},
    file_upload::{file_upload, file_upload_content, file_upload_trigger},
    model_selector::{model_selector, effort_selector},
    prompt_input::{
        prompt_input, prompt_input_submit, prompt_input_textarea, prompt_input_toolbar,
        prompt_input_tools,
    },
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 gap-3">
            file_upload(
                multiple: true,
                name: "attachments",
                prompt_input(
                    multipart: true,
                    attachments(attrs: attributes! { class="px-3 pt-3 empty:hidden" })
                    prompt_input_textarea(
                        placeholder: "Write a message or drop files here…",
                        attrs: attributes! { name="message" aria-label="Message" }
                    )
                    <div class="flex flex-wrap gap-2 px-3">
                        model_selector(name: "model", <option>"Compact"</option><option>"Advanced"</option>)
                        effort_selector(<option>"Low"</option><option>"Medium"</option><option>"High"</option>)
                    </div>
                    prompt_input_toolbar(
                        prompt_input_tools(file_upload_trigger("Attach files"))
                        prompt_input_submit()
                    )
                )
                file_upload_content("Drop files to attach them")
            )
            <p class="text-sm text-muted-foreground">"Local demo. Files stay in your browser."</p>
            <p role="status" class="break-all text-sm whitespace-pre-wrap empty:hidden"></p>
            <template>
                attachment(name: "File", removable: true)
                attachment(name: "Image", media_type: "image/png", preview_src: Some("data:,"), removable: true)
            </template>
            <script>(Unescaped::new_unchecked(r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const picker = root.querySelector('input[type=file]');
                    const form = root.querySelector('form');
                    const message = form.querySelector('textarea');
                    const list = form.querySelector('ul');
                    const send = form.querySelector('[type=submit]');
                    const templates = root.querySelector('template').content.children;
                    const queue = new Map();

                    function sync() {
                        const files = new DataTransfer();
                        for (const file of queue.values()) files.items.add(file);
                        picker.files = files.files;
                        send.disabled = !queue.size && !message.value.trim();
                    }

                    function discard(chip) {
                        const image = chip.querySelector('img');
                        if (image) URL.revokeObjectURL(image.src);
                        queue.delete(chip);
                        chip.remove();
                    }

                    picker.onchange = () => {
                        for (const file of picker.files) {
                            const image = file.type.startsWith('image/');
                            const chip = templates[image ? 1 : 0].cloneNode(true);
                            chip.title = file.name;
                            chip.querySelector('.truncate').textContent = file.name;
                            if (image) chip.querySelector('img').src = URL.createObjectURL(file);
                            const remove = chip.querySelector('button');
                            remove.setAttribute('aria-label', 'Remove ' + file.name);
                            remove.onclick = () => {
                                discard(chip);
                                sync();
                            };
                            queue.set(chip, file);
                            list.append(chip);
                        }
                        sync();
                    };
                    message.addEventListener('input', sync);
                    form.onsubmit = event => {
                        event.preventDefault();
                        if (send.disabled) return;
                        const data = new FormData(form);
                        for (const file of picker.files) data.append(picker.name, file);
                        // In an app, POST data to your upload endpoint here.
                        const names = data.getAll(picker.name).map(file => file.name);
                        root.querySelector('[role=status]').textContent =
                            ['Sent locally', data.get('model') + ' · ' + data.get('effort'), data.get('message').trim(), ...names].filter(Boolean).join('\n');
                        for (const chip of queue.keys()) discard(chip);
                        form.reset();
                        message.dispatchEvent(new Event('input', { bubbles: true }));
                    };
                    sync();
                })();
            "#))</script>
        </div>
    })
}
