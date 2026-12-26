const tile = document.querySelector("#window");
const choices = document.querySelectorAll(".keys button");
const fractions = [0.5, 2 / 3, 1 / 3];
let cycle = 0;

for (const button of choices) {
  button.addEventListener("click", () => {
    const action = button.dataset.action;
    const repeat = action.endsWith("-half") && button.getAttribute("aria-pressed") === "true";
    cycle = repeat ? (cycle + 1) % fractions.length : 0;
    for (const other of choices) other.setAttribute("aria-pressed", String(other === button));

    const has = side => action.includes(side);
    const width = has("left") || has("right") || has("center") ? fractions[cycle] : 1;
    const height = has("top") || has("bottom") ? fractions[cycle] : 1;
    const x = has("right") ? 1 - width : has("center") ? (1 - width) / 2 : 0;
    const y = has("bottom") ? 1 - height : 0;
    tile.style.inset = [y, 1 - x - width, 1 - y - height, x]
      .map(n => Math.max(0, n * 100) + "%").join(" ");
    const label = button.querySelector("span").textContent;
    document.querySelector("#preview").textContent = cycle ? label.replace("half", ["", "⅔", "⅓"][cycle]) : label;
    document.querySelector("#chord").textContent = "⌃ ⌥ " + button.querySelector("kbd").textContent;
  });
}
