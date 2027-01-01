document.querySelectorAll(".stationery-order").forEach(order => {
  const checkout = order.querySelector(".tb-checkout");
  const select = checkout.querySelector("select");
  function updateDelivery() {
    const method = select.selectedOptions[0].textContent;
    const pickup = method === "Pickup";
    order.querySelector(".destination").textContent = pickup ? "Pickup location" : "Ship to";
    order.querySelector("address").textContent = pickup
      ? "Paper House · 82 Grove St\nPortland, OR 97205"
      : "Jamie Lee · 24 Alder Lane\nPortland, OR 97205";
    order.querySelector(".arrival").textContent = pickup
      ? "Ready in 2 hours" : method === "Express" ? "1–2 business days" : "3–5 business days";
    order.querySelector(".method").textContent = method;
    order.querySelector(".cost").textContent = pickup ? "Free" : "$" + (Number(select.value) / 100).toFixed(2);
  }
  select.addEventListener("change", updateDelivery);
  updateDelivery();
});

document.querySelectorAll(".tb-checkout").forEach(root => {
  root.addEventListener("checkoutpreview", () => {
    root.querySelector(".review p").textContent = "Demo complete. No order was sent.";
  });
});
