import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync,
  rmSync, symlinkSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const native = "colorful-language-v0.4.3-x86_64-unknown-linux-gnu.tar.gz";
const vsix = "colorful-language-0.4.3.vsix";
const zed = "colorful-language-v0.4.3-zed-source.tar.gz";
const editors = [["vscode", "code", "VS Code"], ["cursor", "cursor", "Cursor"]];

function command(path, body) {
  writeFileSync(path, `#!/bin/bash\nset -eu\n${body}\n`, { mode: 0o755 });
}

function fixture(t, mode = "pipe") {
  const home = mkdtempSync(join(tmpdir(), "colorful installer-"));
  t.after(() => rmSync(home, { recursive: true, force: true }));
  const tools = join(home, "tools");
  const bin = join(home, "bin");
  const cache = join(home, "cache/colorful-language/installer");
  const staged = join(home, "data/colorful-language/zed-v0.4.3");
  const saved = join(home, "Downloads", vsix);
  for (const path of [tools, bin, cache, join(home, "Downloads"), join(home, "zed-source")]) {
    mkdirSync(path, { recursive: true });
  }

  // Only these commands can run. Never consult a real editor, cargo, npm or curl.
  for (const name of ["awk", "basename", "bash", "cat", "chmod", "cmp", "cp", "dirname",
    "find", "gzip", "install", "mkdir", "mktemp", "rm", "tar"]) {
    const path = ["/usr/bin/", "/bin/"].map(prefix => prefix + name).find(existsSync);
    symlinkSync(path, join(tools, name));
  }
  const hashTool = existsSync("/usr/bin/sha256sum") ? "sha256sum" : "shasum";
  symlinkSync("/usr/bin/" + hashTool, join(tools, hashTool));
  symlinkSync(process.execPath, join(tools, "node"));
  command(join(tools, "uname"), 'if [[ $1 == -s ]]; then echo Linux; else echo x86_64; fi');
  command(join(tools, "curl"), `
while (( $# )); do
  case "$1" in
    https://*) url=$1 ;;
    -o) shift; out=$1 ;;
  esac
  shift
done
printf '%s\\n' "$url" >> "$HOME/requests"
if [[ $url == */releases/latest ]]; then
  printf '%s' "\${RELEASE_RESPONSE-200 https://github.com/flyingrobots/colorful-language/releases/tag/v0.4.3}"
  [[ -z \${RELEASE_FAILURE:-} ]]
  exit
fi
cp "$HOME/\${url##*/}" "$out"`);
  command(join(tools, "npm"), "exit 1");

  // Match the release archive layout and the two-space sha256sum sidecars.
  const folder = native.slice(0, -7);
  mkdirSync(join(home, folder));
  command(join(home, folder, "colorful"), "echo colorful 0.4.3");
  command(join(home, folder, "colorful-lsp"), "exit 0");
  writeFileSync(join(home, "zed-source/extension.toml"), 'id = "colorful"');
  execFileSync("/usr/bin/tar", ["-czf", native, folder], { cwd: home });
  execFileSync("/usr/bin/tar", ["-czf", zed, "zed-source"], { cwd: home });
  writeFileSync(join(home, vsix), "fixture VSIX");
  for (const asset of [native, vsix, zed]) {
    const sha = createHash("sha256").update(readFileSync(join(home, asset))).digest("hex");
    writeFileSync(join(home, asset + ".sha256"), `${sha}  ${asset}\n`);
  }

  // Only the prompts and rendering are doubles. Run both real entry points.
  const shell = join(home, "install.sh");
  const wizard = join(cache, "install-wizard.mjs");
  copyFileSync(join(import.meta.dirname, "install.sh"), shell);
  copyFileSync(join(import.meta.dirname, "install-wizard.mjs"), wizard);
  copyFileSync(wizard, join(home, "install-wizard.mjs"));
  function bijou(name, source) {
    const dir = join(cache, "node_modules/@flyingrobots", name);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, "package.json"), '{"type":"module","exports":"./index.js"}');
    writeFileSync(join(dir, "index.js"), source);
  }
  bijou("bijou-node", `
    export const createNodeContext = () => ({mode: ${JSON.stringify(mode)}, io: process.stdout});
  `);
  bijou("bijou", `
    export const box = text => text, badge = box, surfaceToString = box, kbd = box,
      stepper = () => "", headerBox = box, confirm = () => true,
      multiselect = () => process.env.SELECTION.split(",");
  `);

  function run(program, args, selection = "", overrides = {}) {
    const result = spawnSync(program, args, {
      cwd: home, encoding: "utf8", timeout: 10000, stdio: ["ignore", "pipe", "pipe"],
      env: {
        PATH: tools, HOME: home, SHELL: "/bin/bash", TMPDIR: home,
        XDG_DATA_HOME: join(home, "data"), XDG_CACHE_HOME: join(home, "cache"),
        COLORFUL_BASE_URL: "https://example.invalid/releases", SELECTION: selection, ...overrides,
      },
    });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    return result;
  }

  const editorLog = join(home, "invoked");
  function editor(name, status = 0) {
    command(join(tools, name), `
printf '%s\\n' "$@" > "$HOME/invoked"
[[ $# == 2 && $1 == --install-extension && \${2##*/} == "${vsix}" ]]
cmp "$2" "$HOME/${vsix}"
exit ${status}`);
  }
  return {
    home, tools, hashTool, bin, editor, editorLog, saved, staged, run,
    install: target => run("bash", [shell, "--editor", target, "--bin-dir", bin]),
    select: targets => run("node", [wizard, "--install-sh", shell, "--bin-dir", bin], targets),
  };
}

function requests(f) {
  const path = join(f.home, "requests");
  return existsSync(path) ? readFileSync(path, "utf8").trim().split("\n") : [];
}

const releases = "https://github.com/flyingrobots/colorful-language/releases";
const stable = releases + "/tag/v0.4.3";

test("a saved installer resolves the current stable tag on every run", t => {
  const f = fixture(t);
  for (const version of ["1.8.9", "2.0.1"]) {
    const result = f.run("bash", ["install.sh", "--print-version"], "", {
      RELEASE_RESPONSE: "200 " + releases + "/tag/v" + version,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, version + "\n");
  }
  assert.deepEqual(requests(f), [releases + "/latest", releases + "/latest"]);
  assert.equal(existsSync(join(f.home, ".local")), false);
});

test("a configured repository supplies the tag and every native asset", t => {
  const f = fixture(t);
  const source = "https://github.com/other/project/releases";
  const result = f.run("bash", ["install.sh", "--editor", "cli"], "", {
    COLORFUL_REPO: "other/project", COLORFUL_BASE_URL: "",
    RELEASE_RESPONSE: "200 " + source + "/tag/v0.4.3",
  });
  assert.equal(result.status, 0, result.stderr);
  const asset = source + "/download/v0.4.3/" + native;
  assert.deepEqual(requests(f), [source + "/latest", asset, asset + ".sha256"]);
});

test("pinned installs use the mirror without discovery and the flag wins", t => {
  for (const flag of [true, false]) {
    const f = fixture(t);
    const args = flag ? ["--version", "0.4.3"] : [];
    const result = f.run("bash", ["install.sh", "--editor", "cli", ...args], "", {
      COLORFUL_VERSION: flag ? "0.3.0" : "v0.4.3", RELEASE_FAILURE: "1",
    });
    assert.equal(result.status, 0, result.stderr);
    const asset = "https://example.invalid/releases/" + native;
    assert.deepEqual(requests(f), [asset, asset + ".sha256"]);
  }
});

test("the wizard rejects a missing pin before discovery or installation", t => {
  for (const pin of [["--version"], ["--version", ""]]) {
    const f = fixture(t);
    const wizard = join(f.home, "cache/colorful-language/installer/install-wizard.mjs");
    const result = f.run("node", [wizard, "--install-sh", join(f.home, "install.sh"), ...pin], "cli");
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /--version/);
    assert.deepEqual(requests(f), []);
    assert.equal(existsSync(join(f.home, ".local")), false);
  }
});

test("a failed lookup leaves a new destination absent", t => {
  const f = fixture(t);
  const result = f.run("bash", ["install.sh", "--editor", "cli"], "", { RELEASE_FAILURE: "1" });
  assert.notEqual(result.status, 0);
  assert.equal(existsSync(join(f.home, ".local")), false);
  assert.deepEqual(requests(f), [releases + "/latest"]);
});

test("help and invalid options finish before release discovery", t => {
  const f = fixture(t);
  const help = f.run("bash", ["install.sh", "--help"]);
  assert.equal(help.status, 0);
  assert.match(help.stdout, /latest stable/);
  for (const args of [["--editor", "bad"], ["--version", "1.2.3-rc.1"], ["--version", "v0.04.3"], ["--unknown"]]) {
    assert.equal(f.run("bash", ["install.sh", ...args]).status, 2);
  }
  assert.deepEqual(requests(f), []);
});

for (const [fault, response] of [
  ["curl failure", "200 " + stable], ["empty destination", "200 "],
  ["wrong status", "302 " + stable], ["no release", "200 " + releases],
  ["wrong host", "200 https://example.invalid/other/releases/tag/v0.4.3"],
  ["wrong repository", "200 https://github.com/other/project/releases/tag/v0.4.3"],
  ["missing v", "200 " + releases + "/tag/0.4.3"],
  ["prerelease", "200 " + stable + "-beta.1"], ["query", "200 " + stable + "?x=1"],
  ["leading zero in major", "200 " + releases + "/tag/v01.2.3"],
  ["leading zero in minor", "200 " + releases + "/tag/v1.02.3"],
  ["leading zero in patch", "200 " + releases + "/tag/v1.2.03"],
  ["bad tag", "200 " + releases + "/tag/v1.2"],
]) {
  test("discovery stops before installation on " + fault, t => {
    const f = fixture(t);
    const working = join(f.home, ".local/bin/colorful");
    mkdirSync(join(f.home, ".local/bin"), { recursive: true });
    writeFileSync(working, "previous");
    const result = f.run("bash", ["install.sh", "--editor", "cli"], "", {
      RELEASE_RESPONSE: response, RELEASE_FAILURE: fault === "curl failure" ? "1" : "",
    });
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /--version/);
    assert.deepEqual(requests(f), [releases + "/latest"]);
    assert.equal(readFileSync(working, "utf8"), "previous");
    assert.equal(existsSync(join(f.home, ".local/bin/colorful-lsp")), false);
  });
}

test("unchanged binaries can be reused when the archive is offline", t => {
  const f = fixture(t);
  assert.equal(f.install("cli").status, 0);
  rmSync(join(f.home, native));
  const result = f.install("cli");
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /already installed/);
});

test("the colored wizard never runs a replaced CLI to render a failed download", t => {
  const f = fixture(t, "interactive");
  assert.equal(f.install("cli").status, 0);
  command(join(f.bin, "colorful"), 'echo ran > "$HOME/rendered"; cat');
  rmSync(join(f.home, native));
  const result = f.select("cli");
  assert.notEqual(result.status, 0);
  assert.match(result.stdout, /\x1b\[3[0-9]m/);
  assert.equal(existsSync(join(f.home, "rendered")), false, "replaced CLI ran");
});

test("a symbolic link to an unrelated server is left untouched", t => {
  const f = fixture(t);
  const path = join(f.bin, "colorful-lsp");
  const other = join(f.home, "other");
  command(other, "exit 1");
  const contents = readFileSync(other);
  symlinkSync(other, path);
  const result = f.install("cli");
  assert.notEqual(result.status, 0, result.stdout);
  assert.match(result.stderr, /regular file/);
  assert.deepEqual(readFileSync(other), contents);
  assert.equal(existsSync(join(f.bin, "colorful")), false);
});

for (const binary of ["colorful", "colorful-lsp"]) {
  for (const kind of ["empty", "symlink"]) {
    test(`native archive rejects ${kind} ${binary} before replacing either binary`, t => {
      const f = fixture(t);
      const folder = native.slice(0, -7);
      const member = join(f.home, folder, binary);
      if (kind === "empty") {
        writeFileSync(member, "");
      } else {
        rmSync(member);
        symlinkSync(binary === "colorful" ? "colorful-lsp" : "colorful", member);
      }
      execFileSync("/usr/bin/tar", ["-czf", native, folder], { cwd: f.home });
      const sha = createHash("sha256").update(readFileSync(join(f.home, native))).digest("hex");
      writeFileSync(join(f.home, native + ".sha256"), `${sha}  ${native}\n`);
      writeFileSync(join(f.bin, "colorful"), "old CLI", { mode: 0o755 });
      writeFileSync(join(f.bin, "colorful-lsp"), "old LSP", { mode: 0o755 });

      const result = f.install("cli");
      assert.notEqual(result.status, 0, result.stdout);
      assert.doesNotMatch(result.stdout, /Installed colorful/);
      assert.equal(readFileSync(join(f.bin, "colorful"), "utf8"), "old CLI");
      assert.equal(readFileSync(join(f.bin, "colorful-lsp"), "utf8"), "old LSP");
      assert.equal(existsSync(join(f.bin, ".colorful-version")), false);
    });
  }

  test(`native archive cannot certify a damaged ${binary} copy`, t => {
    const f = fixture(t);
    rmSync(join(f.tools, "install"));
    command(join(f.tools, "install"), `/usr/bin/install "$@"\nprintf truncated > "$HOME/bin/${binary}"`);
    const result = f.install("cli");
    assert.notEqual(result.status, 0, result.stdout);
    assert.doesNotMatch(result.stdout, /Installed colorful/);
    assert.equal(existsSync(join(f.bin, ".colorful-version")), false);

    rmSync(join(f.home, native));
    const offline = f.install("cli");
    assert.notEqual(offline.status, 0, offline.stdout);
    assert.doesNotMatch(offline.stdout, /already installed/);
  });

  test(`a replaced ${binary} invalidates the installed pair`, t => {
    const f = fixture(t);
    assert.equal(f.install("cli").status, 0);
    const path = join(f.bin, binary);
    const original = readFileSync(path);
    command(path, "echo colorful 0.4.3\n# different build");
    const result = f.install("cli");
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(readFileSync(path), original);
  });

  test(`a directory named ${binary} cannot count as an installed executable`, t => {
    const f = fixture(t);
    assert.equal(f.install("cli").status, 0);
    const path = join(f.bin, binary);
    rmSync(path);
    mkdirSync(path);
    const result = f.install("cli");
    assert.notEqual(result.status, 0, result.stdout);
    assert.doesNotMatch(result.stdout, /already installed|Installed colorful/);
  });
}

for (const [target, cli, name] of editors) {
  test(`${name} reports a successful extension install`, t => {
    const f = fixture(t);
    f.editor(cli);
    const result = f.install(target);
    assert.equal(result.status, 0, result.stderr);
    assert.match(readFileSync(f.editorLog, "utf8"), /^--install-extension\n.+\.vsix\n$/);
    assert.ok(result.stdout.includes(`${name} extension installed`), result.stdout);
    assert.equal(existsSync(f.saved), false);
  });

  test(`${name} without ${cli} leaves a VSIX for manual installation`, t => {
    const f = fixture(t);
    const result = f.select(target);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(readFileSync(f.saved, "utf8"), "fixture VSIX");
    assert.ok(result.stdout.includes(f.saved));
    assert.match(result.stdout, /Install from VSIX/);
    assert.ok(result.stdout.includes(`${name} VSIX saved for manual installation`), result.stdout);
    assert.doesNotMatch(result.stdout, /(?:vscode|VS Code|cursor)(?: extension)? installed|Installed targets/i);
  });

  test(`${name} propagates a failed extension install`, t => {
    const f = fixture(t);
    f.editor(cli, 23);
    const result = f.select(target);
    assert.equal(result.status, 23, result.stderr);
    assert.ok(result.stdout.includes(`Installer failed for ${name}`), result.stdout);
    assert.doesNotMatch(result.stdout, /extension installed|VSIX saved|is ready/);
    assert.equal(existsSync(f.saved), false);
  });
}

test("a manual VSIX cannot be saved to a directory bearing the package name", t => {
  const f = fixture(t);
  mkdirSync(f.saved);
  const result = f.select("cursor");
  assert.notEqual(result.status, 0, result.stdout);
  assert.doesNotMatch(result.stdout, /VSIX saved/);
  assert.equal(existsSync(join(f.saved, vsix)), false);
});

test("a manual VSIX cannot overwrite a symbolic link target", t => {
  const f = fixture(t);
  const other = join(f.home, "other");
  writeFileSync(other, "original");
  symlinkSync(other, f.saved);
  const result = f.install("vscode");
  assert.notEqual(result.status, 0, result.stdout);
  assert.doesNotMatch(result.stdout, /VSIX saved/);
  assert.equal(readFileSync(other, "utf8"), "original");
});

test("a manual VSIX must match the verified download after copying", t => {
  const f = fixture(t);
  rmSync(join(f.tools, "cp"));
  command(join(f.tools, "cp"), `
/bin/cp "$@"
if [[ $2 == "$HOME/Downloads/"*.vsix ]]; then printf truncated > "$2"; fi`);
  const result = f.install("cursor");
  assert.notEqual(result.status, 0, result.stdout);
  assert.doesNotMatch(result.stdout, /VSIX saved/);
  assert.match(result.stderr, /VSIX/);
});

test("Zed staging cannot follow a symbolic link to another directory", t => {
  const f = fixture(t);
  const other = join(f.home, "other");
  mkdirSync(other);
  mkdirSync(join(f.home, "data/colorful-language"), { recursive: true });
  symlinkSync(other, f.staged);
  const result = f.install("zed");
  assert.notEqual(result.status, 0, result.stdout);
  assert.doesNotMatch(result.stdout, /Zed source staged/);
  assert.equal(existsSync(join(other, "extension.toml")), false);
});

test("Zed staging requires a manifest in the current archive", t => {
  const f = fixture(t);
  mkdirSync(f.staged, { recursive: true });
  writeFileSync(join(f.staged, "extension.toml"), "old manifest");
  rmSync(join(f.home, "zed-source/extension.toml"));
  execFileSync("/usr/bin/tar", ["-czf", zed, "zed-source"], { cwd: f.home });
  const sha = createHash("sha256").update(readFileSync(join(f.home, zed))).digest("hex");
  writeFileSync(join(f.home, zed + ".sha256"), `${sha}  ${zed}\n`);
  const result = f.install("zed");
  assert.notEqual(result.status, 0, result.stdout);
  assert.doesNotMatch(result.stdout, /Zed source staged/);
  assert.equal(readFileSync(join(f.staged, "extension.toml"), "utf8"), "old manifest");
});

test("mixed selections distinguish installed extensions, staged files and printed instructions", t => {
  const f = fixture(t);
  f.editor("code");
  const result = f.select("cli,vscode,cursor,zed,neovim,helix,emacs,sublime,kate");
  assert.deepEqual(requests(f).filter(url => url.endsWith("/latest")), [releases + "/latest"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(readFileSync(join(f.staged, "extension.toml"), "utf8"), 'id = "colorful"');
  assert.match(result.stdout, /Install Dev Extension/);
  assert.ok(result.stdout.includes(f.staged));
  assert.match(result.stdout, /Setup results/);
  const summary = result.stdout.slice(result.stdout.lastIndexOf("Setup results"));
  assert.match(summary, /CLI \+ LSP/);
  assert.match(summary, /VS Code extension installed/);
  assert.match(summary, /Cursor VSIX saved for manual installation/);
  assert.match(summary, /Zed source staged/);
  for (const label of ["Neovim", "Helix", "Emacs", "Sublime Text", "Kate"]) {
    assert.match(summary, new RegExp(`${label}.*configuration printed`));
  }
  assert.doesNotMatch(result.stdout, /(?:cursor|zed|neovim|helix|emacs|sublime|kate) installed|Installed targets|is ready/i);
});

test("a zero exit without a setup result cannot claim success", t => {
  const f = fixture(t);
  command(join(f.home, "install.sh"), `
if [[ $1 == --print-version ]]; then echo 0.4.3; exit 0; fi
echo 'VS Code extension installed' > "$HOME/invoked"
cat "$HOME/invoked"`);
  const result = f.select("vscode");
  assert.notEqual(result.status, 0);
  assert.equal(existsSync(f.editorLog), true, "the child must reach the install step");
  assert.match(result.stdout + result.stderr, /missing|invalid|unknown/i);
  assert.doesNotMatch(result.stdout, /vscode installed|Installed targets|is ready/i);
});

for (const [target, asset] of [["cli", native], ["vscode", vsix], ["zed", zed]]) {
  for (const fault of ["missing", "empty", "wrong filename", "malformed", "mismatch", "missing verifier"]) {
    test(`${target} rejects ${fault} SHA-256 evidence before using the download`, t => {
      const f = fixture(t);
      f.editor("code");
      const existing = join(f.bin, "colorful");
      if (target === "cli") {
        command(existing, "echo colorful 0.3.0");
      } else {
        // Start with a verified pair. Removing the verifier also prevents reuse.
        assert.equal(f.install("cli").status, 0);
      }
      const working = readFileSync(existing, "utf8");
      const sidecar = join(f.home, asset + ".sha256");
      const record = readFileSync(sidecar, "utf8");
      switch (fault) {
        case "missing": rmSync(sidecar); break;
        case "empty": writeFileSync(sidecar, ""); break;
        case "wrong filename": writeFileSync(sidecar, record.replace(asset, "elsewhere")); break;
        case "malformed": writeFileSync(sidecar, record + record); break;
        case "mismatch": writeFileSync(sidecar, "0".repeat(64) + record.slice(64)); break;
        case "missing verifier": rmSync(join(f.tools, f.hashTool)); break;
      }
      const result = f.install(target);
      assert.notEqual(result.status, 0, result.stdout);
      assert.match(result.stderr, /SHA-256/);
      assert.equal(existsSync(f.editorLog), false);
      assert.equal(existsSync(f.saved), false);
      assert.equal(existsSync(f.staged), false);
      assert.equal(readFileSync(existing, "utf8"), working);
    });
  }
}

test("the wizard stops before staging a VSIX with a missing checksum", t => {
  const f = fixture(t);
  rmSync(join(f.home, vsix + ".sha256"));
  const result = f.select("cursor,zed");
  assert.notEqual(result.status, 0, result.stdout);
  assert.match(result.stderr, /SHA-256/);
  assert.equal(existsSync(f.saved), false);
  assert.equal(existsSync(f.staged), false);
  assert.doesNotMatch(result.stdout, /Cursor VSIX saved|Installed targets|is ready/);
});

// Supply a controlling terminal for the downloaded-script branch. Both
// platforms feed the numbered fallback a choice if the wizard is rejected.
function downloaded(f, overrides = { COLORFUL_BASE_URL: "" }) {
  const entry = join(f.home, "entry");
  copyFileSync(join(f.home, "install.sh"), join(f.home, "entrypoint.sh"));
  command(join(f.home, "install.sh"), "echo 'Stale shell executed'");
  command(entry, 'exec /bin/bash <(cat "$HOME/entrypoint.sh") --bin-dir "$HOME/bin" <<<1');
  const args = process.platform === "darwin"
    ? ["-q", "/dev/null", entry]
    : ["-qec", 'exec "$HOME/entry"', "/dev/null"];
  return f.run("/usr/bin/script", args, "vscode,zed", overrides);
}

test("downloaded installers use their own shell for wizard selections", t => {
  const f = fixture(t);
  const result = downloaded(f);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.doesNotMatch(result.stdout, /Stale shell executed/);
  const directory = releases + "/download/v0.4.3/";
  assert.deepEqual(requests(f), [
    releases + "/latest",
    "https://raw.githubusercontent.com/flyingrobots/colorful-language/v0.4.3/scripts/install-wizard.mjs",
    ...[native, vsix, zed].flatMap(name => [directory + name, directory + name + ".sha256"]),
  ]);
  assert.match(result.stdout, /VS Code VSIX saved for manual installation/);
  assert.match(result.stdout, /Zed source staged/);
  assert.equal(existsSync(f.saved), true);
  assert.equal(existsSync(join(f.staged, "extension.toml")), true);
});

test("a pinned standalone mirror never contacts GitHub for the wizard", t => {
  const f = fixture(t);
  const result = downloaded(f, { COLORFUL_VERSION: "v0.4.3" });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const archive = "https://example.invalid/releases/" + native;
  assert.deepEqual(requests(f), [archive, archive + ".sha256"]);
  assert.match(result.stdout, /Choose \[1-9\]/);
  assert.equal(existsSync(join(f.bin, "colorful")), true);
});

test("a mismatched downloaded wizard falls back to the numbered menu", t => {
  const f = fixture(t);
  writeFileSync(join(f.home, "install-wizard.mjs"), 'console.log("Unexpected wizard execution")');
  const result = downloaded(f);
  assert.doesNotMatch(result.stdout, /Unexpected wizard execution/);
  assert.match(result.stdout, /Choose \[1-9\]/);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(existsSync(join(f.bin, "colorful")), true);
});
