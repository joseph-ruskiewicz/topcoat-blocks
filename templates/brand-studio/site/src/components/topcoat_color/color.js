document.querySelectorAll(".tb-color").forEach((root) => {
  const $ = (s) => root.querySelector(s);

  const [ink, paper, hex, angle] = root.querySelectorAll("input"),
    swatches = $(".swatches"),
    addButton = $("[data-add-swatch]"),
    removeButton = $("[data-remove-swatch]"),
    saved = new Map(),
    status = document.createElement("span"),
    rgb = (s) =>
      s
        .slice(1)
        .match(/../g)
        .map((v) => parseInt(v, 16)),
    lum = (s) =>
      rgb(s).reduce((n, v, i) => {
        const c = v / 255;
        return (
          n +
          [0.2126, 0.7152, 0.0722][i] *
            (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
        );
      }, 0);
  status.setAttribute("role", "status");
  swatches.append(status);
  function markCurrent() {
    const current = hex.validity.valid && saved.get(ink.value);
    removeButton.disabled = !current;
    for (const button of saved.values())
      button.setAttribute("aria-pressed", button === current);
  }
  function update() {
    status.textContent = "";
    hex.value = ink.value;
    hex.setCustomValidity("");
    markCurrent();
    const [r, g, b] = rgb(hex.value).map((v) => v / 255),
      max = Math.max(r, g, b),
      min = Math.min(r, g, b),
      d = max - min,
      l = (max + min) / 2,
      s = d ? d / (1 - Math.abs(2 * l - 1)) : 0,
      h = d
        ? ((max === r
            ? (g - b) / d
            : max === g
              ? 2 + (b - r) / d
              : 4 + (r - g) / d) *
            60 +
            360) %
          360
        : 0;
    const a = lum(ink.value),
      z = lum(paper.value),
      contrast = (Math.max(a, z) + 0.05) / (Math.min(a, z) + 0.05),
      gradient =
        "linear-gradient(" +
        angle.value +
        "deg, " +
        hex.value +
        ", " +
        paper.value +
        ")";
    const detail = {
      hex: hex.value,
      paper: paper.value,
      rgb: "rgb(" + rgb(hex.value).join(", ") + ")",
      hsl:
        "hsl(" +
        Math.round(h) +
        ", " +
        Math.round(s * 100) +
        "%, " +
        Math.round(l * 100) +
        "%)",
      gradient,
      contrast,
    };
    $(".sample").style.background = paper.value;
    $(".sample").style.color = ink.value;
    $(".strip").style.background = gradient;
    $("output").textContent =
      contrast.toFixed(2) +
      ":1 · " +
      (contrast >= 4.5 ? "Pass" : "Fail") +
      " AA for normal text";
    $("code").textContent = [detail.hex, detail.rgb, detail.hsl, gradient].join(
      "\n",
    );
    root.dispatchEvent(
      new CustomEvent("colorchange", { bubbles: true, detail }),
    );
  }
  ink.oninput = paper.oninput = angle.oninput = update;
  hex.oninput = () => {
    status.textContent = "";
    if (/^#[0-9a-f]{6}$/i.test(hex.value)) {
      ink.value = hex.value;
      update();
    } else {
      hex.setCustomValidity("Enter # and six hexadecimal digits");
      markCurrent();
    }
  };
  function add(v) {
    if (saved.has(v)) return false;
    const b = document.createElement("button");
    saved.set(v, b);
    swatches.insertBefore(b, status);
    b.type = "button";
    b.title = v;
    b.setAttribute("aria-label", v);
    b.style.background = v;
    b.onclick = () => {
      ink.value = v;
      update();
    };
    return true;
  }
  addButton.onclick = () => {
    if (!hex.reportValidity()) return;
    status.textContent = add(ink.value)
      ? "Added " + ink.value
      : ink.value + " is already in the palette";
    markCurrent();
  };
  removeButton.onclick = () => {
    const value = ink.value;
    saved.get(value).remove();
    saved.delete(value);
    status.textContent = "Removed " + value;
    markCurrent();
    addButton.focus();
  };
  ["#3979c3", "#007668", "#aa382b", "#53215e", "#102639"].forEach(add);
  update();
});
