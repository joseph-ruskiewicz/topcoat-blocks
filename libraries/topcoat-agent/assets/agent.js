document.querySelectorAll(".tb-agent").forEach((root) => {
  const steps = root.querySelectorAll("li");
  const start = root.querySelector(".primary");
  const stop = root.querySelector(".stop");
  let count = Number(root.querySelector("ol").dataset.count);
  let state = count === steps.length ? "Complete" : "Ready";
  function set(next) {
    state = next;
    start.disabled = !steps.length;
    start.textContent =
      state === "Running"
        ? "Pause"
        : state === "Paused"
          ? "Resume"
          : state === "Ready"
            ? "Start"
            : "Restart";
    stop.disabled = !["Running", "Paused"].includes(state);
    steps.forEach((li, i) => li.classList.toggle("done", i < count));
    root.querySelector("output").textContent = state + " · " + count + " / " + steps.length;
    root.dispatchEvent(
      new CustomEvent("agentchange", {
        bubbles: true,
        detail: { count, state },
      }),
    );
  }
  function request(action) {
    root.dispatchEvent(new CustomEvent("agentrequest", {
      bubbles: true, detail: { action, count, state }
    }));
  }
  start.onclick = () => request(start.textContent.toLowerCase());
  stop.onclick = () => request("cancel");
  root.addEventListener("agentstate", ({detail}) => {
    if (!["Running","Paused","Ready","Canceled","Complete","Failed"].includes(detail?.state)) return;
    if (Number.isInteger(detail.count)) count = Math.max(0,Math.min(detail.count,steps.length));
    set(detail.state);
  });
  set(state);
});
