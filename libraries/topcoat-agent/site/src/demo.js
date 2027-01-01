// Only the catalog simulates work. Applications drive progress with agentstate.
document.querySelectorAll(".tb-agent").forEach(root => {
  let timer;
  const total = root.querySelectorAll("li").length;
  root.addEventListener("agentrequest", ({detail: {action, count}}) => {
    clearInterval(timer);
    const update = state => root.dispatchEvent(new CustomEvent("agentstate", {detail:{state,count}}));
    if (action === "cancel") return update("Canceled");
    if (action === "pause") return update("Paused");
    if (action === "restart") count = 0;
    update("Running");
    timer = setInterval(() => {
      if (++count >= total) clearInterval(timer);
      update(count >= total ? "Complete" : "Running");
    },1000);
  });
});
