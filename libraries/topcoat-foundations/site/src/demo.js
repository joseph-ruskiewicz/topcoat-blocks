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
