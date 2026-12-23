document.querySelectorAll(".tb-checkout").forEach((root) => {
  const $ = (s) => root.querySelector(s);
  let step = 0;
  const select = $("select"),
    next = $(".primary");
  function update() {
    root.dataset.step = ["delivery", "review", "complete"][step];
    const total = Number($("output").dataset.total) + Number(select.value);
    next.disabled = select.selectedIndex < 0 || total > 4294967295;
    $("output").textContent = next.disabled
      ? "Unavailable"
      : "Total $" + (total / 100).toFixed(2);
    select.disabled = step !== 0;
    $(".back").hidden = step !== 1;
    next.textContent = ["Review", "Confirm demo", "Start over"][step];
    $("p").textContent = [
      "Choose a delivery option.",
      "Review before confirming. No payment will be taken.",
      "Demo complete. No order was sent.",
    ][step];
    if (step === 2)
      root.dispatchEvent(
        new CustomEvent("checkoutpreview", {
          bubbles: true,
          detail: { total, index: select.selectedIndex },
        }),
      );
  }
  next.onclick = () => {
    step = (step + 1) % 3;
    update();
  };
  $(".back").onclick = () => {
    step = 0;
    update();
  };
  select.onchange = update;
  update();
});
