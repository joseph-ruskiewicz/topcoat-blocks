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

// Source: alert_dialog dialog sheet
document.addEventListener("click", e => {
  if (e.target.matches("[data-open]")) {
    const dialog = e.target.nextElementSibling;
    if (dialog.nextElementSibling?.matches("output")) dialog.nextElementSibling.value = "";
    dialog.returnValue = "";
    dialog.showModal();
  }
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

// Source: alert_dialog
for (const dialog of document.querySelectorAll('dialog[role="alertdialog"]')) {
  dialog.addEventListener("cancel", () => dialog.returnValue = "cancel");
  dialog.addEventListener("close", () => {
    const result = dialog.nextElementSibling;
    if (result?.matches("output"))
      result.value = dialog.returnValue === "confirm" ? "Confirmed" : "Canceled";
  });
}

// Source: card
for (const button of document.querySelectorAll("[data-plan]")) {
  button.onclick = () => {
    const amounts = {details:"Includes 8 seats and shared storage.",monthly:"$24 per month",year:"$240 per year"};
    button.closest("[data-plan-card]").querySelector("output").value = amounts[button.dataset.plan];
  };
}

// Source: empty
for (const button of document.querySelectorAll("[data-reset-search]")) {
  button.onclick = () => {
    const root = button.closest("[data-project-results]");
    const input = root.querySelector("input");
    input.value = "";
    input.focus();
    const update = () => {
      root.querySelector(".tf-empty").hidden = !input.value;
      root.querySelector("output").hidden = !!input.value;
    };
    input.oninput = update;
    update();
  };
}
for (const button of document.querySelectorAll("[data-invite]"))
  button.onclick = () => button.closest(".tf-empty").querySelector("output").value = "Invitation preview ready";

// Source: item
for (const button of document.querySelectorAll("[data-follow],[data-pin]")) {
  const initial = button.textContent;
  button.onclick = () => {
    const pressed = button.ariaPressed !== "true";
    button.ariaPressed = String(pressed);
    button.textContent = pressed ? (button.hasAttribute("data-pin") ? "Pinned" : "Following") : initial;
  };
}

// Source: slider
for (const form of document.querySelectorAll("[data-range-form]")) {
  const result = form.lastElementChild;
  form.onsubmit = e => {
    e.preventDefault();
    const data = new FormData(form);
    result.value = "$" + data.get("low") + " – $" + data.get("high");
  };
  form.onreset = () => result.value = "";
}

// Source: toast
for (const button of document.querySelectorAll("[data-save-demo]")) {
  const region = document.getElementById("save-result");
  const show = (kind,message) => region.dispatchEvent(new CustomEvent("toastshow",{detail:{kind,message}}));
  let timer;
  region.addEventListener("toastdismiss", () => clearTimeout(timer));
  button.onclick = () => {
    show("loading","Saving draft…");
    const kind = button.dataset.saveDemo;
    timer = setTimeout(() => show(kind,kind === "success" ? "Draft saved" : "Could not save draft"),1200);
  };
}
document.addEventListener("toastaction", e => {
  if (e.detail.action === "Undo" && e.target.nextElementSibling?.matches("output")) e.target.nextElementSibling.value = "Draft restored";
});

// Source: alert
for (const root of document.querySelectorAll("[data-notice]")) {
  const show = root.querySelector("[aria-controls]");
  const notice = document.getElementById(show.getAttribute("aria-controls"));
  show.onclick = () => {
    notice.hidden = false;
    show.ariaExpanded = "true";
  };
  notice.querySelector("button").onclick = () => {
    notice.hidden = true;
    show.ariaExpanded = "false";
    show.focus();
  };
}

// Source: breadcrumb
for (const item of document.querySelectorAll("[data-crumb]")) {
  item.onclick = () => {
    const nav = item.closest("nav");
    nav.querySelector("[aria-current]").textContent = item.dataset.crumb;
    nav.nextElementSibling.value = "Viewing " + item.dataset.crumb;
  };
}

// Source: collapsible
for (const root of document.querySelectorAll("[data-settings]")) {
  const control = root.querySelector("button"), details = root.querySelector("details");
  control.onclick = () => details.open = !details.open;
  details.ontoggle = () => {
    control.ariaExpanded = String(details.open);
    control.textContent = details.open ? "Hide settings" : "Show settings";
  };
}

// Source: dialog
for (const name of document.querySelectorAll('dialog input[name="name"]')) {
  const dialog = name.closest("dialog");
  // Keep keyboard navigation in the form even when hosted in an iframe.
  const save = name.form.querySelector('[value="save"]');
  dialog.addEventListener("keydown", event => {
    if (event.key !== "Tab") return;
    const first = event.shiftKey ? save : name;
    const last = event.shiftKey ? name : save;
    if (event.target === last) {
      event.preventDefault();
      first.focus();
    }
  });
  dialog.addEventListener("close", () => {
    if (dialog.returnValue === "save") {
      dialog.nextElementSibling.value = "Saved locally for " + name.value;
      for (const input of name.form.querySelectorAll("input")) input.defaultValue = input.value;
    } else {
      name.form.reset();
      dialog.nextElementSibling.value = "Changes discarded";
    }
  });
}

// Source: kbd
for (const button of document.querySelectorAll("[data-command-key]")) {
  const search = button.nextElementSibling;
  button.onclick = () => {
    search.hidden = false;
    search.focus();
  };
  document.addEventListener("keydown", e => {
    if (!button.getClientRects().length || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key === "/" && !e.target.closest("input,textarea,[contenteditable]")) {
      e.preventDefault();
      button.click();
    } else if (e.key === "Escape" && e.target === search) {
      search.hidden = true;
      button.focus();
    }
  });
}
for (const button of document.querySelectorAll('[aria-describedby="save-keys"]')) {
  button.onclick = () => button.textContent = "Draft saved";
  button.onkeydown = e => {
    if (e.ctrlKey && e.key.toLowerCase() === "s") {
      e.preventDefault();
      button.click();
    }
  };
}

// Source: pagination
for (const nav of document.querySelectorAll("[data-pager]")) {
  const pages = [...nav.querySelectorAll("[data-page]")];
  nav.addEventListener("click", e => {
    const link = e.target.closest("a");
    if (!link) return;
    e.preventDefault();
    if (!link.hasAttribute("href")) return;
    const current = nav.querySelector("[aria-current]");
    const next = pages[Number(link.dataset.page || Number(current.dataset.page) + Number(link.dataset.move)) - 1];
    if (!next) return;
    [current.className,next.className] = [next.className,current.className];
    current.removeAttribute("aria-current");
    next.setAttribute("aria-current","page");
    for (const arrow of nav.querySelectorAll("[data-move]")) {
      const target = Number(next.dataset.page) + Number(arrow.dataset.move);
      if (target < 1 || target > pages.length) {
        arrow.removeAttribute("href");
        arrow.ariaDisabled = "true";
        if (arrow === link) next.focus();
      } else {
        arrow.href = "#page-" + target;
        arrow.removeAttribute("aria-disabled");
        arrow.removeAttribute("tabindex");
      }
    }
    nav.nextElementSibling.value = "Page " + next.dataset.page + " of " + pages.length;
  });
}

// Source: popover
for (const form of document.querySelectorAll("[data-rename]")) {
  const panel = form.closest("[popover]");
  const trigger = document.querySelector('button[popovertarget="' + panel.id + '"]');
  const output = panel.parentElement.nextElementSibling;
  panel.addEventListener("beforetoggle", e => {
    if (e.newState === "open") form.elements.project.value = output.value;
  });
  form.onsubmit = e => {
    e.preventDefault();
    output.value = form.elements.project.value;
    panel.hidePopover();
    trigger.focus();
  };
}

// Source: progress
for (const root of document.querySelectorAll("[data-transfer]")) {
  const progress = root.querySelector("progress"), button = root.querySelector("button");
  button.onclick = () => {
    progress.value = progress.value === progress.max ? 0 : progress.value + 25;
    const done = progress.value === progress.max;
    root.querySelector("output").value = done ? "Complete · 100%" : progress.value + "%";
    button.textContent = done ? "Reset" : "Advance 25%";
  };
}

// Source: sidebar
for (const root of document.querySelectorAll("[data-demo-sidebar]")) {
  const trigger = root.querySelector('[data-sidebar="trigger"]');
  const aside = root.querySelector("aside"), drawer = aside.querySelector("dialog");
  const mobile = root.dataset.demoSidebar === "mobile";
  const setOpen = open => {
    trigger.ariaExpanded = String(open);
    aside.dataset.state = open ? "expanded" : "collapsed";
    aside.dataset.collapsible = open ? "" : mobile ? "offcanvas" : "icon";
  };
  const toggle = () => {
    if (!mobile) setOpen(aside.dataset.state !== "expanded");
    else if (drawer.open) drawer.close();
    else {
      drawer.showModal();
      setOpen(true);
    }
  };
  trigger.onclick = toggle;
  if (mobile) {
    setOpen(false);
    drawer.addEventListener("close", () => {
      setOpen(false);
      trigger.focus();
    });
  }
  document.addEventListener("keydown", e => {
    if (root.getClientRects().length && !e.repeat && e.altKey && e.code === "KeyB") {
      e.preventDefault();
      toggle();
    }
  });
}

// Source: table
for (const button of document.querySelectorAll("[data-invoice]")) {
  button.onclick = () => {
    const row = button.closest("tr");
    button.closest("[role=region]").nextElementSibling.value =
      button.dataset.invoice + " · " + row.querySelector("td").textContent;
  };
}

// Source: textarea
for (const form of document.querySelectorAll("[data-message-form]")) {
  form.onsubmit = e => {
    e.preventDefault();
    form.querySelector("output").value = form.elements.message.value;
  };
}

// Source: kbd
for (const input of document.querySelectorAll("[data-search-shortcut]")) {
  document.addEventListener("keydown", e => {
    if (e.key !== "/" || !input.getClientRects().length || e.ctrlKey || e.metaKey || e.altKey ||
        e.target.closest("input,textarea,[contenteditable]")) return;
    e.preventDefault();
    input.focus();
  });
}
