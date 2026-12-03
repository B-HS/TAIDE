import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { gunzipSync } from "node:zlib";

const REPOSITORY = join(import.meta.dirname, "..", "..");
const VENDOR_ROOT = join(REPOSITORY, "native", "vendor");
const DEFAULT_CARGO_HOME = "/Users/hyunseokbyun/development/rust/cargo";
const CRATES_IO_INDEX = "index.crates.io-1949cf8c6b5b557f";
const CRATE_CACHE = join(process.env.CARGO_HOME ?? DEFAULT_CARGO_HOME, "registry", "cache", CRATES_IO_INDEX);
const TAR_BLOCK = 512;
const OCTAL_RADIX = 8;
const UNSAFE_PATTERN = /\bunsafe\b/;
const RUST_EXTENSION = ".rs";
const DETAIL_LIMIT = 40;

const FORKS = [
  { folder: "eframe", crate: "eframe-0.36.2" },
  { folder: "egui-input", crate: "egui-0.36.2" },
  { folder: "vte", crate: "vte-0.15.0" },
  { folder: "alacritty-terminal", crate: "alacritty_terminal-0.26.0" },
  { folder: "wry-preview", crate: "wry-0.55.1" },
  { folder: "cfb-retained", crate: "cfb-0.14.0" },
  { folder: "zip-retained", crate: "zip-8.6.0" },
];

const text = (buffer, start, end) => {
  const slice = buffer.subarray(start, end);
  const terminator = slice.indexOf(0);
  return slice.subarray(0, terminator === -1 ? slice.length : terminator).toString("utf8");
};

const octal = (buffer, start, end) => Number.parseInt(text(buffer, start, end).trim() || "0", OCTAL_RADIX);

const paxPath = (body) => {
  const record = body
    .toString("utf8")
    .split("\n")
    .map((line) => line.slice(line.indexOf(" ") + 1))
    .find((line) => line.startsWith("path="));
  return record === undefined ? undefined : record.slice("path=".length);
};

const readCrate = (crate) => {
  const archive = gunzipSync(readFileSync(join(CRATE_CACHE, `${crate}.crate`)));
  const files = new Map();
  const prefix = `${crate}/`;
  let offset = 0;
  let pendingName;
  while (offset + TAR_BLOCK <= archive.length) {
    const header = archive.subarray(offset, offset + TAR_BLOCK);
    if (header.every((byte) => byte === 0)) break;
    const size = octal(header, 124, 136);
    const type = String.fromCharCode(header[156] || 48);
    const isUstar = text(header, 257, 263) === "ustar" && text(header, 263, 265) === "00";
    const headerName = isUstar && text(header, 345, 500) ? `${text(header, 345, 500)}/${text(header, 0, 100)}` : text(header, 0, 100);
    const body = archive.subarray(offset + TAR_BLOCK, offset + TAR_BLOCK + size);
    offset += TAR_BLOCK + Math.ceil(size / TAR_BLOCK) * TAR_BLOCK;
    if (type === "L") {
      pendingName = text(body, 0, body.length);
      continue;
    }
    if (type === "x") {
      pendingName = paxPath(body) ?? pendingName;
      continue;
    }
    if (type === "g") continue;
    const name = pendingName ?? headerName;
    pendingName = undefined;
    if (type !== "0" || !name.startsWith(prefix)) continue;
    files.set(name.slice(prefix.length), Buffer.from(body));
  }
  return files;
};

const readTree = (root) => {
  const files = new Map();
  const walk = (directory) => {
    for (const entry of readdirSync(directory)) {
      const path = join(directory, entry);
      if (statSync(path).isDirectory()) {
        walk(path);
        continue;
      }
      files.set(relative(root, path), readFileSync(path));
    }
  };
  walk(root);
  return files;
};

const unsafeLines = (buffer) =>
  buffer
    .toString("utf8")
    .split("\n")
    .map((line, index) => ({ line: index + 1, text: line.trim() }))
    .filter(({ text: line }) => UNSAFE_PATTERN.test(line));

const newUnsafe = (upstream, fork) => {
  const remaining = new Map();
  for (const { text: line } of upstream === undefined ? [] : unsafeLines(upstream)) {
    remaining.set(line, (remaining.get(line) ?? 0) + 1);
  }
  return unsafeLines(fork).filter(({ text: line }) => {
    const count = remaining.get(line) ?? 0;
    if (count === 0) return true;
    remaining.set(line, count - 1);
    return false;
  });
};

const sameIgnoringEof = (left, right) => left.toString("utf8").trimEnd() === right.toString("utf8").trimEnd();

const compare = ({ folder, crate }) => {
  const upstream = readCrate(crate);
  const fork = readTree(join(VENDOR_ROOT, folder));
  const common = [...fork.keys()].filter((path) => upstream.has(path)).sort();
  const identical = common.filter((path) => upstream.get(path).equals(fork.get(path)));
  const eofOnly = common.filter((path) => !upstream.get(path).equals(fork.get(path)) && sameIgnoringEof(upstream.get(path), fork.get(path)));
  const changed = common.filter((path) => !upstream.get(path).equals(fork.get(path)) && !sameIgnoringEof(upstream.get(path), fork.get(path)));
  const forkOnly = [...fork.keys()].filter((path) => !upstream.has(path)).sort();
  const upstreamOnly = [...upstream.keys()].filter((path) => !fork.has(path)).sort();
  const touchedRust = [...changed, ...forkOnly].filter((path) => path.endsWith(RUST_EXTENSION));
  const introduced = touchedRust.flatMap((path) => newUnsafe(upstream.get(path), fork.get(path)).map((hit) => ({ path, ...hit })));
  const unsafeCount = (files, paths) => paths.reduce((total, path) => total + (files.has(path) ? unsafeLines(files.get(path)).length : 0), 0);
  return {
    folder,
    crate,
    upstreamFiles: upstream.size,
    forkFiles: fork.size,
    common: common.length,
    identical: identical.length,
    eofOnly,
    changed,
    forkOnly,
    upstreamOnlyCount: upstreamOnly.length,
    upstreamOnlySample: upstreamOnly.slice(0, DETAIL_LIMIT),
    touchedRustUnsafe: { upstream: unsafeCount(upstream, touchedRust), fork: unsafeCount(fork, touchedRust) },
    introduced,
  };
};

const lineDiff = (before, after) => {
  const left = before.toString("utf8").split("\n");
  const right = after.toString("utf8").split("\n");
  const width = right.length + 1;
  const table = new Int32Array((left.length + 1) * width);
  for (let i = left.length - 1; i >= 0; i -= 1) {
    for (let j = right.length - 1; j >= 0; j -= 1) {
      table[i * width + j] = left[i] === right[j] ? table[(i + 1) * width + j + 1] + 1 : Math.max(table[(i + 1) * width + j], table[i * width + j + 1]);
    }
  }
  const output = [];
  let i = 0;
  let j = 0;
  while (i < left.length || j < right.length) {
    if (i < left.length && j < right.length && left[i] === right[j]) {
      i += 1;
      j += 1;
      continue;
    }
    if (j < right.length && (i === left.length || table[i * width + j + 1] >= table[(i + 1) * width + j])) {
      output.push(`+${j + 1}: ${right[j]}`);
      j += 1;
      continue;
    }
    output.push(`-${i + 1}: ${left[i]}`);
    i += 1;
  }
  return output;
};

const TAIL_BYTES = 4;
const [detailFolder, ...detailPaths] = process.argv.slice(2);
if (detailFolder !== undefined) {
  const fork = FORKS.find(({ folder }) => folder === detailFolder);
  const upstream = readCrate(fork.crate);
  for (const path of detailPaths) {
    const forkFile = readFileSync(join(VENDOR_ROOT, fork.folder, path));
    const upstreamFile = upstream.get(path);
    console.log(`### ${fork.folder}/${path}`);
    if (upstreamFile === undefined) {
      console.log("(fork only)");
      continue;
    }
    console.log(`tail upstream=${JSON.stringify(upstreamFile.subarray(-TAIL_BYTES).toString("utf8"))} fork=${JSON.stringify(forkFile.subarray(-TAIL_BYTES).toString("utf8"))}`);
    for (const line of lineDiff(upstreamFile, forkFile)) console.log(line);
  }
  process.exit(0);
}

for (const result of FORKS.map(compare)) {
  console.log(`## ${result.folder} <- ${result.crate}`);
  console.log(`upstream=${result.upstreamFiles} fork=${result.forkFiles} common=${result.common} identical=${result.identical} eofOnly=${result.eofOnly.length} changed=${result.changed.length} forkOnly=${result.forkOnly.length} upstreamOnly=${result.upstreamOnlyCount}`);
  console.log(`changed: ${result.changed.join(", ")}`);
  console.log(`forkOnly: ${result.forkOnly.join(", ")}`);
  console.log(`eofOnly: ${result.eofOnly.slice(0, DETAIL_LIMIT).join(", ")}`);
  console.log(`upstreamOnly(sample): ${result.upstreamOnlySample.join(", ")}`);
  console.log(`unsafe lines in changed+forkOnly .rs: upstream=${result.touchedRustUnsafe.upstream} fork=${result.touchedRustUnsafe.fork}`);
  console.log(`introduced unsafe lines: ${result.introduced.length}`);
  for (const hit of result.introduced) console.log(`  ${hit.path}:${hit.line}: ${hit.text}`);
}
