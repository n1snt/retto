const editor = document.querySelector("#editor");
const file = document.querySelector("#file");
const output = document.querySelector("#result");
const save = document.querySelector("#save");
const utf8 = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
let validator;
let revision = 0;
let timer;

function show(message, state = "") {
  output.dataset.state = state;
  output.textContent = message;
  editor.setAttribute("aria-invalid", String(state === "invalid"));
  save.disabled = state !== "valid";
}

function reset() {
  clearTimeout(timer);
  show("Checking…");
  return ++revision;
}

async function validate() {
  const current = reset();
  try {
    validator ??= fetch("validator.wasm").then(async response => {
      if (!response.ok) throw new Error("Validator unavailable");
      return (await WebAssembly.instantiate(await response.arrayBuffer())).instance.exports;
    });
    const wasm = await validator;
    if (revision !== current) return;
    const bytes = utf8.encode(editor.value);
    if (bytes.length > wasm.capacity()) {
      show("This file exceeds 64 KiB. Run retto check in Terminal instead.", "error");
      return;
    }
    const address = wasm.buffer();
    new Uint8Array(wasm.memory.buffer, address, bytes.length).set(bytes);
    const length = wasm.check(bytes.length);
    if (length) {
      const error = decoder.decode(new Uint8Array(wasm.memory.buffer, address, length));
      show(error, "invalid");
    } else {
      show(editor.value.trim() ? "Valid Retto config." : "Empty config. Retto will use its defaults.", "valid");
    }
  } catch {
    validator = undefined;
    if (revision === current) show("Couldn’t run the checker. Retry or run retto check in Terminal.", "error");
  }
}

async function load(source) {
  const current = reset();
  show("Reading…");
  try {
    const data = await source();
    if (revision !== current) return;
    if (data.byteLength > 65536) {
      show("This file exceeds 64 KiB. Run retto check in Terminal instead.", "error");
      return;
    }
    editor.value = decoder.decode(data);
    editor.focus();
    validate();
  } catch {
    if (revision === current) show("Couldn’t read this file. Choose a UTF-8 TOML file or paste its contents.", "error");
  }
}

document.querySelector("#open").onclick = () => file.click();
file.onchange = () => {
  const selected = file.files[0];
  file.value = "";
  if (!selected) return;
  load(() => selected.slice(0, 65537).arrayBuffer());
};
document.querySelector("#example").onclick = () => load(async () => {
  const response = await fetch("config.toml");
  if (!response.ok) throw new Error("Defaults unavailable");
  return response.arrayBuffer();
});
document.querySelector("#check").onclick = validate;
editor.oninput = () => {
  reset();
  timer = setTimeout(validate, 300);
};
editor.onkeydown = event => {
  if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
    event.preventDefault();
    validate();
  }
};
save.onclick = () => {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([editor.value], { type: "application/toml" }));
  link.download = "config.toml";
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
};

function revealSection() {
  const item = document.getElementById(location.hash.slice(1));
  if (item instanceof HTMLDetailsElement) {
    item.open = true;
    item.scrollIntoView();
  }
}
window.addEventListener("hashchange", revealSection);
revealSection();
