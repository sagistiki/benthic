// Benthic's site: copy buttons, and on the builder page the command, the agent prompt and the
// choices for screens too narrow for the live builder.

// Every element with data-copy copies its text, and says so for a moment.
function writeClipboard(text) {
  if (navigator.clipboard && window.isSecureContext) {
    return navigator.clipboard.writeText(text).catch(() => oldCopy(text));
  }
  return oldCopy(text);
}

function oldCopy(text) {
  // Older browsers, plain http, or a page without focus: a hidden text area and the old copy command.
  return new Promise((done, failed) => {
    const area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    const ok = document.execCommand("copy");
    area.remove();
    ok ? done() : failed(new Error("copy"));
  });
}

function copyText(button, text) {
  writeClipboard(text).then(() => {
    button.classList.add("copied");
    const was = button.getAttribute("aria-label");
    button.setAttribute("aria-label", "Copied");
    setTimeout(() => {
      button.classList.remove("copied");
      if (was) button.setAttribute("aria-label", was); else button.removeAttribute("aria-label");
    }, 1400);
  });
}
document.querySelectorAll("[data-copy]").forEach((b) => {
  b.addEventListener("click", () => copyText(b, b.dataset.copy));
});

// The preset's words, as benthic-preset reads them: five in order, then the switches.
const WORDS = {
  colour: ["blue", "purple", "lilac", "pink", "rose", "red", "yellow", "banana", "green", "mint", "sky", "mono"],
  light: ["night", "day", "system"],
  finish: ["soft", "satin", "clay"],
  softness: ["crisp", "soft", "softer", "round"],
  motion: ["snappy", "bouncy", "crisp"],
  switches: ["glass", "rtl", "block", "hollow", "floating"],
};
const SAY = {
  light: { night: "night", day: "day", system: "following the system's light" },
  switches: { glass: "glass on floating surfaces", rtl: "right to left", block: "segmented controls as a block", hollow: "tables sunk into the page", floating: "toolbars floating over the work" },
};

function command(code) {
  return `cargo install benthic-cli && benthic init --preset ${code}`;
}

// What "Copy prompt for your agent" copies.
function agentPrompt(code) {
  const w = code.split("-");
  const switches = w.slice(5).map((s) => SAY.switches[s]).filter(Boolean);
  const look = `${w[0]}, ${SAY.light[w[1]] || w[1]}, ${w[2]} finish, ${w[3]} corners, ${w[4]} motion` +
    switches.map((s) => `, ${s}`).join("");
  return `Set up Benthic, a design system for Rust on egui, in this project. Run: \`cargo install benthic-cli\` then \`benthic init --preset ${code}\`. The look: ${look}. Then read \`.claude/skills/benthic/SKILL.md\` and follow its rules for every screen; check screens with \`benthic-check\` as the skill says.`;
}

// A button that copies the agent prompt for a fixed look (the Get started page).
document.querySelectorAll("[data-agent-prompt]").forEach((b) => {
  b.addEventListener("click", () => copyText(b, agentPrompt(b.dataset.agentPrompt)));
});

const bar = document.querySelector("[data-command]");
if (bar) {
  let code = "blue-night-soft-soft-snappy";
  const shown = bar.querySelector("[data-command-text]");
  const set = (next) => {
    if (!next || next === code && shown.textContent) return;
    code = next;
    shown.textContent = command(code);
    // The page around the builder follows its light.
    document.body.classList.toggle("day", code.split("-")[1] === "day");
  };
  set(code);
  bar.addEventListener("click", () => copyText(bar, command(code)));
  const prompt = document.querySelector("[data-prompt]");
  if (prompt) prompt.addEventListener("click", () => copyText(prompt, agentPrompt(code)));

  // The live builder tells its code; the page asks for it a few times a second.
  setInterval(() => {
    if (typeof window.presetCode === "function" && !window.narrow) set(window.presetCode());
  }, 300);

  // On a narrow screen: the choices as plain selects, writing the same code.
  const form = document.querySelector("[data-narrow-choices]");
  if (form) {
    const read = () => {
      const main = ["colour", "light", "finish", "softness", "motion"].map((k) => form.elements[k].value);
      const on = WORDS.switches.filter((s) => form.elements[s] && form.elements[s].checked);
      set(main.concat(on).join("-"));
    };
    form.addEventListener("change", read);
    window.narrowRead = read;
  }
}
