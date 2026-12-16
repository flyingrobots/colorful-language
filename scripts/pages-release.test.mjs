import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parse } from "yaml";

function workflow(name) {
  return parse(readFileSync(new URL(`../.github/workflows/${name}.yml`, import.meta.url), "utf8"));
}

const pages = workflow("pages");
const release = workflow("release");
const repository = "flyingrobots/colorful-language";
const tag = "v0.4.3";
const commit = "e".repeat(40);
const latest = { tag_name: tag, draft: false, prerelease: false, published_at: "2026-12-14T20:57:40Z" };
const run = {
  id: 42, head_branch: tag, head_sha: commit, event: "push", conclusion: "success",
  status: "completed", path: ".github/workflows/release.yml", head_repository: { full_name: repository },
};

test("only publication after the public VSIX check signals Pages", () => {
  const steps = release.jobs.release.steps;
  assert.equal(steps.at(-2).name, "Verify GitHub Release VSIX");
  const signal = steps.at(-1);
  assert.equal(signal.if, "github.event_name == 'push'");
  assert.match(signal.run, /gh api .*\/dispatches/u);
  assert.match(signal.run, /event_type=playground-release/u);
  assert.ok(signal.run.includes("client_payload[run_id]=$GITHUB_RUN_ID"));
});

test("Pages has no push trigger or selectable build ref", () => {
  assert.deepEqual(pages.on, {
    repository_dispatch: { types: ["playground-release"] },
    workflow_dispatch: null,
  });
  assert.equal(pages.jobs.select.if, "github.ref == 'refs/heads/main'");
  assert.deepEqual(pages.jobs.select.permissions, { actions: "read", contents: "read" });
  assert.ok(pages.jobs.select.steps.some((step) => step.run === "node scripts/pages-release.mjs"));
  assert.deepEqual(Object.keys(pages.jobs).filter((name) =>
    pages.jobs[name].permissions?.pages === "write"), ["deploy"]);
});

test("failed dispatch preserves the successful release for manual recovery", () => {
  const signal = release.jobs.release.steps.at(-1);
  const result = spawnSync("bash", ["-eo", "pipefail", "-c", `gh() { return 1; }\n${signal.run}`], {
    encoding: "utf8",
    env: { GITHUB_REPOSITORY: repository, GITHUB_RUN_ID: "42" },
  });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /::warning::.*gh workflow run pages\.yml --ref main/u);
});

test("build, pre-deploy check and live smoke use the selected release identity", () => {
  const { build, deploy, verify } = pages.jobs;
  for (const job of [build, verify]) {
    const checkout = job.steps.find((step) => step.uses?.startsWith("actions/checkout@"));
    assert.equal(checkout.with.ref, "${{ needs.select.outputs.commit }}");
    assert.equal(checkout.with["persist-credentials"], false);
  }
  const manifest = build.steps.find((step) => step.run?.includes("dist/build.json"));
  const smoke = verify.steps.find((step) => step.run?.includes("instantiate(wasmBytes)"));
  for (const step of [manifest, deploy.steps.at(-2), smoke]) {
    assert.equal(step.env.RELEASE_TAG, "${{ needs.select.outputs.tag }}");
    assert.equal(step.env.RELEASE_SHA, "${{ needs.select.outputs.commit }}");
  }
  assert.match(deploy.steps.at(-2).run, /releases\/latest/u);
  assert.match(deploy.steps.at(-2).run, /commits\//u);
  assert.match(deploy.steps.at(-1).uses, /^actions\/deploy-pages@/u);
  assert.match(smoke.run, /assert\.equal\(engine\.version\(\)\.trim\(\), .*build\.version/u);
  for (const field of ["ref", "version", "commit"]) {
    assert.ok(manifest.run.includes(field + ":") && smoke.run.includes("build." + field));
  }
});

async function select(overrides = {}) {
  const { selectRelease } = await import("./pages-release.mjs");
  return selectRelease({ latest, repository, commit, run, ...overrides });
}

test("accepts the published stable release and its own successful tag build", async () => {
  assert.deepEqual(await select(), { tag, commit });
});

test("waits for the same publishing run and never substitutes a successful retry", async () => {
  const { publishingRun } = await import("./pages-release.mjs");
  const pending = { ...run, status: "in_progress", conclusion: null };
  const replies = [pending, run];
  const api = (path) => {
    assert.equal(path, "actions/runs/42");
    return replies.shift();
  };
  assert.equal(await publishingRun("42", api, async () => {}), run);
  const failed = { ...run, conclusion: "failure" };
  assert.equal(await publishingRun("42", () => failed), failed);
  await assert.rejects(publishingRun("42", () => pending, async () => {}), /did not finish/u);
  for (const id of [undefined, "", "0", "../42", "42?attempt=1"]) {
    await assert.rejects(publishingRun(id, () => assert.fail("unexpected lookup")), /run ID/u);
  }
});

test("refuses drafts, prereleases, invalid versions and missing publication", async () => {
  for (const change of [
    { draft: true }, { prerelease: true }, { published_at: null },
    { tag_name: "main" }, { tag_name: "v0.4.3-rc1" }, { tag_name: "v1.0.0\nextra" },
  ]) {
    await assert.rejects(select({ latest: { ...latest, ...change } }), /published stable/u);
  }
});

test("refuses dry runs, stale tags, moved tags, pending or failed runs and foreign workflows", async () => {
  for (const change of [
    { event: "workflow_dispatch" }, { head_branch: "v0.4.2" }, { head_sha: "a".repeat(40) },
    { status: "in_progress" }, { conclusion: "failure" }, { conclusion: "cancelled" },
    { path: ".github/workflows/ci.yml" }, { head_repository: { full_name: "other/repo" } },
  ]) {
    await assert.rejects(select({ run: { ...run, ...change } }), /successful release/u);
  }
});
