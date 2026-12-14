#!/usr/bin/env node
// Interactive Charmbracelet-style Bijou install wizard for colorful-language.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  badge,
  box,
  confirm,
  headerBox,
  kbd,
  multiselect,
  stepper,
  surfaceToString,
  wizard,
} from '@flyingrobots/bijou';
import { createNodeContext } from '@flyingrobots/bijou-node';

const POS_COLOR = {
  noun: '\x1b[38;2;248;112;213m',
  verb: '\x1b[38;2;255;132;47m',
  adj: '\x1b[38;2;151;188;0m',
  adv: '\x1b[38;2;1;195;195m',
  fn: '\x1b[38;2;129;168;255m',
  reset: '\x1b[0m',
};

const WORD_ROLE = new Map([
  // Function words
  ['where', 'fn'], ['do', 'fn'], ['you', 'fn'], ['to', 'fn'], ['for', 'fn'],
  ['with', 'fn'], ['and', 'fn'], ['or', 'fn'], ['the', 'fn'], ['a', 'fn'],
  ['an', 'fn'], ['in', 'fn'], ['into', 'fn'], ['no', 'fn'], ['are', 'fn'],
  ['from', 'fn'], ['your', 'fn'], ['this', 'fn'], ['on', 'fn'], ['via', 'fn'],
  // Verbs
  ['want', 'verb'], ['install', 'verb'], ['installing', 'verb'], ['installed', 'verb'],
  ['proceed', 'verb'], ['toggle', 'verb'], ['confirm', 'verb'], ['press', 'verb'],
  ['run', 'verb'], ['open', 'verb'], ['cancelled', 'verb'], ['modified', 'verb'],
  ['select', 'verb'], ['choose', 'verb'], ['configuring', 'verb'], ['configure', 'verb'],
  ['navigate', 'verb'],
  // Adjectives
  ['colorful', 'adj'], ['interactive', 'adj'], ['local', 'adj'], ['deterministic', 'adj'],
  ['pure', 'adj'], ['ready', 'adj'], ['selected', 'adj'], ['all', 'adj'],
  // Adverbs
  ['locally', 'adv'], ['cleanly', 'adv'],
  // Nouns
  ['language', 'noun'], ['installer', 'noun'], ['targets', 'noun'], ['target', 'noun'],
  ['editors', 'noun'], ['editor', 'noun'], ['binaries', 'noun'], ['binary', 'noun'],
  ['files', 'noun'], ['extension', 'noun'], ['source', 'noun'], ['config', 'noun'],
  ['snippet', 'noun'], ['prose', 'noun'], ['grammar', 'noun'], ['installation', 'noun'],
  ['release', 'noun'], ['location', 'noun'], ['plan', 'noun'], ['space', 'noun'],
  ['enter', 'noun'],
]);

function colorProse(text, useColor) {
  if (!useColor) return text;
  return text.replace(/[A-Za-z]+/g, (word) => {
    const role = WORD_ROLE.get(word.toLowerCase());
    if (!role) return word;
    return `${POS_COLOR[role]}${word}${POS_COLOR.reset}`;
  });
}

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

function statusBox(lines, borderHex, ctx) {
  const useColor = ctx.mode === 'interactive' && !process.env.NO_COLOR;
  const body = lines.map((line) => colorProse(line, useColor)).join('\n');
  return box(body, {
    borderToken: { hex: borderHex },
    padding: { top: 0, bottom: 0, left: 1, right: 1 },
    ctx,
  });
}

async function promptTargets({ title, options, defaultValues, ctx, useColor }) {
  if (ctx.mode !== 'interactive' || !process.stdin.isTTY) {
    return multiselect({ title, options, defaultValues, maxVisible: 12, ctx });
  }

  const checked = new Set(defaultValues);
  let cursor = 0;
  const kbdLine = `  ${kbd('↑/↓', { ctx })} ${colorProse('Navigate', useColor)}   ${kbd('Space', { ctx })} ${colorProse('Toggle', useColor)}   ${kbd('Enter', { ctx })} ${colorProse('Confirm', useColor)}`;
  const totalLines = 1 + options.length + 2; // title + options + blank + kbdLine

  const render = (firstRender) => {
    if (!firstRender) {
      ctx.io.write(`\x1b[${totalLines}A\x1b[0J`);
    }
    ctx.io.write(`\x1b[36m?\x1b[0m ${title}\n`);
    for (let i = 0; i < options.length; i += 1) {
      const opt = options[i];
      const active = i === cursor;
      const isChecked = checked.has(opt.value);
      const pointer = active ? '\x1b[36m❯\x1b[0m' : ' ';
      const bullet = isChecked ? '\x1b[32m●\x1b[0m' : '\x1b[2m○\x1b[0m';
      const label = active ? `\x1b[1m${opt.label}\x1b[0m` : opt.label;
      const desc = opt.description ? ` \x1b[2m—\x1b[0m ${opt.description}` : '';
      ctx.io.write(`${pointer} ${bullet} ${label}${desc}\n`);
    }
    ctx.io.write(`\n${kbdLine}\n`);
  };

  ctx.io.write('\x1b[?25l');
  render(true);

  return new Promise((resolvePromise) => {
    const stdin = process.stdin;
    const wasRaw = stdin.isRaw;
    stdin.setRawMode(true);
    stdin.resume();

    const cleanup = () => {
      stdin.removeListener('data', onData);
      stdin.setRawMode(Boolean(wasRaw));
      stdin.pause();
      ctx.io.write('\x1b[?25h');
    };

    const onData = (buf) => {
      const key = buf.toString('utf8');
      if (key === '\x03' || key === 'q') {
        cleanup();
        ctx.io.write(`\x1b[${totalLines}A\x1b[0J`);
        ctx.io.write(`\x1b[36m?\x1b[0m ${title} \x1b[2mcancelled\x1b[0m\n`);
        resolvePromise([]);
        return;
      }
      if (key === '\r' || key === '\n') {
        cleanup();
        const chosen = options.filter((o) => checked.has(o.value));
        const summary = chosen.map((o) => o.label).join(', ') || 'none';
        ctx.io.write(`\x1b[${totalLines}A\x1b[0J`);
        ctx.io.write(`\x1b[32m✔\x1b[0m ${title} \x1b[36m${summary}\x1b[0m\n`);
        resolvePromise(chosen.map((o) => o.value));
        return;
      }
      if (key === ' ') {
        const val = options[cursor].value;
        if (checked.has(val)) checked.delete(val);
        else checked.add(val);
        render(false);
        return;
      }
      if (key === '\x1b[A' || key === 'k') {
        cursor = (cursor - 1 + options.length) % options.length;
        render(false);
        return;
      }
      if (key === '\x1b[B' || key === 'j') {
        cursor = (cursor + 1) % options.length;
        render(false);
      }
    };

    stdin.on('data', onData);
  });
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const ctx = createNodeContext();
  const useColor = ctx.mode === 'interactive' && !process.env.NO_COLOR;
  const here = dirname(fileURLToPath(import.meta.url));
  const installSh = opts.installSh || resolve(here, 'install.sh');

  if (!existsSync(installSh)) {
    ctx.io.write(statusBox([`Installer script missing: ${installSh}`], '#ff5555', ctx) + '\n');
    process.exit(1);
  }

  const wizardSteps = [
    { label: 'Targets' },
    { label: 'Confirm' },
    { label: 'Install' },
  ];

  ctx.io.write('\n');
  ctx.io.write(
    headerBox('Colorful Language', {
      detail: `v${opts.version} · ${colorProse('Local grammar highlighting for prose and editors', useColor)}`,
      ctx,
    }) + '\n',
  );
  ctx.io.write(
    `  ${renderBadge('Rust + LSP', 'info', ctx)}  ${renderBadge(opts.repo, 'muted', ctx)}\n\n`,
  );

  ctx.io.write(stepper(wizardSteps, { current: 0, ctx }) + '\n\n');

  let targetSummaryLine = '';
  let confirmBlockLines = 0;

  const result = await wizard({
    steps: [
      {
        key: 'editors',
        field: async () => {
          const picked = await promptTargets({
            title: colorProse('Select targets to install', useColor),
            defaultValues: ['cli'],
            options: [
              { label: 'CLI + LSP', value: 'cli', description: colorProse('colorful + colorful-lsp binaries', useColor) },
              { label: 'VS Code', value: 'vscode', description: colorProse('Install .vsix extension', useColor) },
              { label: 'Cursor', value: 'cursor', description: colorProse('Install .vsix extension', useColor) },
              { label: 'Zed', value: 'zed', description: colorProse('Install Zed dev extension source', useColor) },
              { label: 'Neovim (0.9+)', value: 'neovim', description: colorProse('Print Lua config snippet', useColor) },
              { label: 'Helix', value: 'helix', description: colorProse('Print languages.toml snippet', useColor) },
              { label: 'Emacs (Eglot)', value: 'emacs', description: colorProse('Print Eglot config snippet', useColor) },
              { label: 'Sublime Text', value: 'sublime', description: colorProse('Print LSP config snippet', useColor) },
              { label: 'Kate', value: 'kate', description: colorProse('Print LSP config snippet', useColor) },
            ],
            ctx,
            useColor,
          });
          targetSummaryLine = picked.join(', ');
          return picked;
        },
      },
      {
        key: 'proceed',
        field: (values) => {
          const targets = Array.isArray(values.editors) ? values.editors : [];
          if (targets.length === 0) return false;

          const planBox = statusBox(
            [
              `Release:   v${opts.version}`,
              `Targets:   ${targets.join(', ')}`,
              `Binaries:  ${opts.binDir}`,
            ],
            '#81a8ff',
            ctx,
          );
          const summary = `\x1b[32m✔\x1b[0m ${colorProse('Select targets to install', useColor)} \x1b[36m${targetSummaryLine}\x1b[0m`;

          if (ctx.mode === 'interactive' && process.stdin.isTTY) {
            // Rewind past: stepper(1) + blank(1) + promptTargets summary(1) = 3 lines
            ctx.io.write('\x1b[3A\x1b[0J');
            ctx.io.write(stepper(wizardSteps, { current: 1, ctx }) + '\n\n');
            ctx.io.write(summary + '\n\n');
            ctx.io.write(planBox + '\n\n');
            // Lines below stepper: blank(1) + summary(1) + blank(1) + planBox + blank(1) + confirm(1)
            confirmBlockLines = 4 + planBox.split('\n').length + 1;
          } else {
            ctx.io.write('\n' + stepper(wizardSteps, { current: 1, ctx }) + '\n\n');
            ctx.io.write(planBox + '\n\n');
          }

          return confirm({
            title: colorProse('Proceed with installation?', useColor),
            defaultValue: true,
            ctx,
          });
        },
      },
    ],
  });

  const selected = Array.isArray(result.values.editors) ? result.values.editors : [];

  if (result.cancelled || !result.values.proceed || selected.length === 0) {
    ctx.io.write(
      '\n' +
        statusBox(['Installation cancelled — no files were modified.'], '#ff842f', ctx) +
        '\n',
    );
    process.exit(0);
  }

  if (ctx.mode === 'interactive' && process.stdin.isTTY && confirmBlockLines > 0) {
    // Rewind past the previous stepper + confirm block
    ctx.io.write(`\x1b[${confirmBlockLines + 1}A\x1b[0J`);
    ctx.io.write(stepper(wizardSteps, { current: 2, ctx }) + '\n\n');
    ctx.io.write(
      `\x1b[32m✔\x1b[0m ${colorProse('Targets', useColor)}: \x1b[36m${selected.join(', ')}\x1b[0m\n\n`,
    );
  } else {
    ctx.io.write('\n' + stepper(wizardSteps, { current: 2, ctx }) + '\n\n');
  }

  for (const target of selected) {
    ctx.io.write(`\x1b[36m▸\x1b[0m ${colorProse(`Installing ${target}…`, useColor)}\n`);
    const child = spawnSync(
      'bash',
      [
        installSh,
        '--version',
        opts.version,
        '--bin-dir',
        opts.binDir,
        '--editor',
        String(target),
      ],
      {
        stdio: ['ignore', 'inherit', 'inherit'],
        env: { ...process.env, COLORFUL_REPO: opts.repo },
      },
    );

    if (child.status !== 0) {
      ctx.io.write(
        '\n' +
          statusBox([`Installer failed for ${target} (exit ${child.status ?? 1}).`], '#ff5555', ctx) +
          '\n',
      );
      process.exit(child.status ?? 1);
    }

    ctx.io.write(`\x1b[32m✔\x1b[0m ${colorProse(`${target} installed`, useColor)}\n\n`);
  }

  ctx.io.write(
    '\n' +
      statusBox(
        [
          `Colorful Language v${opts.version} is ready.`,
          `Installed targets: ${selected.join(', ')}`,
          `Run "colorful --help" to color prose in your terminal.`,
        ],
        '#97bc00',
        ctx,
      ) +
      '\n',
  );
}

main().catch((err) => {
  process.stderr.write(`${err instanceof Error ? err.message : String(err)}\n`);
  process.exit(1);
});
