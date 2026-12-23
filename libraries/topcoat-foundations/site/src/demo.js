(() => {
  const gallery = document.querySelector(".fb-gallery");
  const search = gallery.querySelector("input[type=search]");
  if (search) {
    search.oninput = () => {
      const q = search.value.trim().toLowerCase().replace(/[ _-]+/g,"");
      for (const card of gallery.querySelectorAll(".fb-sample"))
        card.hidden = !card.id.replaceAll("_","").includes(q);
      for (const group of gallery.querySelectorAll("#extensions,#built-ins"))
        group.hidden = !group.querySelector(".fb-sample:not([hidden])");
      gallery.querySelector("[data-no-results]").hidden = !!gallery.querySelector(".fb-sample:not([hidden])");
    };
    for (const link of gallery.querySelectorAll(".fb-tools a"))
      link.onclick = () => { search.value = ""; search.oninput(); };
  }
  gallery.onclick = async e => {
    const copy = e.target.closest(".fb-copy");
    if (copy) {
      const status = copy.querySelector("span");
      try {
        await navigator.clipboard.writeText(copy.querySelector("code").textContent);
        status.textContent = "Copied";
      } catch {
        getSelection().selectAllChildren(copy.querySelector("code"));
        status.textContent = "Selected";
      }
      setTimeout(() => status.textContent = "Copy", 1600);
    }
  };
})();

// Source: alert
for (const trigger of document.querySelectorAll('[aria-controls="save-alert"]')) {
  const notice = document.getElementById("save-alert");
  trigger.onclick = () => {
    const show = trigger.getAttribute("aria-expanded") !== "true";
    trigger.setAttribute("aria-expanded", String(show));
    trigger.textContent = show ? "Hide alert" : "Show alert";
    // Keep the trigger in place when the centered preview is hidden.
    notice.style.opacity = show ? "1" : "0";
    notice.style.visibility = show ? "visible" : "hidden";
  };
}

// Source: avatar
for (const avatar of document.querySelectorAll("img[data-avatar-image]")) {
  const update = () => { avatar.hidden = avatar.complete && !avatar.naturalWidth; };
  avatar.addEventListener("error", update);
  avatar.addEventListener("load", update);
  update();
}

// Source: alert_dialog dialog sheet
document.addEventListener("click", e => {
  if (e.target.matches("[data-open]")) e.target.nextElementSibling.showModal();
});
// Older browsers ignore the native dialog light-dismiss attribute.
for (const dialog of document.querySelectorAll('dialog[closedby="any"]')) {
  if ("closedBy" in dialog) continue;
  const outside = event => {
    const {left, right, top, bottom} = dialog.getBoundingClientRect();
    return event.target === dialog && (event.clientX < left || event.clientX >= right ||
      event.clientY < top || event.clientY >= bottom);
  };
  let startedOutside = false;
  dialog.addEventListener("pointerdown", event => { startedOutside = outside(event); });
  dialog.addEventListener("click", event => {
    if (startedOutside && outside(event)) dialog.close();
    startedOutside = false;
  });
}

// Source: button_group
document.addEventListener("click", e => {
  const segment = e.target.closest(".tf-button_group > button");
  if (segment)
    for (const b of segment.parentElement.querySelectorAll(":scope > button"))
      b.setAttribute("aria-pressed",String(b === segment));
});

// Source: menubar context_menu
document.addEventListener("menuaction", e => {
  let output = e.target.parentElement.querySelector("output");
  if (!output) {
    output = document.createElement("output");
    e.target.after(output);
  }
  output.textContent = e.detail.action + " selected";
});

// Source: breadcrumb
for (const root of document.querySelectorAll("[data-demo-breadcrumb]")) {
  root.addEventListener("click", event => {
    const link = event.target.closest("a");
    if (!link) return;
    event.preventDefault();
    const page = root.querySelector(link.hash);
    // Both pages share a grid cell so switching pages keeps the card height stable.
    for (const child of root.children) child.inert = child !== page;
    page.querySelector("h2").focus({ preventScroll: true });
  });
}

// Source: tabs
for (const root of document.querySelectorAll("[data-demo-tabs]")) {
  const tabs = [...root.querySelectorAll('[role="tab"]')];
  function select(active) {
    for (const tab of tabs) {
      const selected = tab === active;
      tab.setAttribute("aria-selected", String(selected));
      tab.setAttribute("aria-current", selected ? "page" : "false");
      tab.tabIndex = selected ? 0 : -1;
      document.getElementById(tab.getAttribute("aria-controls")).hidden = !selected;
    }
  }
  for (const [index, tab] of tabs.entries()) {
    tab.addEventListener("click", event => {
      event.preventDefault();
      select(tab);
    });
    tab.addEventListener("keydown", event => {
      const next = {
        ArrowRight: (index + 1) % tabs.length,
        ArrowLeft: (index + tabs.length - 1) % tabs.length,
        Home: 0,
        End: tabs.length - 1,
        " ": index,
      }[event.key];
      if (next === undefined) return;
      event.preventDefault();
      select(tabs[next]);
      tabs[next].focus();
    });
  }
}

// Source: field
const website = document.getElementById("field-website");
const websiteError = document.getElementById("website-error");
if (website && websiteError) {
  const validateWebsite = () => {
    const valid = website.validity.valid;
    websiteError.hidden = valid;
    website.setAttribute("aria-invalid", String(!valid));
    if (valid) website.removeAttribute("aria-describedby");
    else website.setAttribute("aria-describedby", websiteError.id);
  };
  website.addEventListener("input", validateWebsite);
  validateWebsite();
}
