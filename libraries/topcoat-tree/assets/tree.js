document.querySelectorAll(".ttr").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    list = $("[role=tree]"),
    rows = [...list.children],
    byId = new Map(rows.map((r) => [r.dataset.id, r])),
    search = $("[type=search]"),
    status = $("[role=status]"),
    dlg = $("dialog");
  const children = (id) => rows.filter((r) => r.dataset.parent === id),
    folder = (r) => r.dataset.folder === "true",
    name = (r) => r.querySelector(".ttr-name"),
    id = (r) => r.dataset.id,
    box = (r) => r.querySelector("input"),
    parent = (r) => byId.get(r.dataset.parent);
  let current = rows[0],
    drag,
    editing;
  const open = new Set(rows.filter((r) => folder(r) && !parent(r)));
  const emit = (type, detail) =>
    root.dispatchEvent(new CustomEvent(type, { bubbles: true, detail }));
  function ancestor(a, b) {
    for (let r = b; r; r = parent(r)) if (r === a) return true;
    return false;
  }
  function focus(r, activate = true) {
    if (!r) return;
    if (current) current.tabIndex = -1;
    current = r;
    r.tabIndex = 0;
    if (activate) r.focus();
  }
  function draw() {
    const q = search.value.trim().toLowerCase(),
      shown = new Set();
    for (const r of rows) {
      const label = name(r),
        s = label.textContent,
        i = s.toLowerCase().indexOf(q);
      label.textContent = s;
      if (q && i !== -1) {
        for (let n = r; n; n = parent(n)) shown.add(n);
        const mark = document.createElement("mark");
        mark.textContent = s.slice(i, i + q.length);
        label.replaceChildren(s.slice(0, i), mark, s.slice(i + q.length));
      }
    }
    function visit(key, depth, visible) {
      for (const r of children(key)) {
        const expanded = open.has(r) || !!q;
        r.hidden = q ? !shown.has(r) : !visible;
        r.style.setProperty("--level", depth);
        r.setAttribute("aria-level", depth + 1);
        if (folder(r)) r.setAttribute("aria-expanded", String(expanded));
        list.append(r);
        visit(id(r), depth + 1, visible && expanded);
      }
    }
    visit("", 0, true);
    if (current?.hidden)
      focus(
        [...list.children].find((r) => !r.hidden),
        false,
      );
    status.textContent = q
      ? shown.size + " visible"
      : rows.filter((r) => box(r).checked).length + " selected";
  }
  function change() {
    draw();
    focus(current);
    emit("treechange", {
      nodes: [...list.children].map((r) => ({
        id: id(r),
        parent: r.dataset.parent || null,
        name: name(r).textContent,
        folder: folder(r),
      })),
    });
  }
  function toggle(r) {
    if (!folder(r)) {
      emit("treeopen", { id: id(r), name: name(r).textContent });
      return;
    }
    if (search.value) {
      search.value = "";
      for (let n = r; n; n = parent(n)) open.add(n);
    } else if (open.has(r)) open.delete(r);
    else open.add(r);
    draw();
    focus(r);
  }
  function select(r) {
    r.setAttribute("aria-selected", String(box(r).checked));
    const ids = rows.filter((r) => box(r).checked).map(id);
    status.textContent = ids.length + " selected";
    emit("treeselect", { ids });
  }
  function rename() {
    if (!current || editing || current.hidden) return;
    const r = current,
      l = name(r),
      old = l.textContent,
      field = document.createElement("input");
    field.type = "text";
    field.value = old;
    field.maxLength = 100;
    field.setAttribute("aria-label", "New name");
    editing = field;
    l.replaceChildren(field);
    field.focus();
    field.select();
    function finish(save) {
      if (!editing) return;
      editing = null;
      const value = field.value.trim();
      const valid =
        value &&
        ![".", ".."].includes(value) &&
        !/[\\/]/.test(value) &&
        !children(r.dataset.parent).some(
          (n) => n !== r && name(n).textContent === value,
        );
      l.textContent = save && valid ? value : old;
      if (save && valid) {
        search.value = "";
        for (let n = parent(r); n; n = parent(n)) open.add(n);
        change();
      } else {
        if (save) status.textContent = "Invalid or duplicate name";
        focus(r);
      }
    }
    field.onblur = () => finish(true);
    field.onkeydown = (e) => {
      e.stopPropagation();
      if (["Enter", "Escape"].includes(e.key)) {
        e.preventDefault();
        finish(e.key === "Enter");
      }
    };
  }
  function move(r, key, before) {
    const dest = byId.get(key);
    if (
      (dest && (!folder(dest) || ancestor(r, dest))) ||
      children(key).some(
        (n) => n !== r && name(n).textContent === name(r).textContent,
      )
    ) {
      status.textContent = "Move not allowed";
      return;
    }
    if (before === r) return;
    rows.splice(rows.indexOf(r), 1);
    rows.splice(before ? rows.indexOf(before) : rows.length, 0, r);
    r.dataset.parent = key;
    search.value = "";
    for (let n = dest; n; n = parent(n)) open.add(n);
    current.tabIndex = -1;
    current = r;
    change();
  }
  list.onclick = (e) => {
    if (e.target.closest(".ttr-change")) return;
    const r = e.target.closest("[role=treeitem]");
    if (!r || editing) return;
    focus(r);
    if (e.target === box(r)) select(r);
    else toggle(r);
  };
  list.onkeydown = (e) => {
    if (e.target.closest(".ttr-change")) return;
    const r = e.target.closest("[role=treeitem]");
    if (!r || editing) return;
    const visible = [...list.children].filter((n) => !n.hidden),
      i = visible.indexOf(r),
      siblings = children(r.dataset.parent),
      j = siblings.indexOf(r);
    switch (e.key) {
      case "ArrowDown":
        if (e.altKey) {
          if (j < siblings.length - 1)
            move(r, r.dataset.parent, siblings[j + 2]);
        } else focus(visible[i + 1]);
        break;
      case "ArrowUp":
        if (e.altKey) {
          if (j) move(r, r.dataset.parent, siblings[j - 1]);
        } else focus(visible[i - 1]);
        break;
      case "Home":
        focus(visible[0]);
        break;
      case "End":
        focus(visible.at(-1));
        break;
      case "ArrowRight":
        if (folder(r)) {
          if (!open.has(r)) toggle(r);
          else focus(children(id(r)).find((n) => !n.hidden));
        }
        break;
      case "ArrowLeft":
        if (open.has(r) && !search.value) toggle(r);
        else focus(parent(r));
        break;
      case "Enter":
        toggle(r);
        break;
      case " ":
        box(r).checked = !box(r).checked;
        select(r);
        break;
      case "F2":
        rename();
        break;
      default:
        return;
    }
    e.preventDefault();
  };
  search.oninput = draw;
  $("[data-fold]").onclick = () => {
    open.clear();
    search.value = "";
    draw();
  };
  $("[data-rename]").onclick = rename;
  $("[data-move]").onclick = () => {
    if (!current || current.hidden) return;
    const select = $("select");
    select.replaceChildren(new Option("Project root", ""));
    for (const r of rows.filter((r) => folder(r) && !ancestor(current, r))) {
      const parts = [];
      for (let n = r; n; n = parent(n)) parts.unshift(name(n).textContent);
      select.add(new Option(parts.join("/"), id(r)));
    }
    select.value = current.dataset.parent;
    dlg.showModal();
  };
  $("[data-cancel]").onclick = () => dlg.close();
  $("form").onsubmit = (e) => {
    e.preventDefault();
    dlg.close();
    move(current, $("select").value);
  };
  list.ondragstart = (e) => {
    drag = e.target.closest("[role=treeitem]");
    if (drag) e.dataTransfer.setData("text/plain", id(drag));
  };
  function clear() {
    list.querySelectorAll("[data-drop]").forEach((n) => delete n.dataset.drop);
  }
  list.ondragover = (e) => {
    const r = e.target.closest("[role=treeitem]");
    if (!r || !drag) return;
    e.preventDefault();
    clear();
    const y = (e.clientY - r.getBoundingClientRect().top) / r.offsetHeight;
    r.dataset.drop =
      folder(r) && y > 0.22 && y < 0.78
        ? "inside"
        : y < 0.5
          ? "before"
          : "after";
  };
  list.ondrop = (e) => {
    e.preventDefault();
    const r = e.target.closest("[role=treeitem]");
    if (!drag || !r || drag === r) return;
    const mode = r.dataset.drop,
      s = children(r.dataset.parent);
    if (mode === "inside") move(drag, id(r));
    else
      move(drag, r.dataset.parent, mode === "before" ? r : s[s.indexOf(r) + 1]);
    clear();
  };
  list.ondragend = () => {
    clear();
    drag = null;
  };
  focus(current, false);
  draw();
});
