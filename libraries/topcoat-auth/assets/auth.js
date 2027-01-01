document.querySelectorAll(".tb-auth").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const signout = $("[data-logout]"),
    box = $(".providers"),
    status = $("output"),
    preview = $(".tools").dataset.preview === "true";
  function show(d) {
    const active = typeof d?.name === "string" && !!d.name.trim();
    $("h2").textContent = active ? d.name : "Welcome back";
    box.hidden = active;
    signout.hidden = !active;
    status.textContent =
      d?.error ||
      (active
        ? preview
          ? "Preview account"
          : "Signed in"
        : "Choose a provider");
    for (const b of box.children) b.disabled = false;
  }
  function action(provider) {
    const login = !!provider;
    status.textContent = login ? "Waiting for sign-in" : "Signing out";
    for (const b of box.children) b.disabled = true;
    if (preview) {
      show(login ? { name: provider } : null);
      return;
    }
    root.dispatchEvent(
      new CustomEvent(login ? "authrequest" : "authlogout", {
        detail: { provider },
        bubbles: true,
      }),
    );
  }
  for (const b of box.children) b.onclick = () => action(b.dataset.provider);
  signout.onclick = () => action(null);
  root.addEventListener("authstate", (e) => show(e.detail));
  show(null);
});
