(() => {
  const gallery = document.querySelector(".fb-gallery");
  const search = gallery.querySelector(".fb-tools input[type=search]");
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

// Source: button
for (const save of document.querySelectorAll("button[data-save]")) {
  save.onclick = () => {
    save.disabled = true;
    save.setAttribute("aria-busy", "true");
    save.firstElementChild.hidden = false;
    save.lastElementChild.textContent = "Saving…";
    setTimeout(() => {
      save.firstElementChild.hidden = true;
      save.lastElementChild.textContent = "Saved";
      save.removeAttribute("aria-busy");
      setTimeout(() => {
        save.lastElementChild.textContent = "Save draft";
        save.disabled = false;
      }, 900);
    }, 1200);
  };
}

// Source: button_group
for (const group of document.querySelectorAll(".tf-button_group")) {
  const output = group.querySelector("output");
  const zoom = group.querySelector('[data-zoom="0"]');
  // Keep clipboard actions inside the sample.
  let clipboard = "Sample text";
  group.addEventListener("click", event => {
    const button = event.target.closest("button");
    if (!button || button.closest(".tf-button_group") !== group) return;
    if (button.hasAttribute("data-page-step")) {
      const page = parseInt(output.value, 10) + Number(button.dataset.pageStep);
      output.value = page + " / 5";
      group.firstElementChild.disabled = page === 1;
      group.lastElementChild.disabled = page === 5;
    }
    if (button.hasAttribute("data-zoom")) {
      const step = Number(button.dataset.zoom);
      const value = step ? parseInt(zoom.textContent, 10) + step : 100;
      zoom.textContent = value + "%";
      group.firstElementChild.disabled = value >= 200;
      group.lastElementChild.disabled = value <= 10;
    }
    if (button.dataset.edit) {
      const text = group.parentElement.querySelector("[data-clip]");
      if (button.dataset.edit === "paste") text.value = clipboard;
      else if (text.value) {
        clipboard = text.value;
        if (button.dataset.edit === "cut") text.value = "";
      }
    }
    if (button.hasAttribute("data-export")) {
      const json = group.querySelector("select").value === "JSON";
      const link = document.createElement("a");
      link.download = json ? "projects.json" : "projects.csv";
      link.href = URL.createObjectURL(new Blob([json ? JSON.stringify([{project:"Atlas"}]) : "project\nAtlas\n"],
        {type:json ? "application/json" : "text/csv"}));
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    }
    if (button.hasAttribute("data-reset-filter")) {
      const checkbox = document.querySelector("#project-filters input");
      checkbox.checked = false;
      checkbox.dispatchEvent(new Event("change", {bubbles:true}));
    }
  });
}
for (const form of document.querySelectorAll("[data-project-search]")) {
  form.onsubmit = event => {
    event.preventDefault();
    const query = form.querySelector("input").value.trim().toLowerCase();
    const matches = ["Atlas", "Studio", "North"].filter(name => name.toLowerCase().includes(query));
    form.querySelector("output").value = matches.join(", ") || "No matches";
  };
}
for (const filter of document.querySelectorAll("#project-filters input")) {
  filter.onchange = () => {
    document.querySelector('[popovertarget="project-filters"]').textContent =
      filter.checked ? "Filters (1)" : "Filters";
  };
}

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

// Source: input_group
for (const group of document.querySelectorAll(".tf-input_group")) {
  const control = group.querySelector("input, textarea");
  const clear = group.querySelector("[data-clear-filter], [data-clear-notes]");
  if (clear) clear.onclick = () => {
    control.value = "";
    control.dispatchEvent(new Event("input", { bubbles: true }));
    control.focus();
  };

  const check = group.querySelector("[data-check-user]");
  if (check) {
    const spinner = group.querySelector("[data-spinner]");
    const result = group.querySelector("[data-result]");
    let pending;
    function finish(message) {
      clearTimeout(pending);
      spinner.hidden = true;
      check.disabled = !control.value.trim();
      group.removeAttribute("aria-busy");
      result.textContent = message;
    }
    control.addEventListener("input", () => finish(""));
    check.onclick = () => {
      result.textContent = "";
      check.disabled = true;
      spinner.hidden = false;
      group.setAttribute("aria-busy", "true");
      // Simulated availability check. Editing cancels the previous result.
      const name = control.value.trim().toLowerCase();
      pending = setTimeout(() => finish(name === "admin" ? "Taken" : "Available"), 1200);
    };
  }

  const phone = group.querySelector("[data-phone]");
  if (phone) {
    phone.addEventListener("input", () => {
      const digits = text => text.replace(/\D/g, "");
      let raw = digits(phone.value);
      let position = digits(phone.value.slice(0, phone.selectionStart)).length;
      if (raw.length === 11 && raw.startsWith("1")) {
        raw = raw.slice(1);
        position--;
      }
      raw = raw.slice(0, 10);
      const formatted = raw.length <= 3 ? raw :
        "(" + raw.slice(0, 3) + ") " + raw.slice(3, 6) + (raw.length > 6 ? "-" + raw.slice(6) : "");
      phone.value = formatted;
      let caret = 0;
      while (caret < formatted.length && position > 0) {
        if (/\d/.test(formatted[caret++])) position--;
      }
      phone.setSelectionRange(caret, caret);
    });
  }

  const money = group.querySelector("[data-money]");
  if (money) {
    money.onfocus = () => {
      money.value = money.value.replaceAll(",", "");
      money.select();
    };
    money.oninput = () => money.removeAttribute("aria-invalid");
    money.onblur = () => {
      const value = money.value.trim().replace(/^\$/, "").replace(/^\.(?=\d)/, "0.");
      if (!value) return;
      if (!/^(?:\d+|\d{1,3}(?:,\d{3})+)(?:\.\d{0,2})?$/.test(value)) {
        money.setAttribute("aria-invalid", "true");
        return;
      }
      const [whole, cents = ""] = value.split(".");
      money.value = BigInt(whole.replaceAll(",", "")).toLocaleString("en-US") + "." + cents.padEnd(2, "0");
    };
  }

  for (const button of group.querySelectorAll("[data-step]")) {
    const step = Number(button.dataset.step);
    button.onclick = () => {
      control.stepUp(step);
      control.dispatchEvent(new Event("input", { bubbles: true }));
      control.dispatchEvent(new Event("change", { bubbles: true }));
    };
    const sync = () => {
      button.disabled = step < 0 ? control.valueAsNumber <= Number(control.min)
        : control.valueAsNumber >= Number(control.max);
    };
    control.addEventListener("input", sync);
    sync();
  }
}
