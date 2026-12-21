import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";

const ROOT = join(import.meta.dirname, "..", "..");
const APP = join(ROOT, "native", "taide-native-app");
const SOURCE_DIRECTORIES = [join(APP, "src"), join(APP, "tests")];
const YIELD = /(std::thread|tokio::task)::yield_now\(\)/;
const IDLE = /idle_step::(idle|idle_async)\(/;
const FUNCTION = /^(\s*)(pub(\([a-z]+\))? )?(async )?fn ([^\s(<]+)/;
const LOOP_HEADER = /^\s*(let [^=]+= )?(loop \{|while |for |'\w+: loop)/;
const PAINT_CALL = /(?<![.\w])send\(|\b\w*(step|paint|frame|run_ui|draw|render)\w*\(/;
const LOGIC_CALL = /App::logic\(|\blogic\(/;
const NOT_FRAME_CALL = /\b(frame_rect|framed|frames_since|settled|request_repaint|painted)\w*\(/g;

const walk = (directory) =>
  readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return walk(path);
    return entry.name.endsWith(".rs") ? [path] : [];
  });

const files = SOURCE_DIRECTORIES.flatMap(walk).sort();
const sources = new Map(files.map((path) => [path, readFileSync(path, "utf8").split("\n")]));

const indentOf = (line) => line.length - line.trimStart().length;

const enclosingFunction = (lines, index) => {
  const indent = indentOf(lines[index]);
  for (let cursor = index; cursor >= 0; cursor -= 1) {
    const match = lines[cursor].match(FUNCTION);
    if (match && match[1].length < indent) {
      return { line: cursor, name: match[5], visibility: match[2]?.trim() ?? "", isAsync: Boolean(match[4]) };
    }
  }
  return { line: 0, name: "?", visibility: "", isAsync: false };
};

const enclosingLoop = (lines, index, functionLine) => {
  const indent = indentOf(lines[index]);
  for (let cursor = index - 1; cursor > functionLine; cursor -= 1) {
    if (LOOP_HEADER.test(lines[cursor]) && indentOf(lines[cursor]) < indent) return cursor;
  }
  return functionLine;
};

const isTestScope = (lines, index, path) => {
  if (/-tests\.rs$|\/tests\//.test(path)) return "검사 파일";
  for (let cursor = index; cursor >= 0; cursor -= 1) {
    if (/#\[cfg\(test\)\]/.test(lines[cursor])) return `#[cfg(test)] (${cursor + 1}행)`;
  }
  return "제품 코드";
};

const callPattern = (name) => new RegExp(`(^|[^\\w가-힣])${name.replace(/[^\w가-힣]/g, "")}\\(`, "g");

const callsIn = (lines, name) =>
  lines
    .filter((line) => !(FUNCTION.test(line) && line.includes(`fn ${name}`)))
    .reduce((total, line) => total + (line.match(callPattern(name)) ?? []).length, 0);

const moduleOf = (path) =>
  path
    .split("/")
    .at(-1)
    .replace(/^application-/, "")
    .replace(/\.rs$/, "")
    .replaceAll("-", "_");

const importingFiles = (path, name, visibility) => {
  if (!visibility) return 0;
  const module = moduleOf(path);
  const segments = module.split("_");
  const paths = [`${module}::`, ...(segments.length > 2 ? [`${segments.slice(1).join("_")}::`] : [])];
  return [...sources].filter(
    ([other, lines]) =>
      other !== path &&
      lines.some((line) => paths.some((prefix) => line.includes(prefix))) &&
      callsIn(lines, name) > 0,
  ).length;
};

const classify = (lines, index, loopLine) => {
  const header = lines[loopLine] ?? "";
  const body = lines
    .slice(loopLine, index + 1)
    .join("\n")
    .replace(NOT_FRAME_CALL, "");
  const hasPaint = PAINT_CALL.test(body);
  const hasLogic = LOGIC_CALL.test(body);
  if (/^\s*for /.test(header)) return "정해진 횟수";
  if (/while Instant::now\(\) < \w+ \{/.test(header) || /while \w+\.elapsed\(\) </.test(header)) return "시간 구간 프레임";
  if (hasPaint) return "프레임 동기 반복";
  if (hasLogic) return "logic만 도는 반복";
  return "상태만 보는 반복";
};

const rows = [];
for (const [path, lines] of sources) {
  lines.forEach((line, index) => {
    const isYield = YIELD.test(line);
    const isIdle = IDLE.test(line);
    if (!isYield && !isIdle) return;
    const owner = enclosingFunction(lines, index);
    const loopLine = enclosingLoop(lines, index, owner.line);
    const runtime = line.includes("tokio::task") || line.includes("idle_async") ? "tokio" : "std";
    rows.push({
      file: relative(APP, path),
      line: index + 1,
      runtime,
      state: isIdle ? "도우미" : "yield_now",
      kind: classify(lines, index, loopLine),
      owner: owner.name,
      visibility: owner.visibility || "-",
      calls: callsIn(lines, owner.name),
      importers: importingFiles(path, owner.name, owner.visibility),
      scope: isTestScope(lines, index, path),
    });
  });
}

const printTable = (header, lines) => {
  console.log(`| ${header.join(" | ")} |`);
  console.log(`| ${header.map(() => "---").join(" | ")} |`);
  for (const line of lines) console.log(`| ${line.join(" | ")} |`);
};

const shortName = (name) => (name.length > 40 ? `${name.slice(0, 40)}…` : name);

if (process.argv.includes("--summary")) {
  const byFile = Map.groupBy(rows, (row) => row.file);
  printTable(
    ["파일", "yield_now", "도우미", "종류별(yield_now)", "도우미 함수(같은 파일 호출/쓰는 다른 파일)", "범위"],
    [...byFile].map(([file, fileRows]) => {
      const remaining = fileRows.filter((row) => row.state === "yield_now");
      const kinds = Map.groupBy(remaining, (row) => `${row.kind}·${row.runtime}`);
      const helpers = [...new Set(fileRows.filter((row) => row.calls > 0).map((row) => `\`${row.owner}\`(${row.calls}/${row.importers}${row.state === "도우미" ? ", 바꿈" : ""})`))];
      return [
        file,
        String(remaining.length),
        String(fileRows.length - remaining.length),
        [...kinds].map(([kind, kindRows]) => `${kind} ${kindRows.length}`).join(", ") || "-",
        helpers.join(", ") || "-",
        [...new Set(fileRows.map((row) => row.scope))].join(", "),
      ];
    }),
  );
} else {
  printTable(
    ["파일", "행", "종류", "런타임", "상태", "둘러싼 함수", "공개", "같은 파일 호출", "쓰는 다른 파일", "범위"],
    rows.map((row) => [
      row.file,
      String(row.line),
      row.kind,
      row.runtime,
      row.state,
      `\`${shortName(row.owner)}\``,
      row.visibility,
      String(row.calls),
      String(row.importers),
      row.scope,
    ]),
  );
}
const count = (predicate) => rows.filter(predicate).length;
console.log("");
console.log(`yield_now ${count((row) => row.state === "yield_now")}, 도우미 ${count((row) => row.state === "도우미")}`);
for (const kind of [...new Set(rows.map((row) => row.kind))]) {
  console.log(`${kind}: yield_now ${count((row) => row.kind === kind && row.state === "yield_now")}, 도우미 ${count((row) => row.kind === kind && row.state === "도우미")}`);
}
