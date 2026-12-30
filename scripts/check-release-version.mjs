// Fails unless a release tag is "v" + the version in all three manifests.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));

/** The version in the [package] table of a Cargo.toml. */
function cargoVersion(text) {
  const table = text.split(/^(?=\[)/m).find((part) => /^\[package\]/.test(part));
  return table?.match(/^version\s*=\s*"([^"]*)"/m)?.[1];
}

export function readVersions(dir = root) {
  const read = (file) => readFileSync(join(dir, file), "utf8");
  return {
    "package.json": JSON.parse(read("package.json")).version,
    "src-tauri/Cargo.toml": cargoVersion(read("src-tauri/Cargo.toml")),
    "src-tauri/tauri.conf.json": JSON.parse(read("src-tauri/tauri.conf.json")).version,
  };
}

/** Returns one message per manifest that does not match the tag. */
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
  console.log("Tag matches the version in every manifest.");
}
