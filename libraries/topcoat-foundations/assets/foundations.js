(() => {
  const all = (selector, root = document) => [...root.querySelectorAll(selector)];
  for (const input of all(".tf-checkbox[data-mixed]")) {
    input.indeterminate = true;
    input.form?.addEventListener("reset", () => queueMicrotask(() => input.indeterminate = true));
  }
  for (const group of all(".tf-radio_group")) {
    const {radioName, radioDefault, required} = group.dataset;
    for (const item of all('input[type="radio"]', group)) {
      if (item.closest(".tf-radio_group") !== group) continue;
      if (radioName) item.name = radioName;
      if (radioDefault) item.defaultChecked = item.value === radioDefault;
      if (required === "true") item.required = true;
    }
  }
  for (const group of all(".tf-checkbox_group")) {
    const min = Number(group.dataset.min);
    const max = Number(group.dataset.max) || Infinity;
    const controls = all('input[type="checkbox"]', group)
      .filter(item => item.closest(".tf-checkbox_group") === group);
    const parent = controls.find(item => item.hasAttribute("data-select-all"));
    const children = controls.filter(item => item !== parent);
    if (parent) parent.removeAttribute("name");
    if (group.dataset.name) for (const item of children) item.name = group.dataset.name;
    const enabled = () => children.filter(item => !item.matches(":disabled"));
    function sync() {
      const items = enabled();
      const count = items.filter(item => item.checked).length;
      if (parent) {
        parent.checked = count > 0 && count === items.length;
        parent.indeterminate = count > 0 && count < items.length;
      }
      const error = count < min ? "Choose at least " + min + "." :
        count > max ? "Choose at most " + max + "." : "";
      for (const item of children) item.setCustomValidity(item === items[0] ? error : "");
    }
    group.addEventListener("click", event => {
      const item = event.target;
      if (children.includes(item) && item.checked && enabled().filter(el => el.checked).length > max)
        event.preventDefault();
    });
    group.addEventListener("input", event => {
      if (!controls.includes(event.target)) return;
      if (event.target === parent) {
        const items = enabled();
        const selected = items.filter(el => el.checked).length;
        const clear = !parent.checked || selected >= max;
        let remaining = max - selected;
        for (const item of items) {
          if (clear) item.checked = false;
          else if (!item.checked && remaining > 0) {
            item.checked = true;
            remaining--;
          }
        }
      }
      sync();
    });
    group.form?.addEventListener("reset", () => queueMicrotask(sync));
    new MutationObserver(sync).observe(group, {subtree:true, attributes:true, attributeFilter:["disabled"]});
    sync();
  }
  for (const group of all(".tf-toggle_group")) {
    const items = () => all('input[type="checkbox"]', group)
      .filter(el => el.closest(".tf-toggle_group") === group);
    const required = group.dataset.required === "true";
    const multiple = group.dataset.multiple === "true";
    const enabled = () => items().filter(el => !el.matches(":disabled"));
    function tabStop(target) {
      for (const el of items()) el.tabIndex = el === target ? 0 : -1;
    }
    function sync(changed) {
      const inputs = enabled();
      const selected = changed?.checked ? changed : inputs.find(el => el.checked);
      if (!multiple && selected) {
        for (const el of inputs) if (el !== selected) el.checked = false;
      }
      if (required) {
        for (const el of items()) {
          el.setCustomValidity(!selected && el === inputs[0] ? "Select at least one option." : "");
        }
      }
      tabStop(changed || selected || inputs[0]);
    }
    group.addEventListener("focusin", event => {
      if (enabled().includes(event.target)) tabStop(event.target);
    });
    group.addEventListener("keydown", event => {
      if (event.altKey || event.ctrlKey || event.metaKey) return;
      const inputs = enabled();
      const index = inputs.indexOf(event.target);
      if (index < 0) return;
      const rtl = getComputedStyle(group).direction === "rtl";
      const keys = group.dataset.vertical === "true" ? ["ArrowUp", "ArrowDown"]
        : rtl ? ["ArrowRight", "ArrowLeft"] : ["ArrowLeft", "ArrowRight"];
      let next;
      if (event.key === "Home") next = 0;
      else if (event.key === "End") next = inputs.length - 1;
      else if (event.key === keys[0]) next = index - 1;
      else if (event.key === keys[1]) next = index + 1;
      else return;
      event.preventDefault();
      if (group.dataset.loop !== "false") next = (next + inputs.length) % inputs.length;
      inputs[next]?.focus();
    });
    group.addEventListener("click", event => {
      const inputs = enabled();
      if (required && inputs.includes(event.target) && !inputs.some(el => el.checked))
        event.preventDefault();
    });
    group.addEventListener("input", event => {
      if (enabled().includes(event.target)) sync(event.target);
    });
    new MutationObserver(() => sync()).observe(group, {
      subtree: true, childList: true, attributes: true, attributeFilter: ["disabled"],
    });
    items()[0]?.form?.addEventListener("reset", () => queueMicrotask(() => sync()));
    sync();
  }
  for (const root of all(".tf-toast")) {
    const panel = root.querySelector("[role=status] > div");
    const trigger = root.querySelector("[data-show-toast]");
    const showLabel = trigger.textContent;
    let timer;
    function dismiss() {
      clearTimeout(timer);
      trigger.textContent = showLabel;
      if (panel.contains(document.activeElement)) trigger.focus();
      panel.hidden = true;
    }
    function schedule() {
      clearTimeout(timer);
      if (!panel.hidden && +root.dataset.duration && !panel.matches(":hover, :focus-within"))
        timer = setTimeout(dismiss, +root.dataset.duration);
    }
    trigger.onclick = () => {
      if (!panel.hidden) return dismiss();
      panel.hidden = false;
      trigger.textContent = "Hide toast";
      schedule();
    };
    document.addEventListener("click", event => {
      if (!panel.hidden && !panel.contains(event.target) && !trigger.contains(event.target))
        dismiss();
    }, true);
    document.addEventListener("keydown", event => {
      if (event.key === "Escape" && !event.defaultPrevented && !panel.hidden) dismiss();
    });
    panel.querySelector("button").onclick = dismiss;
    panel.onmouseenter = panel.onfocusin = () => clearTimeout(timer);
    panel.onmouseleave = panel.onfocusout = () => queueMicrotask(schedule);
  }
  for (const input of all(".tf-range")) {
    const sync = () => input.parentElement.querySelector("output").value = input.value;
    input.addEventListener("input", sync);
    input.form?.addEventListener("reset", () => requestAnimationFrame(sync));
    sync();
    const scale = input.parentElement.querySelector(".tf-slider-labels");
    if (!scale || scale.children.length < 2) continue;
    const labels = [...scale.children];
    new ResizeObserver(() => {
      const spacing = Math.abs(labels[1].offsetLeft - labels[0].offsetLeft);
      if (!spacing) return;
      const width = Math.max(...labels.map(label => label.offsetWidth)) + 8;
      const stride = Math.ceil(width / spacing);
      const last = labels.length - 1;
      labels.forEach((label, index) => {
        const visible = index === 0 || index === last ||
          (index % stride === 0 && last - index >= stride);
        label.style.visibility = visible ? "" : "hidden";
      });
    }).observe(scale);
  }
  for (const input of all(".tf-input_otp")) {
    const boxes = input.nextElementSibling;
    if (!boxes?.matches(".tf-otp-boxes")) continue;
    const cells = [...boxes.querySelectorAll(":scope > span")];
    const excluded = new RegExp("[^" + (input.dataset.otpChars || "0-9") + "]", "g");
    const filterCode = text => text.replace(excluded, "").slice(0, cells.length);
    function render() {
      const start = input.selectionStart;
      const end = input.selectionEnd;
      cells.forEach((cell, i) => {
        cell.textContent = input.value[i] ?? input.placeholder[i] ?? "";
        cell.toggleAttribute("data-empty", i >= input.value.length);
        cell.toggleAttribute("data-active", i === Math.min(start, cells.length - 1));
        cell.toggleAttribute("data-selected", start <= i && i < end);
      });
    }
    function sync() {
      const clean = filterCode(input.value);
      if (clean !== input.value) {
        const caret = filterCode(input.value.slice(0, input.selectionStart)).length;
        input.value = clean;
        input.setSelectionRange(caret, caret);
      }
      render();
    }
    input.addEventListener("input", sync);
    input.addEventListener("focus", sync);
    input.addEventListener("selectionchange", render);
    input.addEventListener("keyup", render);
    input.addEventListener("click", event => {
      if (!event.detail) return;
      const index = cells.findIndex(cell => event.clientX <= cell.getBoundingClientRect().right);
      const start = Math.min(index < 0 ? cells.length : index, input.value.length);
      input.setSelectionRange(start, start + 1);
      render();
    });
    input.addEventListener("paste", event => {
      if (input.readOnly || !event.clipboardData) return;
      event.preventDefault();
      const code = filterCode(event.clipboardData.getData("text"));
      if (!code) return;
      if (code.length === cells.length) input.select();
      const room = cells.length - input.value.length + input.selectionEnd - input.selectionStart;
      if (!room) return;
      input.setRangeText(code.slice(0, room), input.selectionStart, input.selectionEnd, "end");
      input.dispatchEvent(new Event("input", { bubbles:true }));
    });
    input.form?.addEventListener("reset", () => requestAnimationFrame(sync));
    window.addEventListener("pageshow", sync);
    sync();
    boxes.hidden = false;
    input.parentElement.dataset.ready = "";
  }
  for (const root of all(".tf-carousel")) {
    const slides = [...root.querySelector("[data-slides]").children];
    const controls = root.querySelector("[data-controls]");
    controls.hidden = slides.length < 2;
    if (!slides.length) continue;
    let index = 0;
    function move(step) {
      index = (index + step + slides.length) % slides.length;
      slides.forEach((slide,i) => slide.hidden = i !== index);
      controls.querySelector("span").textContent = (index+1) + " / " + slides.length;
    }
    for (const button of all("[data-step]", controls))
      button.onclick = () => move(Number(button.dataset.step));
    controls.onkeydown = e => {
      if (["ArrowLeft","ArrowRight"].includes(e.key)) {
        e.preventDefault();
        move((e.key === "ArrowRight" ? 1 : -1) * (getComputedStyle(root).direction === "rtl" ? -1 : 1));
      }
    };
    move(0);
  }
  for (const root of all(".tf-menubar,.tf-context_menu")) {
    const triggers = all("[aria-haspopup=menu]",root);
    const bar = root.matches(".tf-menubar");
    for (const [i,trigger] of triggers.entries()) {
      const menu = trigger.nextElementSibling;
      const items = [...menu.children];
      const opened = () => menu.matches(":popover-open");
      function open(event, last = false) {
        if (!items.length) return;
        if (!opened()) menu.showPopover();
        const rect = trigger.getBoundingClientRect();
        const pointer = event?.type === "contextmenu" && event.button === 2;
        const x = pointer ? event.clientX : rect.left;
        let y = pointer ? event.clientY : rect.bottom;
        if (bar) {
          const below = rect.bottom + 10;
          const above = rect.top - 10 - menu.offsetHeight;
          y = below + menu.offsetHeight > innerHeight && above >= 0 ? above : below;
        }
        menu.style.left = Math.max(0,Math.min(x,innerWidth-menu.offsetWidth)) + "px";
        menu.style.top = Math.max(0,Math.min(y,innerHeight-menu.offsetHeight)) + "px";
        items.at(last ? -1 : 0).focus();
      }
      menu.ontoggle = () => trigger.setAttribute("aria-expanded", String(opened()));
      trigger.onclick = e => opened() ? menu.hidePopover() : open(e);
      if (!bar) trigger.oncontextmenu = e => { e.preventDefault(); open(e); };
      trigger.onfocus = () => {
        if (bar) triggers.forEach(t => t.tabIndex = t === trigger ? 0 : -1);
      };
      trigger.onkeydown = menu.onkeydown = e => {
        const k = e.key;
        const inside = menu.contains(e.target);
        if (k === "Escape" && opened()) {
          menu.hidePopover();
          trigger.focus();
        } else if (k === "Tab") {
          if (opened()) { menu.hidePopover(); trigger.focus(); }
          return;
        } else if (bar && ["ArrowLeft","ArrowRight"].includes(k)) {
          const delta = (k === "ArrowRight" ? 1 : -1) * (getComputedStyle(root).direction === "rtl" ? -1 : 1);
          const next = triggers.at((i+delta)%triggers.length);
          next.focus();
          if (inside) next.click();
        } else if (k === "Home" || k === "End") {
          (inside ? items : triggers).at(k === "Home" ? 0 : -1)?.focus();
        } else if (k === "ArrowDown" || k === "ArrowUp") {
          if (inside) items.at((items.indexOf(e.target)+(k==="ArrowDown"?1:-1))%items.length).focus();
          else open(e,k === "ArrowUp");
        } else return;
        e.preventDefault();
      };
      for (const item of items) item.onclick = () => {
        menu.hidePopover();
        trigger.focus();
        root.dispatchEvent(new CustomEvent("menuaction", {
          bubbles:true, detail:{ menu:trigger.textContent, action:item.textContent }
        }));
      };
    }
  }
})();
