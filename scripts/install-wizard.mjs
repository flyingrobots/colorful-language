#!/usr/bin/env node
// Interactive Charmbracelet-style Bijou install wizard for colorful-language.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  alert,
  badge,
  box,
  confirm,
  headerBox,
  input,
  select,
  stepper,
  surfaceToString,
  wizard,
} from '@flyingrobots/bijou';
import { createNodeContext } from '@flyingrobots/bijou-node';

function parseArgs(argv) {
  const opts = {
    version: process.env.COLORFUL_VERSION || '0.4.3',
    binDir: process.env.COLORFUL_BIN_DIR || join(homedir(), '.local', 'bin'),
    repo: process.env.COLORFUL_REPO || 'flyingrobots/colorful-language',
    installSh: '',
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--version' && argv[i + 1]) {
      opts.version = argv[++i];
    } else if (arg === '--bin-dir' && argv[i + 1]) {
      opts.binDir = argv[++i];
    } else if (arg === '--repo' && argv[i + 1]) {
      opts.repo = argv[++i];
    } else if (arg === '--install-sh' && argv[i + 1]) {
      opts.installSh = argv[++i];
    }
  }
  return opts;
}

function renderBadge(text, variant, ctx) {
  return surfaceToString(badge(text, { variant, ctx }), ctx.style).trimEnd();
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const ctx = createNodeContext();
  const here = dirname(fileURLToPath(import.meta.url));
  const installSh = opts.installSh || resolve(here, 'install.sh');

  if (!existsSync(installSh)) {
    ctx.io.write(
      alert(`Installer script missing: ${installSh}`, {
        variant: 'error',
        ctx,
      }) + '\n',
    );
    process.exit(1);
  }

  const wizardSteps = [
    { label: 'Target' },
    { label: 'Location' },
    { label: 'Install' },
  ];

  ctx.io.write('\n');
  ctx.io.write(
    headerBox('Colorful Language', {
      detail: `v${opts.version} · CLI, LSP & Editor Installer`,
      ctx,
    }) + '\n',
  );
  ctx.io.write(
    `  ${renderBadge('Local Rust + LSP', 'info', ctx)}  ${renderBadge(opts.repo, 'muted', ctx)}\n\n`,
  );

  ctx.io.write(stepper(wizardSteps, { current: 0, ctx }) + '\n\n');

  const result = await wizard({
    steps: [
      {
        key: 'editor',
        field: () =>
          select({
            title: 'Where do you want to install Colorful Language?',
            options: [
              { label: 'VS Code', value: 'vscode', description: 'colorful-lsp + .vsix extension' },
              { label: 'Cursor', value: 'cursor', description: 'colorful-lsp + .vsix extension' },
              { label: 'Zed', value: 'zed', description: 'colorful-lsp + Zed dev extension source' },
              { label: 'Neovim (0.9+)', value: 'neovim', description: 'colorful-lsp + Lua config snippet' },
              { label: 'Helix', value: 'helix', description: 'colorful-lsp + languages.toml snippet' },
              { label: 'Emacs (Eglot)', value: 'emacs', description: 'colorful-lsp + Eglot snippet' },
              { label: 'Sublime Text', value: 'sublime', description: 'colorful-lsp + LSP config snippet' },
              { label: 'Kate', value: 'kate', description: 'colorful-lsp + LSP config snippet' },
              { label: 'CLI + LSP only', value: 'cli', description: 'colorful + colorful-lsp binaries' },
            ],
            ctx,
          }),
      },
      {
        key: 'binDir',
        field: () =>
          input({
            title: 'Binary install directory',
            defaultValue: opts.binDir,
            validate: (v) => (v.trim().length > 0 ? true : 'Directory cannot be empty'),
            ctx,
          }),
      },
      {
        key: 'proceed',
        field: (values) => {
          ctx.io.write('\n');
          ctx.io.write(
            box(
              [
                `Release:   v${opts.version}`,
                `Target:    ${values.editor}`,
                `Binaries:  ${values.binDir}`,
              ].join('\n'),
              { ctx },
            ) + '\n\n',
          );
          return confirm({
            title: 'Proceed with installation?',
            defaultValue: true,
            ctx,
          });
        },
      },
    ],
  });

  if (result.cancelled || !result.values.proceed) {
    ctx.io.write(
      '\n' +
        alert('Installation cancelled — no files were modified.', {
          variant: 'warning',
          ctx,
        }) +
        '\n',
    );
    process.exit(0);
  }

  ctx.io.write('\n' + stepper(wizardSteps, { current: 2, ctx }) + '\n\n');

  const child = spawnSync(
    'bash',
    [
      installSh,
      '--version',
      opts.version,
      '--bin-dir',
      String(result.values.binDir),
      '--editor',
      String(result.values.editor),
    ],
    {
      stdio: 'inherit',
      env: { ...process.env, COLORFUL_REPO: opts.repo },
    },
  );

  if (child.status !== 0) {
    ctx.io.write(
      '\n' +
        alert(`Installer exited with status ${child.status ?? 1}.`, {
          variant: 'error',
          ctx,
        }) +
        '\n',
    );
    process.exit(child.status ?? 1);
  }

  ctx.io.write(
    '\n' +
      alert(`Colorful Language installed for ${result.values.editor}.`, {
        variant: 'success',
        ctx,
      }) +
      '\n',
  );
}

main().catch((err) => {
  process.stderr.write(`${err instanceof Error ? err.message : String(err)}\n`);
  process.exit(1);
});
