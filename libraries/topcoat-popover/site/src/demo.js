document.querySelectorAll(".team-plan").forEach((plan) => {
  const summary = plan.querySelector(".seat-summary");
  const seats = plan.querySelector(".seat-list");
  const back = seats.querySelector("button");
  const log = plan.querySelector(".event-log ol");
  let count = 0;
  plan.addEventListener("popoverchange", (event) => {
    const entry = document.createElement("li");
    entry.textContent = `#${++count}  ${event.type} → ${event.detail}`;
    log.prepend(entry);
    if (log.children.length > 3) log.lastElementChild.remove();
    if (event.detail !== "View seats") return;
    summary.hidden = true;
    seats.hidden = false;
    back.focus({ preventScroll: true });
  });
  back.onclick = () => {
    seats.hidden = true;
    summary.hidden = false;
    plan.querySelector(".launch").focus({ preventScroll: true });
  };
});
