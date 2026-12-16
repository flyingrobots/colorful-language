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
  ['back', 'fn'], ['next', 'fn'],
  // Verbs
  ['want', 'verb'], ['install', 'verb'], ['installing', 'verb'], ['installed', 'verb'],
  ['proceed', 'verb'], ['toggle', 'verb'], ['confirm', 'verb'], ['press', 'verb'],
  ['run', 'verb'], ['open', 'verb'], ['cancelled', 'verb'], ['modified', 'verb'],
  ['select', 'verb'], ['choose', 'verb'], ['configuring', 'verb'], ['configure', 'verb'],
  ['navigate', 'verb'], ['cancel', 'verb'],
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
  ['enter', 'noun'], ['shortcut', 'noun'],
]);

const RAINBOW_ANSI = ['\x1b[31m', '\x1b[33m', '\x1b[32m', '\x1b[36m', '\x1b[34m', '\x1b[35m', '\x1b[91m', '\x1b[95m'];

function rainbowWord(word) {
  return Array.from(word)
    .map((ch, idx) => `${RAINBOW_ANSI[idx % RAINBOW_ANSI.length]}${ch}`)
    .join('') + POS_COLOR.reset;
}

function rainbowColorfulMentions(text, useColor) {
  if (!useColor) return text;
  // Split around ANSI CSI escapes so escape sequences are never altered.
  return text
    .split(/(\x1b\[[0-9;]*m)/g)
    .map((part) => {
      if (part.startsWith('\x1b[')) return part;
      return part.replace(/\bcolorful\b/gi, (word) => rainbowWord(word));
    })
    .join('');
}

function colorProse(text, useColor) {
  if (!useColor) return text;
  return text.replace(/[A-Za-z]+/g, (word) => {
    if (word.toLowerCase() === 'colorful') return rainbowWord(word);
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

function renderKeycapLogo(useColor) {
  const rows = [
    { letters: ['c', 'o', 'l', 'o', 'r', 'f', 'u', 'l'], codes: [30, 31, 32, 33, 34, 35, 36, 37] },
    { letters: ['l', 'a', 'n', 'g', 'u', 'a', 'g', 'e'], codes: [90, 91, 92, 93, 94, 95, 96, 97] },
  ];
  const lines = [];
  for (const row of rows) {
    let top = '';
    let mid = '';
    let bot = '';
    row.letters.forEach((ch, i) => {
      const code = row.codes[i];
      const borderCode = code === 30 ? 90 : code;
      const bc = useColor ? `\x1b[${borderCode}m` : '';
      const lc = useColor ? `\x1b[${code}m` : '';
      const r = useColor ? '\x1b[0m' : '';
      top += `${bc}┌───┐${r}`;
      mid += `${bc}│ ${r}${lc}${ch}${r}${bc} │${r}`;
      bot += `${bc}└───┘${r}`;
    });
    lines.push(top, mid, bot);
  }
  return lines.join('\n');
}

function colorizeOutput(text, colorfulBin, useColor) {
  if (!useColor || !text) return text;
  if (colorfulBin && existsSync(colorfulBin)) {
    const res = spawnSync(colorfulBin, [], {
      input: text,
      encoding: 'utf8',
      env: { ...process.env, CLICOLOR_FORCE: '1' },
    });
    if (res.status === 0 && typeof res.stdout === 'string' && res.stdout.length > 0) {
      return rainbowColorfulMentions(res.stdout, useColor);
    }
  }
  return colorProse(text, useColor);
}

async function runTargetInstall({ installSh, opts, target, colorfulBin, useColor }) {
  const { spawn } = await import('node:child_process');
  return new Promise((resolvePromise, reject) => {
    const child = spawn(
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
        stdio: ['ignore', 'pipe', 'pipe', 'pipe'],
        env: { ...process.env, COLORFUL_REPO: opts.repo, COLORFUL_WIZARD_RESULT: '1' },
      },
    );

    const writeColored = (chunk, isErr) => {
      const str = chunk.toString('utf8');
      const colored = colorizeOutput(str, colorfulBin, useColor);
      if (isErr) process.stderr.write(colored);
      else process.stdout.write(colored);
    };

    child.stdout.on('data', (chunk) => writeColored(chunk, false));
    child.stderr.on('data', (chunk) => writeColored(chunk, true));
    // Only the shell's dedicated result channel counts. CLI output can contain
    // arbitrary text and may be colorized or split across several chunks.
    let result = '';
    child.stdio[3].setEncoding('utf8').on('data', (chunk) => {
      if (result.length < 64) result += chunk;
    });
    child.on('error', reject);
    child.on('close', (code) => resolvePromise({ status: code ?? 1, result }));
  });
}

function describeResult({ label, value }, result) {
  switch (value) {
    case 'cli':
      if (result === 'binaries\n') return 'CLI + LSP binaries available';
      break;
    case 'vscode':
    case 'cursor':
      if (result === 'installed\n') return `${label} extension installed`;
      if (result === 'saved\n') return `${label} VSIX saved for manual installation`;
      break;
    case 'zed':
      if (result === 'staged\n') return 'Zed source staged for Install Dev Extension';
      break;
    default:
      if (result === 'config\n') return `${label} configuration printed`;
  }
  throw new Error(`Missing or invalid installer result for ${label}.`);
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

function readInteractiveKey(onKey) {
  return new Promise((resolvePromise) => {
    const stdin = process.stdin;
    const wasRaw = stdin.isRaw;
    stdin.setRawMode(true);
    stdin.resume();

    const cleanup = () => {
      stdin.removeListener('data', onData);
      stdin.setRawMode(Boolean(wasRaw));
      stdin.pause();
    };

    const onData = (buf) => {
      const key = buf.toString('utf8');
      onKey(key, (result) => {
        cleanup();
        resolvePromise(result);
      });
    };

    stdin.on('data', onData);
  });
}

async function promptTargets({ title, options, checked, cursorRef, ctx, useColor }) {
  const kbdLine =
    `  ${kbd('↑/↓', { ctx })} ${colorProse('Navigate', useColor)}` +
    `   ${kbd('Space', { ctx })} ${colorProse('Toggle', useColor)}` +
    `   ${kbd('→ / Enter', { ctx })} ${colorProse('Next', useColor)}` +
    `   ${kbd('Esc', { ctx })} ${colorProse('Cancel', useColor)}`;
  const totalLines = 1 + options.length + 2; // title + options + blank + kbdLine

  const render = (firstRender) => {
    if (!firstRender) {
      ctx.io.write(`\x1b[${totalLines}A\x1b[0J`);
    }
    ctx.io.write(`\x1b[36m?\x1b[0m ${title}\n`);
    for (let i = 0; i < options.length; i += 1) {
      const opt = options[i];
      const active = i === cursorRef.index;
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

  const outcome = await readInteractiveKey((key, done) => {
    if (key === '\x03' || key === '\x1b' || key === 'q') {
      ctx.io.write('\x1b[?25h');
      ctx.io.write(`\x1b[${totalLines}A\x1b[0J`);
      done({ action: 'cancel' });
      return;
    }
    if (key === '\r' || key === '\n' || key === '\x1b[C') {
      ctx.io.write('\x1b[?25h');
      ctx.io.write(`\x1b[${totalLines}A\x1b[0J`);
      done({ action: 'next' });
      return;
    }
    if (key === ' ') {
      const val = options[cursorRef.index].value;
      if (checked.has(val)) checked.delete(val);
      else checked.add(val);
      render(false);
      return;
    }
    if (key === '\x1b[A' || key === 'k') {
      cursorRef.index = (cursorRef.index - 1 + options.length) % options.length;
      render(false);
      return;
    }
    if (key === '\x1b[B' || key === 'j') {
      cursorRef.index = (cursorRef.index + 1) % options.length;
      render(false);
    }
  });

  return outcome;
}

async function promptConfirmButtons({ title, planBox, summaryLine, ctx, useColor }) {
  let yesSelected = true;
  const kbdLine =
    `  ${kbd('←', { ctx })} ${colorProse('Back / Yes', useColor)}` +
    `   ${kbd('→', { ctx })} ${colorProse('No', useColor)}` +
    `   ${kbd('y/n', { ctx })} ${colorProse('Shortcut', useColor)}` +
    `   ${kbd('Enter', { ctx })} ${colorProse('Confirm', useColor)}` +
    `   ${kbd('Esc', { ctx })} ${colorProse('Cancel', useColor)}`;

  const buttonRow = () => {
    const yesBtn = yesSelected
      ? '\x1b[42;30;1m  Yes  \x1b[0m'
      : '\x1b[2m[ Yes ]\x1b[0m';
    const noBtn = !yesSelected
      ? '\x1b[41;37;1m  No   \x1b[0m'
      : '\x1b[2m[ No  ]\x1b[0m';
    return `\x1b[36m?\x1b[0m ${title}   ${yesBtn}  ${noBtn}`;
  };

  const planLines = planBox.split('\n').length;
  // summary(1) + blank(1) + planBox + blank(1) + buttonRow(1) + blank(1) + kbdLine(1)
  const blockLines = 1 + 1 + planLines + 1 + 1 + 1 + 1;

  const renderButtons = () => {
    ctx.io.write('\x1b[3A\x1b[0J');
    ctx.io.write(`${buttonRow()}\n\n${kbdLine}\n`);
  };

  ctx.io.write('\x1b[?25l');
  ctx.io.write(`${summaryLine}\n\n${planBox}\n\n${buttonRow()}\n\n${kbdLine}\n`);

  const outcome = await readInteractiveKey((key, done) => {
    if (key === '\x03' || key === '\x1b' || key === 'q') {
      ctx.io.write('\x1b[?25h');
      ctx.io.write(`\x1b[${blockLines}A\x1b[0J`);
      done({ action: 'cancel' });
      return;
    }
    if (key === 'y' || key === 'Y') {
      ctx.io.write('\x1b[?25h');
      ctx.io.write(`\x1b[${blockLines}A\x1b[0J`);
      done({ action: 'yes' });
      return;
    }
    if (key === 'n' || key === 'N') {
      ctx.io.write('\x1b[?25h');
      ctx.io.write(`\x1b[${blockLines}A\x1b[0J`);
      done({ action: 'cancel' });
      return;
    }
    if (key === '\x7f' || key === '\b') {
      ctx.io.write('\x1b[?25h');
      ctx.io.write(`\x1b[${blockLines}A\x1b[0J`);
      done({ action: 'back' });
      return;
    }
    if (key === '\x1b[D' || key === 'h') {
      if (yesSelected) {
        ctx.io.write('\x1b[?25h');
        ctx.io.write(`\x1b[${blockLines}A\x1b[0J`);
        done({ action: 'back' });
        return;
      }
      yesSelected = true;
      renderButtons();
      return;
    }
    if (key === '\x1b[C' || key === 'l') {
      if (yesSelected) {
        yesSelected = false;
        renderButtons();
      }
      return;
    }
    if (key === '\t') {
      yesSelected = !yesSelected;
      renderButtons();
      return;
    }
    if (key === '\r' || key === '\n') {
      ctx.io.write('\x1b[?25h');
      ctx.io.write(`\x1b[${blockLines}A\x1b[0J`);
      done({ action: yesSelected ? 'yes' : 'cancel' });
    }
  });

  return outcome;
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

  const targetOptions = [
    { label: 'CLI + LSP', value: 'cli', description: colorProse('colorful + colorful-lsp binaries', useColor) },
    { label: 'VS Code', value: 'vscode', description: colorProse('Install via code or save the VSIX', useColor) },
    { label: 'Cursor', value: 'cursor', description: colorProse('Install via cursor or save the VSIX', useColor) },
    { label: 'Zed', value: 'zed', description: colorProse('Stage Zed dev extension source', useColor) },
    { label: 'Neovim (0.9+)', value: 'neovim', description: colorProse('Print Lua config snippet', useColor) },
    { label: 'Helix', value: 'helix', description: colorProse('Print languages.toml snippet', useColor) },
    { label: 'Emacs (Eglot)', value: 'emacs', description: colorProse('Print Eglot config snippet', useColor) },
    { label: 'Sublime Text', value: 'sublime', description: colorProse('Print LSP config snippet', useColor) },
    { label: 'Kate', value: 'kate', description: colorProse('Print LSP config snippet', useColor) },
  ];

  ctx.io.write('\n');
  ctx.io.write(renderKeycapLogo(useColor) + '\n');
  ctx.io.write(
    `  v${opts.version} · ${colorProse('Local grammar highlighting for prose and editors', useColor)}\n`,
  );
  ctx.io.write(
    `  ${renderBadge('Rust + LSP', 'info', ctx)}  ${renderBadge(opts.repo, 'muted', ctx)}\n\n`,
  );

  let selected = [];

  if (ctx.mode !== 'interactive' || !process.stdin.isTTY) {
    ctx.io.write(stepper(wizardSteps, { current: 0, ctx }) + '\n\n');
    selected = await multiselect({
      title: 'Select targets to install',
      options: targetOptions,
      defaultValues: ['cli'],
      maxVisible: 12,
      ctx,
    });
    if (selected.length === 0) {
      ctx.io.write('\n' + statusBox(['Installation cancelled — no files were modified.'], '#ff842f', ctx) + '\n');
      process.exit(0);
    }
    ctx.io.write('\n' + stepper(wizardSteps, { current: 1, ctx }) + '\n\n');
    ctx.io.write(
      statusBox(
        [
          `Release:   v${opts.version}`,
          `Targets:   ${selected.join(', ')}`,
          `Binaries:  ${opts.binDir}`,
        ],
        '#81a8ff',
        ctx,
      ) + '\n\n',
    );
    const ok = await confirm({ title: 'Proceed with installation?', defaultValue: true, ctx });
    if (!ok) {
      ctx.io.write('\n' + statusBox(['Installation cancelled — no files were modified.'], '#ff842f', ctx) + '\n');
      process.exit(0);
    }
    ctx.io.write('\n' + stepper(wizardSteps, { current: 2, ctx }) + '\n\n');
  } else {
    const checked = new Set(['cli']);
    const cursorRef = { index: 0 };
    let step = 0;

    while (step < 2) {
      ctx.io.write(stepper(wizardSteps, { current: step, ctx }) + '\n\n');
      if (step === 0) {
        const res = await promptTargets({
          title: colorProse('Select targets to install', useColor),
          options: targetOptions,
          checked,
          cursorRef,
          ctx,
          useColor,
        });
        // Rewind past stepper(1) + blank(1)
        ctx.io.write('\x1b[2A\x1b[0J');
        if (res.action === 'cancel') {
          ctx.io.write(statusBox(['Installation cancelled — no files were modified.'], '#ff842f', ctx) + '\n');
          process.exit(0);
        }
        selected = targetOptions.filter((o) => checked.has(o.value)).map((o) => o.value);
        if (selected.length === 0) {
          ctx.io.write(statusBox(['Installation cancelled — no targets were selected.'], '#ff842f', ctx) + '\n');
          process.exit(0);
        }
        step = 1;
      } else {
        const chosenLabels = targetOptions
          .filter((o) => checked.has(o.value))
          .map((o) => o.label)
          .join(', ');
        const summaryLine = `\x1b[32m✔\x1b[0m ${colorProse('Select targets to install', useColor)} \x1b[36m${chosenLabels}\x1b[0m`;
        const planBox = statusBox(
          [
            `Release:   v${opts.version}`,
            `Targets:   ${selected.join(', ')}`,
            `Binaries:  ${opts.binDir}`,
          ],
          '#81a8ff',
          ctx,
        );
        const res = await promptConfirmButtons({
          title: colorProse('Proceed with installation?', useColor),
          planBox,
          summaryLine,
          ctx,
          useColor,
        });
        // Rewind past stepper(1) + blank(1)
        ctx.io.write('\x1b[2A\x1b[0J');
        if (res.action === 'cancel') {
          ctx.io.write(statusBox(['Installation cancelled — no files were modified.'], '#ff842f', ctx) + '\n');
          process.exit(0);
        }
        if (res.action === 'back') {
          step = 0;
          continue;
        }
        step = 2;
      }
    }

    ctx.io.write(stepper(wizardSteps, { current: 2, ctx }) + '\n\n');
    ctx.io.write(
      `\x1b[32m✔\x1b[0m ${colorProse('Targets', useColor)}: \x1b[36m${selected.join(', ')}\x1b[0m\n\n`,
    );
  }

  const colorfulBin = join(opts.binDir, 'colorful');
  // The shell always installs or reuses both binaries, even when a user
  // selects only editor targets.
  const results = selected.includes('cli') ? [] : ['CLI + LSP binaries available'];

  for (const target of selected) {
    const option = targetOptions.find((item) => item.value === target);
    if (!option) throw new Error('Unknown installer target.');
    ctx.io.write(`\x1b[36m▸\x1b[0m ${colorProse(`Preparing ${option.label}…`, useColor)}\n`);
    const { status, result } = await runTargetInstall({
      installSh,
      opts,
      target,
      colorfulBin,
      useColor,
    });

    if (status !== 0) {
      ctx.io.write(
        '\n' +
          statusBox([`Installer failed for ${option.label} (exit ${status}).`], '#ff5555', ctx) +
          '\n',
      );
      process.exitCode = status;
      return;
    }

    const message = describeResult(option, result);
    results.push(message);
    ctx.io.write(`\x1b[32m✔\x1b[0m ${colorProse(message, useColor)}\n\n`);
  }

  ctx.io.write(
    statusBox(
      [
        `Setup results for Colorful Language v${opts.version}`,
        ...results,
        `Run "colorful --help" to color prose in your terminal.`,
      ],
      '#97bc00',
      ctx,
    ) + '\n',
  );
}

main().catch((err) => {
  process.stderr.write(`${err instanceof Error ? err.message : String(err)}\n`);
  process.exit(1);
});
