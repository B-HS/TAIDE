import { readFileSync } from "node:fs";
import { join } from "node:path";

const REPOSITORY = join(import.meta.dirname, "..", "..");
const LOCK_DIRECTORIES = [
  ".",
  "native/taide-native-app",
  "native/taide-native-ui",
  "native/taide-native-editor",
  "native/taide-native-syntax",
  "native/taide-native-terminal",
  "native/taide-native-retained",
  "native/taide-remote-web",
];
const AUTHORED_PREFIX = "taide";

const parseEntry = (entry) => {
  const [name, version] = entry.split(" ");
  return { name, version };
};

const report = (directory) => {
  const lock = Bun.TOML.parse(readFileSync(join(REPOSITORY, directory, "Cargo.lock"), "utf8"));
  const packages = lock.package;
  const resolve = ({ name, version }) => {
    const candidates = packages.filter((candidate) => candidate.name === name && (version === undefined || candidate.version === version));
    if (candidates.length !== 1) throw new Error(`${directory}: ambiguous ${name} ${version ?? ""} (${candidates.length})`);
    return candidates[0];
  };
  const local = packages.filter((candidate) => candidate.source === undefined);
  const authored = local.filter((candidate) => candidate.name.startsWith(AUTHORED_PREFIX));
  const forks = local.filter((candidate) => !candidate.name.startsWith(AUTHORED_PREFIX));
  const direct = new Map();
  for (const owner of authored) {
    for (const dependency of (owner.dependencies ?? []).map(parseEntry).map(resolve)) {
      if (dependency.source === undefined) continue;
      direct.set(`${dependency.name}@${dependency.version}`, dependency);
    }
  }
  const forkNames = new Set(forks.map((fork) => fork.name));
  const directForks = new Set(
    authored.flatMap((owner) => (owner.dependencies ?? []).map(parseEntry).map(({ name }) => name).filter((name) => forkNames.has(name))),
  );
  const external = [...direct.keys()].sort((left, right) => left.localeCompare(right));
  const gitSources = [...direct.values()].filter((dependency) => dependency.source.startsWith("git+")).map((dependency) => `${dependency.name}@${dependency.version}`);
  console.log(`### ${directory === "." ? "루트" : directory}/Cargo.lock`);
  console.log(`- 패키지 ${packages.length}개, TAIDE 작성 path ${authored.length}개, vendored path ${forks.length}개(${forks.map((fork) => `${fork.name}@${fork.version}`).join(", ") || "없음"}), 그중 TAIDE crate가 직접 쓰는 fork ${directForks.size}개`);
  console.log(`- 외부 직접 의존 ${external.length}개${gitSources.length > 0 ? ` (git 출처: ${gitSources.join(", ")})` : ""}: ${external.join(", ")}`);
  console.log("");
};

for (const directory of LOCK_DIRECTORIES) report(directory);
