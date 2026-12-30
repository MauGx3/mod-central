import assert from "node:assert/strict";
import { test } from "node:test";
import { checkTag, readVersions } from "./check-release-version.mjs";

const same = (version) => ({ "package.json": version, "src-tauri/Cargo.toml": version, "src-tauri/tauri.conf.json": version });

test("accepts a tag that matches every manifest", () => {
  assert.deepEqual(checkTag("v0.1.0-beta.1", same("0.1.0-beta.1")), []);
  assert.deepEqual(checkTag("v0.1.0", same("0.1.0")), []);
});

test("rejects a tag that differs from the version", () => {
  assert.equal(checkTag("v0.1.0", same("0.1.0-beta.1")).length, 3);
  assert.equal(checkTag("0.1.0", same("0.1.0")).length, 3);
});

test("names the manifest that was not bumped", () => {
  const errors = checkTag("v0.2.0", { ...same("0.2.0"), "src-tauri/Cargo.toml": "0.1.0" });
  assert.equal(errors.length, 1);
  assert.match(errors[0], /Cargo\.toml/);
});

test("rejects a manifest with no version", () => {
  assert.equal(checkTag("vundefined", same(undefined)).length, 3);
});

test("the manifests in this repository agree", () => {
  const versions = readVersions();
  assert.deepEqual(checkTag(`v${versions["package.json"]}`, versions), []);
});
