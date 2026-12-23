document.querySelectorAll(".tb-popover").forEach((root) => {
  const $ = (s) => root.querySelector(s);

  const open = $(".launch"),
    panel = $(".panel"),
    cancel = $(".cancel");
  let result = "Dismissed";
  panel.id = "panel-" + Math.random().toString(36).slice(2);
  open.setAttribute("aria-controls", panel.id);
  open.setAttribute("aria-haspopup", "dialog");
  open.onclick = () => {
    result = "Dismissed";
    panel.showPopover();
    const r = open.getBoundingClientRect(),
      w = panel.offsetWidth,
      h = panel.offsetHeight;
    panel.style.setProperty(
      "--x",
      Math.max(6, Math.min(innerWidth - w - 6, r.right - w)) + "px",
    );
    panel.style.setProperty(
      "--y",
      Math.max(
        6,
        r.bottom + h + 10 < innerHeight ? r.bottom + 6 : r.top - h - 6,
      ) + "px",
    );
    open.ariaExpanded = "true";
    cancel.focus();
  };
  function finish() {
    open.ariaExpanded = "false";
    if (result !== "Dismissed") $("output").textContent = result;
    if (!document.activeElement || document.activeElement === document.body)
      open.focus();
    root.dispatchEvent(
      new CustomEvent("popoverchange", { bubbles: true, detail: result }),
    );
  }
  panel.ontoggle = (e) => {
    if (e.newState === "closed") finish();
  };
  const hide = () => {
    panel.hidePopover();
    open.focus();
  };
  cancel.onclick = hide;
  $(".primary").onclick = () => {
    result = $(".primary").textContent;
    hide();
  };
});
