import assert from "node:assert/strict";
import { readFile, writeFile, mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";

const site = "target/site/retto";
const wasm = (await WebAssembly.instantiate(await readFile(site + "/validator.wasm"))).instance.exports;
function check(input) {
  const bytes = Buffer.from(input);
  const address = wasm.buffer();
  if (bytes.length <= wasm.capacity()) new Uint8Array(wasm.memory.buffer, address, bytes.length).set(bytes);
  const length = wasm.check(bytes.length);
  return Buffer.from(wasm.memory.buffer, address, length).toString();
}

const defaults = await readFile(site + "/config.toml", "utf8");
const cases = [
  ["", true], [defaults, true], ["[gaps]\ninner = 0", true],
  ["[animation]\ntype = 'easing'", true],
  ["[displays.'Écran'.gaps]\nouter = 4", true],
  ["[gaps\nouter = 1", false], ["[gaps]\ninner = -1", false],
  ["[general]\nunknown = true", false], ["[animation.spring]\nmass = nan", false],
  ["[cycling]\nratios = []", false], ["[keybindings]\n'alt+s' = 'layout:typo'", false],
  ["[keybindings]\n'alt+a' = 'restore'\n'option+a' = 'center'", false],
  ["[keybindings]\n'a' = 'center'", false], ["[layouts.demo]\nwidth = 2", false],
];

const home = await mkdtemp(join(tmpdir(), "retto-validator-"));
try {
  const dir = join(home, ".config", "retto");
  await mkdir(dir, { recursive: true });
  for (const [input, valid] of cases) {
    await writeFile(join(dir, "config.toml"), input);
    const cli = spawnSync(process.argv[2] ?? "target/release/examples/site", ["check"], { env: { HOME: home }, encoding: "utf8" });
    const error = check(input);
    assert.equal(error === "", valid, input);
    assert.equal(cli.status, valid ? 0 : 1, input);
    if (!valid) assert.equal(cli.stderr.trim(), "retto: " + error.trim());
  }
  assert.match(check([255]), /UTF-8/);
  assert.match(check(" ".repeat(wasm.capacity() + 1)), /too large/);
  assert.equal(check(" ".repeat(wasm.capacity())), "");
  console.log("Browser checker matches retto check on " + cases.length + " cases; size and UTF-8 checks passed.");
} finally {
  await rm(home, { recursive: true, force: true });
}
