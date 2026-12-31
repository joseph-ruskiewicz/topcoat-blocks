(() => {
  "use strict";
  for (const root of document.querySelectorAll(".tcsh")) {
    const log = root.querySelector(".tcsh-log"),
      input = root.querySelector("input"),
      history = [];
    let index = 0,
      draft = "",
      pending = "",
      fg = "",
      bg = "",
      bold = false,
      overwrite = false;
    const initial = log.textContent;
    const colors = [
      "#141b21",
      "#ff9387",
      "#84e3ae",
      "#ffcf85",
      "#87bbff",
      "#d7adff",
      "#7ee8e5",
      "#e7edf4",
      "#8394a4",
      "#ffafa5",
      "#b8f4b4",
      "#ffe4ad",
      "#b3d7ff",
      "#e5ceff",
      "#a8fcfa",
      "#fff",
    ];
    function effect(seq) {
      for (const n of seq.split(";").map(Number)) {
        if (!n) {
          fg = bg = "";
          bold = false;
        }
        if (n === 1) bold = true;
        if (n === 22) bold = false;
        if (n === 39) fg = "";
        if (n === 49) bg = "";
        if (n >= 30 && n <= 37) fg = colors[n - 30];
        if (n >= 90 && n <= 97) fg = colors[n - 82];
        if (n >= 40 && n <= 47) bg = colors[n - 40];
        if (n >= 100 && n <= 107) bg = colors[n - 92];
      }
    }
    function clear() {
      log.replaceChildren(document.createElement("div"));
      effect("0");
      pending = "";
      overwrite = false;
    }
    function write(chunk) {
      const bottom = log.scrollHeight - log.scrollTop <= log.clientHeight + 12;
      let s = pending + chunk;
      pending = "";
      for (let i = 0; i < s.length; ) {
        const line = log.lastElementChild;
        if (s[i] === "\x1b") {
          const m = /^\x1b\[([0-9;]*)([a-zA-Z])/.exec(s.slice(i));
          if (m) {
            if (m[2] === "m") effect(m[1]);
            if (m[2] === "K") line.replaceChildren();
            if (m[2] === "J" && m[1] === "2") clear();
            i += m[0].length;
            continue;
          }
          if (s.length - i < 64 && /^\x1b(?:\[[0-9;]*)?$/.test(s.slice(i))) {
            pending = s.slice(i);
            break;
          }
          i++;
          continue;
        }
        if (s[i] === "\n") {
          overwrite = false;
          log.append(document.createElement("div"));
          i++;
          continue;
        }
        if (s[i] === "\r") {
          overwrite = true;
          i++;
          continue;
        }
        if (overwrite) {
          line.replaceChildren();
          overwrite = false;
        }
        let end = i + 1;
        while (end < s.length && !/[\x1b\r\n]/.test(s[end])) end++;
        const span = document.createElement("span");
        span.textContent = s.slice(i, end);
        span.style.color = fg;
        span.style.backgroundColor = bg;
        span.style.fontWeight = bold ? "bold" : "";
        line.append(span);
        i = end;
      }
      while (log.childElementCount > Number(root.dataset.limit))
        log.firstElementChild.remove();
      if (bottom) log.scrollTop = log.scrollHeight;
    }
    clear();
    write(initial);
    root.addEventListener("terminalwrite", (e) => {
      if (typeof e.detail === "string") write(e.detail);
    });
    root.addEventListener("terminalclear", clear);
    if (!input) {
      root.addEventListener("terminalstart", () => {
        root.querySelector('[role=status]').textContent = "Running";
      });
      root.addEventListener("terminalexit", ({ detail }) => {
        if (Number.isInteger(detail?.code))
          root.querySelector('[role=status]').textContent =
            ("Exit " + detail.code + " " + (detail.duration || "")).trim();
      });
      continue;
    }
    root.querySelector("button").onclick = () => {
      clear();
      input.focus();
    };
    input.onkeydown = (e) => {
      if (e.key === "ArrowUp" || e.key === "ArrowDown") {
        e.preventDefault();
        if (index === history.length) draft = input.value;
        index = Math.min(
          history.length,
          Math.max(0, index + (e.key === "ArrowUp" ? -1 : 1)),
        );
        input.value = history[index] ?? draft;
        input.setSelectionRange(input.value.length, input.value.length);
      }
      if (e.ctrlKey && e.key === "l") {
        e.preventDefault();
        clear();
      }
    };
    root.querySelector("form").onsubmit = (e) => {
      e.preventDefault();
      const command = input.value.trim();
      if (!command) return;
      if (history.at(-1) !== command) history.push(command);
      if (history.length > 100) history.shift();
      index = history.length;
      input.value = draft = "";
      write(
        (log.lastElementChild.textContent ? "\n" : "") +
          "❯ " +
          command.replace(/\x1b/g, "") +
          "\n",
      );
      log.scrollTop = log.scrollHeight;
      root.dispatchEvent(
        new CustomEvent("terminalcommand", {
          bubbles: true,
          detail: { command },
        }),
      );
    };
  }
})();
