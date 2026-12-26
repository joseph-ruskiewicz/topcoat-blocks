(() => {
  const all = (selector, root = document) => [...root.querySelectorAll(selector)];
  for (const root of all(".tf-tooltip,.tf-hover_card,.tf-navigation_menu")) {
    const panel = root.querySelector(":scope > [data-floating-panel]");
    if (!panel) continue;
    const trigger = root.querySelector(":scope > :is(button,a,[tabindex])");
    const nav = root.classList.contains("tf-navigation_menu");
    const update = () => {
      if (nav && trigger) {
        const focused = root.querySelector(":focus-visible") ||
          (matchMedia("(pointer: coarse)").matches && root.matches(":focus-within"));
        trigger.ariaExpanded = String(!panel.hidden && !!(focused || root.matches(":hover")));
      }
    };
    function reopen() {
      panel.hidden = false;
      update();
    }
    root.addEventListener("pointerenter", reopen);
    root.addEventListener("pointerleave", update);
    root.addEventListener("focusin", e => {
      if (!root.contains(e.relatedTarget)) reopen();
      else update();
    });
    root.addEventListener("focusout", () => queueMicrotask(update));
    trigger?.addEventListener("click", reopen);
    update();
    document.addEventListener("keydown", e => {
      if (e.key !== "Escape" || e.defaultPrevented || panel.hidden) return;
      if (!root.matches(":hover,:focus-within") || !panel.checkVisibility({visibilityProperty:true})) return;
      e.preventDefault();
      if (panel.contains(document.activeElement)) trigger?.focus({preventScroll:true});
      panel.hidden = true;
      update();
    });
  }
  for (const trigger of all(".tf-dropdown_menu")) {
    const menu = trigger.popoverTargetElement;
    if (!menu?.hasAttribute("data-menu-panel")) continue;
    const parent = trigger.closest("[data-menu-panel]");
    const opened = () => menu.matches(":popover-open");
    const items = () => all("[data-menu-item],[data-menu-trigger]", menu)
      .filter(item => item.closest("[data-menu-panel]") === menu);
    const enabled = () => items().filter(item =>
      !item.matches(":disabled,[aria-disabled=true]") && item.checkVisibility({visibilityProperty:true}));
    trigger.setAttribute("aria-haspopup", "menu");
    trigger.setAttribute("aria-controls", menu.id);
    trigger.ariaExpanded = String(opened());
    menu.setAttribute("role", "menu");
    if (!menu.hasAttribute("aria-label") && !menu.hasAttribute("aria-labelledby")) {
      if (!trigger.id) trigger.id = menu.id + "-trigger";
      menu.setAttribute("aria-labelledby", trigger.id);
    }
    for (const item of items()) {
      if (!item.hasAttribute("role")) item.setAttribute("role", "menuitem");
      item.tabIndex = -1;
    }
    menu.addEventListener("beforetoggle", e => {
      trigger.ariaExpanded = String(e.newState === "open");
    });
    menu.addEventListener("toggle", e => {
      if (e.newState === "open" && document.activeElement === trigger)
        enabled()[0]?.focus();
    });
    function open(last) {
      if (!opened()) menu.showPopover({source:trigger});
      enabled().at(last ? -1 : 0)?.focus();
    }
    const rtl = () => getComputedStyle(trigger).direction === "rtl";
    trigger.addEventListener("keydown", e => {
      if (e.altKey || e.ctrlKey || e.metaKey) return;
      const arrow = parent ? e.key === (rtl() ? "ArrowLeft" : "ArrowRight")
        : ["ArrowDown","ArrowUp"].includes(e.key);
      if (!arrow && e.key !== "Enter" && e.key !== " ") return;
      e.preventDefault();
      open(e.key === "ArrowUp");
    });
    menu.addEventListener("keydown", e => {
      if (e.defaultPrevented || e.target.closest("[data-menu-panel]") !== menu) return;
      if (e.key === "Escape" || (parent && e.key === (rtl() ? "ArrowRight" : "ArrowLeft"))) {
        e.preventDefault();
        menu.hidePopover();
        trigger.focus();
        return;
      }
      if (e.key === "Tab") {
        let outer = menu;
        while (outer.parentElement.closest("[data-menu-panel]"))
          outer = outer.parentElement.closest("[data-menu-panel]");
        outer.hidePopover();
        return;
      }
      const list = enabled();
      const index = list.indexOf(e.target);
      const next = {ArrowDown:index+1, ArrowUp:index-1, Home:0, End:-1}[e.key];
      if (next === undefined || !list.length) return;
      e.preventDefault();
      list[(next + list.length) % list.length].focus();
    });
  }
  for (const root of all(".tf-tabs")) {
    const list = root.querySelector(':scope > [role="tablist"]');
    if (!list) continue;
    const tabs = all('[role="tab"]', list).filter(tab => tab.closest('[role="tablist"]') === list);
    const panel = tab => document.getElementById(tab.getAttribute("aria-controls") || "");
    if (!tabs.length || !tabs.every(tab => panel(tab)?.closest(".tf-tabs") === root)) continue;
    const enabled = () => tabs.filter(tab => !tab.matches(":disabled,[aria-disabled=true],[hidden]"));
    function select(active, notify = true) {
      const changed = active.ariaSelected !== "true";
      for (const tab of tabs) {
        const selected = tab === active;
        tab.ariaSelected = String(selected);
        tab.removeAttribute("aria-current");
        tab.tabIndex = selected ? 0 : -1;
        panel(tab).hidden = !selected;
      }
      if (notify && changed) active.dispatchEvent(new CustomEvent("tabchange", {bubbles:true}));
    }
    const initial = enabled().find(tab => tab.matches('[aria-selected=true],[aria-current=page]')) || enabled()[0];
    if (initial) select(initial, false);
    for (const tab of tabs) {
      tab.addEventListener("click", e => {
        e.preventDefault();
        if (enabled().includes(tab)) select(tab);
      });
      tab.addEventListener("keydown", e => {
        if (e.altKey || e.ctrlKey || e.metaKey) return;
        const choices = enabled();
        const index = choices.indexOf(tab);
        if (index < 0) return;
        const vertical = list.ariaOrientation === "vertical";
        const step = !vertical && getComputedStyle(list).direction === "rtl" ? -1 : 1;
        const next = {
          [vertical ? "ArrowDown" : "ArrowRight"]: index + step,
          [vertical ? "ArrowUp" : "ArrowLeft"]: index - step,
          Home:0, End:-1, " ":index, Enter:index,
        }[e.key];
        if (next === undefined) return;
        e.preventDefault();
        const active = choices[(next + choices.length) % choices.length];
        select(active);
        active.focus();
      });
    }
  }
  for (const root of all(".tf-picker")) {
    const control = root.querySelector("[data-control]");
    const editor = control.querySelector("[role=combobox]");
    const search = editor.tagName === "INPUT";
    const clear = control.querySelector("[data-clear]");
    const tags = control.querySelector("[data-tags]");
    const list = root.querySelector("[role=listbox]");
    const field = root.querySelector("[data-form]");
    const many = field.multiple;
    const inline = root.dataset.inline === "true";
    const rows = all("[role=option]", list);
    const prefix = list.querySelector("[data-trigger]");
    const id = "picker-" + all(".tf-picker").indexOf(root);
    list.id = id;
    editor.setAttribute("aria-controls", id);
    if (prefix && !search) {
      const placeholder = editor.querySelector("[data-placeholder]");
      if (prefix.querySelector("[data-value]")) {
        prefix.querySelector("[data-value]").dataset.placeholder = placeholder.dataset.placeholder;
        editor.replaceChildren(...prefix.childNodes);
      } else editor.prepend(...prefix.childNodes);
      prefix.remove();
    }
    const display = editor.querySelector("[data-value]");
    if (!many) field.add(new Option("", "", true, true));
    rows.forEach((row, i) => {
      row.id = id + "-" + i;
      const {value, label} = row.dataset;
      if (!row.childElementCount && !row.textContent.trim()) row.textContent = label;
      const checked = field.dataset.selected ? field.dataset.selected === value : row.ariaSelected === "true";
      const option = new Option(label, value, checked, checked);
      option.disabled = row.ariaDisabled === "true";
      field.add(option);
    });
    const option = row => field.options[rows.indexOf(row) + (many ? 0 : 1)];
    const selected = () => rows.filter(row => option(row).selected);
    const available = () => rows.filter(row => !row.hidden && !option(row).disabled);
    const opened = () => inline || list.matches(":popover-open");
    let active = null, buffer = "", timer;
    function highlight(row, scroll = true) {
      active?.removeAttribute("data-active");
      active = row;
      if (!active) return editor.removeAttribute("aria-activedescendant");
      active.dataset.active = "";
      editor.setAttribute("aria-activedescendant", active.id);
      if (scroll && opened()) {
        const top = row.getBoundingClientRect().top - list.getBoundingClientRect().top;
        if (top < 0) list.scrollTop += top - 5;
        else if (top + row.offsetHeight > list.clientHeight)
          list.scrollTop += top + row.offsetHeight - list.clientHeight + 5;
      }
    }
    function filter(query) {
      const text = query.trim().toLocaleLowerCase();
      for (const row of rows)
        row.hidden = ![row.dataset.label, row.dataset.keywords, row.textContent].join(" ").toLocaleLowerCase().includes(text);
      for (const group of all("[role=group]", list))
        group.hidden = !group.querySelector('[role=option]:not([hidden])');
      const empty = list.querySelector("[data-empty]");
      if (empty) empty.hidden = rows.some(row => !row.hidden);
    }
    function paint() {
      const chosen = selected();
      for (const row of rows) row.ariaSelected = String(option(row).selected);
      root.dataset.empty = String(!chosen.length);
      if (clear) clear.hidden = !chosen.length && !(search && editor.value);
      if (display) display.textContent = chosen[0]?.dataset.label || display.dataset.placeholder;
      if (many) {
        tags.replaceChildren();
        for (const row of chosen) {
          const tag = document.createElement("button");
          tag.type = "button";
          tag.disabled = editor.disabled || option(row).disabled;
          tag.textContent = row.dataset.label + " ×";
          tag.setAttribute("aria-label", "Remove " + row.dataset.label);
          tag.onclick = () => choose(row);
          tags.append(tag);
        }
      }
    }
    function restore() {
      if (search) editor.value = many ? "" : selected()[0]?.dataset.label || "";
      filter("");
      paint();
      highlight(null);
    }
    function position() {
      if (inline || !opened()) return;
      const box = control.getBoundingClientRect();
      if (!box.width) return close();
      const above = box.top - 10, below = innerHeight - box.bottom - 10;
      const up = above > below && below < 200;
      const align = root.dataset.alignItem === "true" && selected().length;
      list.style.width = Math.min(box.width, innerWidth - 16) + "px";
      list.style.maxHeight = Math.min(260, Math.max(48, align ? innerHeight - 16 : up ? above : below)) + "px";
      list.style.left = Math.max(8, Math.min(innerWidth - list.offsetWidth - 8, box.left)) + "px";
      let top = up ? box.top - list.offsetHeight - 5 : box.bottom + 5;
      if (align) {
        const row = selected()[0];
        top = box.top - (row.getBoundingClientRect().top - list.getBoundingClientRect().top);
      }
      list.style.top = Math.max(6, Math.min(innerHeight - list.offsetHeight - 6, top)) + "px";
    }
    function outside(event) {
      if (!root.contains(event.target)) close();
    }
    function open() {
      if (editor.matches(":disabled")) return;
      if (!opened()) {
        list.showPopover();
        editor.ariaExpanded = "true";
        document.addEventListener("pointerdown", outside, true);
        window.addEventListener("blur", close);
        window.addEventListener("resize", position);
        window.addEventListener("scroll", position, true);
        position();
      }
      if (!active) highlight(available().find(row => option(row).selected) ||
        (root.dataset.auto === "false" ? null : available()[0]));
    }
    function close() {
      if (!inline && opened()) {
        document.removeEventListener("pointerdown", outside, true);
        window.removeEventListener("blur", close);
        window.removeEventListener("resize", position);
        window.removeEventListener("scroll", position, true);
        list.hidePopover();
        editor.ariaExpanded = "false";
      }
      restore();
    }
    function commit() {
      restore();
      field.dispatchEvent(new Event("input", {bubbles:true}));
      field.dispatchEvent(new Event("change", {bubbles:true}));
      if (field.validity.valid && editor.dataset.validation !== undefined) {
        editor.ariaInvalid = "false";
        delete editor.dataset.validation;
      }
    }
    function choose(row) {
      if (!row || option(row).disabled || editor.matches(":disabled")) return;
      option(row).selected = !many || !option(row).selected;
      commit();
      editor.focus({preventScroll:true});
      if (!many) close();
      else if (opened()) { position(); highlight(row); }
    }
    list.addEventListener("mousedown", e => e.preventDefault());
    list.addEventListener("pointermove", e => {
      const row = e.target.closest("[role=option]");
      if (row && !option(row).disabled) highlight(row, false);
    });
    list.addEventListener("click", e => choose(e.target.closest("[role=option]")));
    editor.addEventListener("click", () => {
      if (!search && opened()) return close();
      open();
      if (search && !many && editor.value === selected()[0]?.dataset.label) editor.select();
    });
    control.querySelector("[data-expand]")?.addEventListener("click", () => {
      editor.focus();
      if (opened()) close(); else open();
    });
    control.addEventListener("mousedown", e => {
      if (e.target.closest("button") && e.target.closest("button") !== editor) e.preventDefault();
    });
    clear?.addEventListener("click", () => {
      for (const row of rows) if (!option(row).disabled) option(row).selected = false;
      if (!many) field.value = "";
      commit();
      editor.focus();
    });
    if (search) editor.addEventListener("input", () => {
      filter(editor.value);
      if (clear) clear.hidden = !editor.value && !selected().length;
      open();
      highlight(root.dataset.auto === "false" ? null : available()[0]);
      position();
    });
    editor.addEventListener("keydown", e => {
      if (e.isComposing || e.ctrlKey || e.metaKey) return;
      if (e.key === "Escape" && opened()) {
        e.preventDefault();
        e.stopPropagation();
        close();
      } else if (e.key === "Tab") {
        close();
      } else if (["ArrowDown","ArrowUp"].includes(e.key) || (!search && ["Home","End"].includes(e.key))) {
        e.preventDefault();
        const prev = opened() ? active : null;
        open();
        const items = available();
        const i = items.indexOf(prev);
        if (e.key === "Home") highlight(items[0]);
        else if (e.key === "End") highlight(items.at(-1));
        else if (i < 0) highlight(items.find(row => option(row).selected) ||
          (e.key === "ArrowDown" ? items[0] : items.at(-1)));
        else highlight(items[(i + (e.key === "ArrowDown" ? 1 : -1) + items.length) % items.length]);
      } else if (e.key === "Enter" || (!search && e.key === " ")) {
        e.preventDefault();
        if (opened()) choose(active); else open();
      } else if (many && e.key === "Backspace" && !editor.value) {
        choose(selected().filter(row => !option(row).disabled).at(-1));
      } else if (!search && e.key.length === 1 && !e.altKey) {
        clearTimeout(timer);
        buffer += e.key.toLocaleLowerCase();
        timer = setTimeout(() => buffer = "", 650);
        open();
        highlight(available().find(row => row.dataset.label.toLocaleLowerCase().startsWith(buffer)));
      }
    });
    root.addEventListener("focusout", e => {
      if (!root.contains(e.relatedTarget)) queueMicrotask(() => {
        if (!root.contains(document.activeElement)) close();
      });
    });
    field.addEventListener("invalid", e => {
      e.preventDefault();
      if (editor.ariaInvalid !== "true") editor.dataset.validation = "";
      editor.ariaInvalid = "true";
      editor.focus();
    });
    field.form?.addEventListener("reset", () => queueMicrotask(() => {
      if (editor.dataset.validation !== undefined) {
        editor.ariaInvalid = "false";
        delete editor.dataset.validation;
      }
      close();
    }));
    restore();
  }
  for (const root of all(".tf-calendar")) {
    // Calendar dates use UTC arithmetic to avoid daylight-saving offsets.
    const d = root.dataset;
    const day = 86400000;
    const date = iso => new Date(iso + "T00:00:00Z");
    const iso = dt => dt.toISOString().slice(0, 10);
    const valid = s => /^\d{4}-\d{2}-\d{2}$/.test(s) && !isNaN(date(s)) && iso(date(s)) === s;
    const add = (s, n) => iso(new Date(+date(s) + n * day));
    const first = s => s.slice(0, 7) + "-01";
    function shift(s, n) {
      const dt = date(first(s));
      dt.setUTCMonth(dt.getUTCMonth() + n);
      return iso(dt);
    }
    const now = new Date();
    let today = iso(new Date(now.getTime() - now.getTimezoneOffset() * 60000));
    if (d.zone) {
      try {
        const fmt = new Intl.DateTimeFormat("en-US",{timeZone:d.zone,year:"numeric",month:"2-digit",day:"2-digit"});
        const parts = Object.fromEntries(fmt.formatToParts(now).map(p => [p.type,p.value]));
        today = [parts.year,parts.month,parts.day].join("-");
      } catch { root.dataset.invalidZone = "true"; }
    }
    const presets = root.querySelector("[data-presets]");
    for (const button of all("[data-preset]",root)) presets.append(button);
    const parse = text => text.split(",").map(v => v.trim()).filter(valid);
    const excluded = new Set(parse(d.excluded));
    const min = valid(d.min) ? d.min : "0001-01-01";
    const max = valid(d.max) ? d.max : "9999-12-31";
    const count = Number(d.months);
    const disabled = s => s < min || s > max || excluded.has(s) ||
      (d.weekends === "true" && [0,6].includes(date(s).getUTCDay()));
    const blocked = (a, b) => {
      const [start,end] = [a,b].sort();
      if (d.weekends === "true" && (date(end)-date(start))/day >= 5) return true;
      if (d.weekends === "true") {
        for (let s = start; s < end; s = add(s,1)) if (disabled(s)) return true;
      }
      return [...excluded].some(s => s >= start && s <= end);
    };
    const initial = [...new Set(parse(d.selected).filter(s => !disabled(s)))].sort();
    if (d.mode === "single") initial.splice(1);
    if (d.mode === "range") {
      initial.splice(2);
      if (initial.length === 2 && blocked(...initial)) initial.pop();
    }
    const requested = d.month.length === 7 ? d.month + "-01" : d.month;
    const start = valid(requested) ? requested : initial[0] || today;
    const origin = first(start < min ? min : start > max ? max : start);
    let month = origin, selection = initial.slice(), cursor = initial[0] || today;
    const caption = root.querySelector("[data-caption]");
    const body = root.querySelector("[data-months-view]");
    const output = root.querySelector("output");
    const values = root.querySelector("[data-values]");
    const markers = new Map(all("[data-day]", root).map(el => [el.dataset.day, el]));
    const format = options => {
      try { return new Intl.DateTimeFormat(d.locale || undefined, {...options, calendar:"gregory", timeZone:"UTC"}); }
      catch { return new Intl.DateTimeFormat("en", {...options, timeZone:"UTC"}); }
    };
    const full = format({dateStyle:"full"}), title = format({month:"long",year:"numeric"});
    const weekday = format({weekday:"short"}), short = format({month:"short",day:"numeric"});
    const monthName = format({month:"long"});
    const number = format({day:"numeric"});
    function node(tag, text) {
      const el = document.createElement(tag);
      if (text != null) el.textContent = text;
      return el;
    }
    function jump(next) {
      if (next < first(min) || next > first(max)) return;
      month = next;
      render();
    }
    function dropdown(label, items, current, change) {
      const select = node("select");
      select.setAttribute("aria-label", label);
      for (const [value,text] of items) select.add(new Option(text, value));
      select.value = current;
      select.onchange = () => {
        change(select.value);
        caption.querySelector('[aria-label="' + label + '"]')?.focus();
      };
      caption.append(select);
    }
    function render() {
      root.querySelector('[data-shift="-1"]').disabled = month <= first(min);
      root.querySelector('[data-shift="1"]').disabled = month >= first(max);
      caption.replaceChildren();
      if (d.dropdown === "true") {
        const year = Number(month.slice(0,4));
        const choices = Array.from({length:12}, (_,i) => shift(month.slice(0,4)+"-01-01", i))
          .filter(s => s >= first(min) && s <= first(max));
        dropdown("Month", choices.map(s => [s,monthName.format(date(s))]), month, jump);
        const years = [];
        for (let y = Math.max(year - 100, Number(min.slice(0,4))); y <= Math.min(year + 100, Number(max.slice(0,4))); y++)
          years.push([String(y),String(y)]);
        dropdown("Year", years, String(year), y => {
          const next = y.padStart(4, "0") + month.slice(4);
          jump(next < first(min) ? first(min) : next > first(max) ? first(max) : next);
        });
      } else caption.textContent = title.format(date(month));
      body.replaceChildren();
      for (let m = 0; m < count; m++) {
        const from = shift(month,m);
        const table = node("table");
        table.setAttribute("aria-label", title.format(date(from)));
        if (count > 1) table.createCaption().textContent = title.format(date(from));
        const header = table.createTHead().insertRow();
        for (let i=0; i<7; i++) {
          const th = node("th",weekday.format(date(add("2024-01-07",i + Number(d.start)))));
          th.scope = "col";
          header.append(th);
        }
        const days = table.createTBody();
        const offset = (date(from).getUTCDay() + 7 - Number(d.start)) % 7;
        let row;
        for (let i=0; i<42; i++) {
          if (i%7 === 0) row = days.insertRow();
          const cell = row.insertCell();
          if (i < offset) continue;
          const s = add(from,i-offset);
          if (first(s) !== from) continue;
          const button = node("button", number.format(date(s)));
          button.type = "button";
          button.dataset.date = s;
          button.tabIndex = -1;
          button.disabled = disabled(s);
          button.ariaPressed = String(selection.includes(s));
          if (s === today) button.setAttribute("aria-current","date");
          if (d.mode === "range" && s > selection[0] && s < selection[1]) button.dataset.between = "";
          const mark = markers.get(s);
          button.setAttribute("aria-label", full.format(date(s)) + (mark ? ", " + mark.dataset.label : ""));
          if (mark) {
            const details = node("small");
            details.append(...[...mark.childNodes].map(el => el.cloneNode(true)));
            button.append(details);
          }
          cell.append(button);
        }
        body.append(table);
      }
      const buttons = all("button:enabled",body);
      const stop = buttons.find(b => b.dataset.date === cursor) || buttons[0];
      if (stop) stop.tabIndex = 0;
      root.querySelector("[data-clear]").disabled = !selection.length;
      const current = root.querySelector("[data-current]");
      if (current) current.disabled = disabled(today);
      output.value = selection.length > 2 ? selection.length + " selected" :
        selection.map(s => short.format(date(s))).join(d.mode === "range" ? " – " : ", ") ||
        (d.mode === "range" ? "Choose dates" : "Choose a date");
      values.replaceChildren();
      for (const s of selection) {
        const input = node("input");
        input.type = "hidden";
        input.name = d.name;
        input.value = s;
        values.append(input);
      }
    }
    function commit(focus) {
      render();
      if (focus) body.querySelector('[data-date="' + cursor + '"]')?.focus({preventScroll:true});
      root.dispatchEvent(new CustomEvent("calendarchange",{bubbles:true,detail:{dates:selection.slice()}}));
      root.dispatchEvent(new Event("change",{bubbles:true}));
    }
    function choose(s) {
      if (disabled(s)) return;
      cursor = s;
      if (d.mode === "multiple") {
        selection = selection.includes(s) ? selection.filter(v => v !== s) : [...selection,s].sort();
      } else if (d.mode === "range" && selection.length === 1) {
        if (blocked(selection[0], s)) {
          output.value = "Range includes unavailable dates";
          return;
        }
        selection = [selection[0],s].sort();
      } else selection = [s];
      commit(true);
    }
    root.addEventListener("click", e => {
      const button = e.target.closest("button");
      if (!button || button.matches(":disabled")) return;
      if (button.hasAttribute("data-preset")) {
        const start = add(today,Number(button.dataset.preset));
        const end = d.mode === "range" ? add(today,Number(button.dataset.end)) : start;
        if (disabled(start) || disabled(end) || blocked(start,end)) {
          output.value = "Preset includes unavailable dates";
          return;
        }
        selection = d.mode === "range" ? [start,end].sort() : [start];
        cursor = selection[0];
        month = first(cursor);
        commit(true);
      } else if (button.dataset.shift) jump(shift(month,Number(button.dataset.shift)));
      else if (button.dataset.date) choose(button.dataset.date);
      else if (button.hasAttribute("data-current")) { month = first(today); choose(today); }
      else if (button.hasAttribute("data-clear")) { selection = []; commit(true); }
    });
    body.addEventListener("keydown", e => {
      const s = e.target.dataset.date;
      if (!s) return;
      const dir = getComputedStyle(root).direction === "rtl" ? -1 : 1;
      const offset = (date(s).getUTCDay() + 7 - Number(d.start)) % 7;
      const delta = {ArrowLeft:-dir,ArrowRight:dir,ArrowDown:7,ArrowUp:-7,Home:-offset,End:6-offset}[e.key];
      let next;
      if (e.key === "PageUp" || e.key === "PageDown") {
        const dest = shift(s,(e.key === "PageUp" ? -1 : 1) * (e.shiftKey ? 12 : 1));
        next = add(dest,Math.min(date(s).getUTCDate(),date(add(shift(dest,1),-1)).getUTCDate())-1);
      } else if (delta !== undefined) next = add(s,delta);
      else return;
      e.preventDefault();
      const step = e.key === "Home" ? 1 : e.key === "End" ? -1 : next < s ? -1 : 1;
      while (next >= min && next <= max && disabled(next)) next = add(next,step);
      if (next < min || next > max) return;
      cursor = next;
      if (next < month || next >= shift(month,count)) month = first(next);
      render();
      body.querySelector('[data-date="' + next + '"]')?.focus();
    });
    root.form?.addEventListener("reset", () => queueMicrotask(() => {
      selection = initial.slice();
      cursor = initial[0] || today;
      month = origin;
      render();
    }));
    render();
  }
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
    if (group.dataset.name) for (const item of items()) item.name = group.dataset.name;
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
  for (const root of all(".tf-avatar")) {
    const image = root.querySelector("img");
    if (!image) continue;
    const sync = () => image.hidden = image.complete && !image.naturalWidth;
    image.addEventListener("error", sync);
    image.addEventListener("load", sync);
    sync();
  }
  for (const root of all(".tf-toast")) {
    const panel = root.querySelector("[role=status] > div");
    const message = panel.querySelector("span");
    const action = panel.querySelector("[data-toast-action]");
    const defaults = {message:message.textContent, kind:root.dataset.kind, action:action.textContent};
    const buttons = all("[data-show-toast]",root);
    if (root.id) buttons.push(...all("[data-toast-target]").filter(b => b.dataset.toastTarget === root.id));
    const labels = buttons.map(b => b.textContent);
    let timer, opener, duration;
    function dismiss(reason) {
      if (panel.hidden) return;
      clearTimeout(timer);
      if (panel.contains(document.activeElement)) opener?.focus();
      panel.hidden = true;
      buttons.forEach((b,i) => b.textContent = labels[i]);
      root.dispatchEvent(new CustomEvent("toastdismiss",{bubbles:true,detail:{reason}}));
    }
    function schedule() {
      clearTimeout(timer);
      if (!panel.hidden && duration > 0 && !panel.matches(":hover,:focus-within"))
        timer = setTimeout(() => dismiss("timeout"), duration);
    }
    function show(detail = {}) {
      if (panel.hidden) opener = document.activeElement;
      const state = {...defaults,...detail};
      const loading = state.kind === "loading";
      root.dataset.kind = state.kind;
      duration = loading ? 0 : Number(state.duration ?? root.dataset.duration);
      if (message.textContent !== state.message) message.textContent = state.message;
      if (action.textContent !== state.action) action.textContent = state.action;
      action.hidden = !state.action || loading;
      panel.hidden = false;
      buttons.forEach(b => b.textContent = "Hide toast");
      schedule();
    }
    buttons.forEach(button => button.onclick = () => panel.hidden ? show() : dismiss("trigger"));
    root.addEventListener("toastshow", e => show(e.detail));
    root.addEventListener("toasthide", () => dismiss("app"));
    document.addEventListener("click", e => {
      if (!panel.contains(e.target) && !buttons.some(b => b.contains(e.target))) dismiss("outside");
    }, true);
    document.addEventListener("keydown", e => {
      if (e.key === "Escape" && !e.defaultPrevented) dismiss("escape");
    });
    action.onclick = () => {
      dismiss("action");
      root.dispatchEvent(new CustomEvent("toastaction",{bubbles:true,detail:{action:action.textContent}}));
    };
    panel.querySelector("[data-dismiss]").onclick = () => dismiss("close");
    panel.onmouseenter = panel.onfocusin = () => clearTimeout(timer);
    panel.onmouseleave = panel.onfocusout = () => queueMicrotask(schedule);
  }
  for (const root of all(".tf-range-pair")) {
    const [lo,hi] = all("input",root);
    const track = root.querySelector("[data-track]");
    function sync(e) {
      if (+lo.value > +hi.value) {
        if (e?.target === lo) lo.value = hi.value;
        else hi.value = lo.value;
      }
      lo.setAttribute("aria-valuemax",hi.value);
      hi.setAttribute("aria-valuemin",lo.value);
      root.querySelector("output").value = lo.value + " – " + hi.value;
      for (const [key,input] of [["--lo",lo],["--hi",hi]])
        track.style.setProperty(key,100*(input.value-input.min)/(input.max-input.min || 1) + "%");
      lo.style.zIndex = hi.value === hi.max && lo.value === hi.value ? "2" : "";
    }
    root.addEventListener("input",sync);
    root.addEventListener("change",sync);
    // The native thumbs handle drags. Pick the closer endpoint for a track click.
    track.addEventListener("pointerdown", event => {
      if (event.target !== track || lo.matches(":disabled") || event.button !== 0) return;
      const rect = track.getBoundingClientRect();
      const vertical = root.dataset.vertical === "true";
      let fraction = vertical ? (rect.bottom-event.clientY)/rect.height : (event.clientX-rect.left)/rect.width;
      if (!vertical && getComputedStyle(root).direction === "rtl") fraction = 1-fraction;
      const value = +lo.min + fraction*(lo.max-lo.min);
      const thumb = value <= (+lo.value + +hi.value)/2 ? lo : hi;
      thumb.focus();
      thumb.value = String(value);
      thumb.dispatchEvent(new Event("input",{bubbles:true}));
      thumb.dispatchEvent(new Event("change",{bubbles:true}));
    });
    lo.form?.addEventListener("reset",() => queueMicrotask(sync));
    sync();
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
    const count = Math.min(slides.length,Number(root.dataset.perView));
    const vertical = root.dataset.vertical === "true";
    const wrap = root.dataset.wrap === "true";
    const last = slides.length-count;
    controls.hidden = !last;
    if (!slides.length) continue;
    let index = 0;
    function move(step) {
      const prev = index;
      index = wrap ? (index+step+last+1)%(last+1) : Math.max(0,Math.min(index+step,last));
      slides.forEach((slide,i) => {
        slide.hidden = i < index || i >= index+count;
        slide.inert = slide.hidden;
      });
      const position = (index+1) + (count>1 ? "–"+(index+count) : "") + " / " + slides.length;
      controls.querySelector("span").textContent = position;
      for (const button of all("[data-step]",controls))
        button.disabled = !wrap && (button.dataset.step === "1" ? index===last : index===0);
      if (prev !== index) root.dispatchEvent(new CustomEvent("slidechange",{
        bubbles:true,detail:{index,previous:prev,visible:count,total:slides.length,position}
      }));
    }
    for (const button of all("[data-step]",controls)) button.onclick = () => move(Number(button.dataset.step));
    const direction = () => !vertical && getComputedStyle(root).direction === "rtl" ? -1 : 1;
    controls.onkeydown = e => {
      const keys = vertical ? ["ArrowUp","ArrowDown"] : ["ArrowLeft","ArrowRight"];
      if (!keys.includes(e.key)) return;
      e.preventDefault();
      move((e.key === keys[1] ? 1 : -1) * direction());
    };
    const track = root.querySelector("[data-slides]");
    let origin;
    track.addEventListener("touchstart", e => {
      origin = e.touches.length === 1 ? e.touches[0] : null;
    }, {passive:true});
    track.addEventListener("touchcancel", () => origin = null);
    track.addEventListener("touchend", e => {
      if (!origin || e.touches.length) return;
      const dx = origin.clientX-e.changedTouches[0].clientX;
      const dy = origin.clientY-e.changedTouches[0].clientY;
      origin = null;
      const delta = vertical ? dy : dx;
      if (Math.abs(delta) > Math.max(35,Math.abs(vertical ? dx : dy)))
        move(Math.sign(delta)*direction());
    }, {passive:true});
    move(0);
  }
  for (const root of all(".tf-menubar,.tf-context_menu")) {
    const bar = root.matches(".tf-menubar");
    const triggers = all("[aria-haspopup=menu]",root).filter(t => !t.closest('[role=menu]'));
    const items = menu => all('button[role^=menuitem]:enabled',menu).filter(t => t.closest('[role=menu]') === menu);
    const opened = menu => menu.matches(":popover-open");
    const top = el => triggers.find(t => t === el || t.nextElementSibling.contains(el));
    function open(trigger, event, last = false) {
      const menu = trigger.nextElementSibling;
      if (!opened(menu)) menu.showPopover();
      const rect = trigger.getBoundingClientRect();
      const pointer = event?.type === "contextmenu" && event.button === 2;
      const nested = !triggers.includes(trigger);
      let x = pointer ? event.clientX : rect.left;
      let y = pointer ? event.clientY : rect.bottom + 6;
      if (nested) {
        x = rect.right + menu.offsetWidth < innerWidth ? rect.right : rect.left-menu.offsetWidth;
        y = rect.top;
      } else if (!pointer && y+menu.offsetHeight > innerHeight && rect.top > menu.offsetHeight+6)
        y = rect.top-menu.offsetHeight-6;
      menu.style.left = Math.max(0,Math.min(x,innerWidth-menu.offsetWidth))+"px";
      menu.style.top = Math.max(0,Math.min(y,innerHeight-menu.offsetHeight))+"px";
      items(menu).at(last ? -1 : 0)?.focus();
    }
    triggers.forEach((trigger,i) => {
      if (bar) {
        trigger.tabIndex = i ? -1 : 0;
        trigger.onfocus = () => triggers.forEach(t => t.tabIndex = t===trigger ? 0 : -1);
      } else trigger.oncontextmenu = e => { e.preventDefault(); open(trigger,e); };
    });
    for (const menu of all('[role=menu]',root)) {
      const trigger = menu.previousElementSibling;
      menu.onbeforetoggle = e => trigger.ariaExpanded = String(e.newState === "open");
      trigger.onclick = e => opened(menu) ? menu.hidePopover() : open(trigger,e);
    }
    root.addEventListener("keydown", e => {
      const k = e.key;
      const el = e.target;
      const menu = el.closest('[role=menu]');
      const current = top(el);
      if (!current) return;
      if (e.isComposing || e.defaultPrevented) return;
      const shortcut = all("[aria-keyshortcuts]:enabled",root).find(item => {
        const keys = item.getAttribute("aria-keyshortcuts").toLowerCase().split("+");
        return keys.pop() === k.toLowerCase() && keys.includes("shift") === e.shiftKey &&
          keys.includes("control") === e.ctrlKey && keys.includes("meta") === e.metaKey &&
          keys.includes("alt") === e.altKey;
      });
      if (shortcut) {
        e.preventDefault();
        shortcut.click();
        return;
      }
      const rtl = getComputedStyle(root).direction === "rtl";
      const forward = rtl ? "ArrowLeft" : "ArrowRight";
      const back = rtl ? "ArrowRight" : "ArrowLeft";
      if (k === "Tab") {
        if (menu) { current.nextElementSibling.hidePopover(); current.focus(); }
        return;
      }
      if (menu && (k==="Escape" || (k===back && menu!==current.nextElementSibling))) {
        menu.hidePopover();
        menu.previousElementSibling.focus();
      } else if (!bar && !menu && ((e.shiftKey && k==="F10") || k==="ContextMenu")) {
        open(current,e);
      } else if (menu && k===forward && el.matches("[aria-haspopup=menu]")) {
        open(el,e);
      } else if (bar && (k===forward || k===back)) {
        const next = triggers.at((triggers.indexOf(current)+(k===forward?1:-1))%triggers.length);
        next.focus();
        if (menu) open(next,e);
      } else if (k==="Home" || k==="End") {
        (menu ? items(menu) : triggers).at(k==="Home"?0:-1)?.focus();
      } else if (k==="ArrowDown" || k==="ArrowUp") {
        if (!menu) open(current,e,k==="ArrowUp");
        else {
          const list = items(menu);
          list.at((list.indexOf(el)+(k==="ArrowDown"?1:-1))%list.length)?.focus();
        }
      } else return;
      e.preventDefault();
      e.stopPropagation();
    });
    root.addEventListener("click", e => {
      const item = e.target.closest('button[role^=menuitem]:not([aria-haspopup])');
      if (!item || item.disabled) return;
      const trigger = top(item);
      if (item.role === "menuitemcheckbox") item.ariaChecked = String(item.ariaChecked !== "true");
      if (item.role === "menuitemradio") {
        for (const other of all('[role=menuitemradio]',item.closest('[role=menu]')).filter(other =>
          other.closest('[role=menu]') === item.closest('[role=menu]')))
          if (other.dataset.radio === item.dataset.radio) other.ariaChecked = String(other===item);
      }
      if (opened(trigger.nextElementSibling)) trigger.nextElementSibling.hidePopover();
      trigger.focus();
      const action = item.dataset.label || item.textContent.trim();
      root.dispatchEvent(new CustomEvent("menuaction",{bubbles:true,detail:{
        menu:trigger.textContent.trim(),action,value:item.dataset.value || action,
        checked:item.hasAttribute("aria-checked") ? item.ariaChecked==="true" : undefined
      }}));
    });
  }
})();
