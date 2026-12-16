// Resolve a Pages build from a published release. The workflow's own ref is
// main so that the protected github-pages environment can accept the job.
import { execFileSync } from "node:child_process";
import { appendFileSync, readFileSync } from "node:fs";
import { setTimeout as delay } from "node:timers/promises";

function stableTag(latest) {
  if (latest?.draft !== false || latest.prerelease !== false || !latest.published_at ||
      !/^v(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)$/u.test(latest.tag_name)) {
    throw new Error("Pages requires a published stable vX.Y.Z release");
  }
  return latest.tag_name;
}

export function selectRelease({ latest, repository, commit, run }) {
  const tag = stableTag(latest);
  if (!/^[0-9a-f]{40}$/u.test(commit) || run?.status !== "completed" ||
      run.conclusion !== "success" || run.event !== "push" ||
      run.path !== ".github/workflows/release.yml" ||
      run.head_repository?.full_name !== repository ||
      run.head_branch !== tag || run.head_sha !== commit) {
    throw new Error(`No matching successful release run for ${tag} at ${commit}`);
  }
  return { tag, commit };
}

// The final tag-only step dispatches Pages before GitHub records the run's
// conclusion. Wait for that exact run, never a different build of the tag.
export async function publishingRun(id, api, sleep = delay) {
  if (typeof id !== "string" || !/^[1-9]\d*$/u.test(id)) {
    throw new Error("Missing or invalid publishing run ID");
  }
  for (let attempt = 0; attempt < 30; attempt++) {
    const run = api(`actions/runs/${id}`);
    if (run.status === "completed") return run;
    await sleep(10_000);
  }
  throw new Error(`Release run ${id} did not finish in time`);
}

function command(program, ...args) {
  return execFileSync(program, args, { encoding: "utf8", timeout: 30_000 }).trim();
}

if (import.meta.main) {
  const repository = process.env.GITHUB_REPOSITORY;
  const api = (path) => JSON.parse(command("gh", "api", `repos/${repository}/${path}`));
  const latest = api("releases/latest");
  const tag = stableTag(latest);
  const commit = command("git", "rev-parse", "--verify", `refs/tags/${tag}^{commit}`);
  command("git", "merge-base", "--is-ancestor", commit, "origin/main");

  let run;
  if (process.env.GITHUB_EVENT_NAME === "repository_dispatch") {
    const event = JSON.parse(readFileSync(process.env.GITHUB_EVENT_PATH, "utf8"));
    run = await publishingRun(event.client_payload?.run_id, api);
  } else if (process.env.GITHUB_EVENT_NAME === "workflow_dispatch") {
    const history = api(`actions/workflows/release.yml/runs?head_sha=${commit}&event=push&status=success`);
    run = history.workflow_runs.find((entry) => entry.head_branch === tag);
  } else {
    throw new Error("Unexpected Pages event");
  }
  selectRelease({ latest, repository, commit, run });
  appendFileSync(process.env.GITHUB_OUTPUT, `tag=${tag}\ncommit=${commit}\n`);
  console.log(`Selected ${tag} at ${commit} from release run ${run.id}`);
}
