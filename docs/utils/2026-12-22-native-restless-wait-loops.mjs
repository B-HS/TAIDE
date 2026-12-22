import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";

const ROOT = join(import.meta.dirname, "..", "..");
const APP = join(ROOT, "native", "taide-native-app");
const SOURCE_DIRECTORIES = [join(APP, "src"), join(APP, "tests")];
const LOOP_HEADER = /^(\s*)(?:let [^=]+= )?(?:'\w+: )?(?:loop \{|while\b)/;
const CLOCK = /Instant::now\(\)|\.elapsed\(\)/;
const REST = /idle_step::idle|sleep\(|yield_now\(|recv_timeout\(|wait_timeout\(|park_timeout\(|\.await\b/;
const TEST_MODULE = /#\[cfg\(test\)\]\s*(?:pub(?:\([a-z]+\))? )?mod \w+ \{/;

const walk = (directory) =>
  readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return walk(path);
    return entry.name.endsWith(".rs") ? [path] : [];
  });

const loopEnd = (lines, start, indent) => {
  const close = new RegExp(`^${indent}\\}`);
  const end = lines.findIndex((line, index) => index > start && close.test(line) && !line.trimEnd().endsWith("{"));
  return end === -1 ? lines.length - 1 : end;
};

const isTestLine = (path, lines, index) => {
  if (/-tests\.rs$|\/tests\//.test(path)) return true;
  const module = lines.findIndex((_, line) => TEST_MODULE.test(lines.slice(line, line + 2).join("\n")));
  return module !== -1 && index > module;
};

const rows = SOURCE_DIRECTORIES.flatMap(walk)
  .sort()
  .flatMap((path) => {
    const lines = readFileSync(path, "utf8").split("\n");
    return lines.flatMap((line, index) => {
      const header = line.match(LOOP_HEADER);
      if (!header || !isTestLine(path, lines, index)) return [];
      const body = lines.slice(index, loopEnd(lines, index, header[1]) + 1).join("\n");
      if (!CLOCK.test(body) || REST.test(body)) return [];
      return [`${relative(APP, path)}:${index + 1}: ${line.trim()}`];
    });
  });

for (const row of rows) console.log(row);
console.log(`restless wait loops: ${rows.length}`);
