// Fails unless a release tag is "v" + the version in all five release files.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));

/** The version in the [package] table of a Cargo.toml. */
function cargoVersion(text) {
  const table = text.split(/^(?=\[)/m).find((part) => /^\[package\]/.test(part));
  return table?.match(/^version\s*=\s*"([^"]*)"/m)?.[1];
}

/**
 * The version of the `mod-central` package in a Cargo.lock.
 * Other `[[package]]` entries are ignored, even when their version matches the tag.
 */
function cargoLockVersion(text) {
  const blocks = text.split(/^\[\[package\]\]\s*$/m);
  for (const block of blocks) {
    const name = block.match(/^name\s*=\s*"([^"]*)"/m)?.[1];
    if (name === "mod-central") return block.match(/^version\s*=\s*"([^"]*)"/m)?.[1];
  }
}

/**
 * Both versions recorded for the root package in a lockfile v3 `package-lock.json`.
 * A single shared version is returned only when the top-level `version` and
 * `packages[""].version` are present and equal; otherwise the result names
 * whichever field is missing or how the two values differ.
 */
function packageLockVersion(lock) {
  const top = typeof lock?.version === "string" && lock.version !== "" ? lock.version : undefined;
  const rootPackage = lock?.packages?.[""];
  const nested =
    typeof rootPackage?.version === "string" && rootPackage.version !== "" ? rootPackage.version : undefined;
  if (top && nested && top === nested) return top;
  if (!top && !nested) return undefined;
  return `top-level ${top ?? "(none)"}, packages[""] ${nested ?? "(none)"}`;
}

export function readVersions(dir = root) {
  const read = (file) => readFileSync(join(dir, file), "utf8");
  return {
    "package.json": JSON.parse(read("package.json")).version,
    "package-lock.json": packageLockVersion(JSON.parse(read("package-lock.json"))),
    "src-tauri/Cargo.toml": cargoVersion(read("src-tauri/Cargo.toml")),
    "src-tauri/Cargo.lock": cargoLockVersion(read("src-tauri/Cargo.lock")),
    "src-tauri/tauri.conf.json": JSON.parse(read("src-tauri/tauri.conf.json")).version,
  };
}

/** Returns one message per release file that does not match the tag. */
export function checkTag(tag, versions) {
  return Object.entries(versions)
    .filter(([, version]) => !version || tag !== `v${version}`)
    .map(([file, version]) => `tag "${tag}" does not match ${file}, which has version "${version ?? "(none)"}"`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const errors = checkTag(process.argv[2] ?? "", readVersions());
  if (errors.length > 0) {
    for (const error of errors) console.error(error);
    process.exit(1);
  }
  console.log("Tag matches the version in every release file.");
}
