import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

const SOURCE_DIRECTORY = join(import.meta.dir, "../../native/taide-native-app/src");
const EDITOR_FILE = "domains/editor.rs";
const APPLICATION_FILE = "application.rs";
const NON_CANDIDATE_STATE_FIELDS = ["surface", "typescript"];
const ROOT_KEPT_FIELDS = [
  "indentation_request", "lsp_status_appearance", "status_editor_appearance",
  "status_chord_appearance", "problems_appearance", "editor", "editor_display_colors",
  "editor_bracket_colors", "editor_sticky_colors", "reveals", "failure_log",
];
const SURFACES_FIELDS_WITH_OTHER_DATA = ["focused", "document_edits", "fold_commands", "editor_sticky_scroll"];

const read = (path) => readFileSync(join(SOURCE_DIRECTORY, path), "utf8");

const stateFields = () => {
  const text = read(EDITOR_FILE);
  const body = text.slice(text.indexOf("pub(crate) struct State {"));
  return [...body.slice(0, body.indexOf("\n}\n")).matchAll(/^    pub\(crate\) (\w+):/gm)]
    .map((match) => match[1])
    .filter((field) => !NON_CANDIDATE_STATE_FIELDS.includes(field));
};

const blockKind = (header) => {
  if (header.includes("AppSurfaces")) {
    return "surfaces";
  }
  return header.includes("NativeApplication") ? "application" : "other";
};

const segment = (text) => {
  const lines = text.split("\n");
  const spans = lines
    .flatMap((line, index) => (line.startsWith("impl") ? [index] : []))
    .map((start) => ({ start, end: lines.findIndex((line, index) => index > start && line === "}") }));
  const isInSpan = (index) => spans.some((span) => index >= span.start && index <= span.end);
  return {
    done: spans.map((span) => ({
      kind: blockKind(lines[span.start]),
      text: lines.slice(span.start, span.end + 1).join("\n"),
    })),
    other: lines.filter((_, index) => !isInSpan(index)).join("\n"),
  };
};

const count = (text, pattern) => [...text.matchAll(new RegExp(pattern, "g"))].length;

const direct = (field) => `self\\s*\\.\\s*${field}\\b(?!\\s*\\()`;
const throughState = (field) => `self\\s*\\.\\s*editor_state\\s*\\.\\s*${field}\\b(?!\\s*\\()`;

const files = [
  EDITOR_FILE,
  ...readdirSync(join(SOURCE_DIRECTORY, "domains"))
    .filter((name) => name.endsWith(".rs") && `domains/${name}` !== EDITOR_FILE)
    .map((name) => `domains/${name}`)
    .sort(),
  "git-editor.rs",
  APPLICATION_FILE,
];

const label = (path) => relative("domains", path).replace(/^\.\.\//, "").replace(/\.rs$/, "");

const segments = new Map(files.map((path) => [path, segment(read(path))]));

const usage = (field, isMoved) =>
  files.map((path) => {
    const segmented = segments.get(path);
    const blockCount = (kind) =>
      segmented.done
        .filter((block) => block.kind === kind)
        .reduce((total, block) => total + count(block.text, kind === "application" && isMoved ? throughState(field) : direct(field)), 0);
    const surfaces = SURFACES_FIELDS_WITH_OTHER_DATA.includes(field) ? 0 : blockCount("surfaces");
    const outsideImpl =
      count(segmented.other, direct(field)) +
      count(segmented.other, throughState(field)) +
      segmented.done
        .filter((block) => block.kind === "other")
        .reduce((total, block) => total + count(block.text, throughState(field)), 0);
    return { path, application: blockCount("application"), surfaces, outsideImpl };
  });

const row = (field, isMoved) => {
  const perFile = usage(field, isMoved);
  const editor = perFile.filter((entry) => entry.path === EDITOR_FILE).reduce((total, entry) => total + entry.application + entry.surfaces, 0);
  const outsideParts = perFile
    .filter((entry) => entry.path !== EDITOR_FILE)
    .map((entry) => ({
      name: entry.path === APPLICATION_FILE ? "application(AppSurfaces)" : label(entry.path),
      value: entry.path === APPLICATION_FILE ? entry.surfaces : entry.application + entry.surfaces,
    }))
    .filter((part) => part.value > 0);
  const outside = outsideParts.reduce((total, part) => total + part.value, 0);
  const excluded = perFile.find((entry) => entry.path === APPLICATION_FILE).application;
  const stray = perFile.reduce((total, entry) => total + entry.outsideImpl, 0);
  const isConsistent = isMoved ? editor >= outside : outside > editor;
  const breakdown = outsideParts.map((part) => `${part.name} ${part.value}`).join(", ");
  return `| \`${field}\` | ${editor} | ${outside}${breakdown === "" ? "" : ` (${breakdown})`} | ${excluded} | ${isMoved ? "이동" : "루트"}${isConsistent ? "" : " (집계 반대)"}${stray === 0 ? "" : ` (impl 밖 ${stray})`} |`;
};

const header = [
  "| 필드 | 편집기 | 편집기 밖 | application.rs impl NativeApplication (세지 않음) | 판정 |",
  "| --- | --- | --- | --- | --- |",
];

console.log(
  [
    ...header,
    ...stateFields().map((field) => row(field, true)),
    ...ROOT_KEPT_FIELDS.map((field) => row(field, false)),
  ].join("\n"),
);
