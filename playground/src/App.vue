<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import {
  Check,
  Code2,
  Copy,
  Download,
  FileText,
  Monitor,
  Moon,
  RotateCcw,
  Sparkles,
  Sun,
} from 'lucide-vue-next';

import Alert from '@/components/ui/Alert.vue';
import AlertDescription from '@/components/ui/AlertDescription.vue';
import AlertTitle from '@/components/ui/AlertTitle.vue';
import Button from '@/components/ui/Button.vue';
import RainbowHoverText from '@/components/RainbowHoverText.vue';
import Dialog from '@/components/ui/Dialog.vue';
import DialogContent from '@/components/ui/DialogContent.vue';
import DialogDescription from '@/components/ui/DialogDescription.vue';
import DialogTitle from '@/components/ui/DialogTitle.vue';
import DialogTrigger from '@/components/ui/DialogTrigger.vue';
import HoverCard from '@/components/ui/HoverCard.vue';
import HoverCardContent from '@/components/ui/HoverCardContent.vue';
import HoverCardTrigger from '@/components/ui/HoverCardTrigger.vue';
import Tabs from '@/components/ui/Tabs.vue';
import TabsContent from '@/components/ui/TabsContent.vue';
import TabsList from '@/components/ui/TabsList.vue';
import TabsTrigger from '@/components/ui/TabsTrigger.vue';
import Tooltip from '@/components/ui/Tooltip.vue';
import TooltipContent from '@/components/ui/TooltipContent.vue';
import TooltipProvider from '@/components/ui/TooltipProvider.vue';
import TooltipTrigger from '@/components/ui/TooltipTrigger.vue';

import {
  AnalysisController,
  MAX_INPUT_BYTES,
  type AnalysisState,
} from '@/lib/analysis-controller';
import {
  buildHighlightedSegments,
  CATEGORY_LEGEND,
  CURATED_EXAMPLES,
  grammarGuide,
  projectTokens,
  type ProjectedToken,
} from '@/lib/ir-projection';
import { useTheme, type ThemePreference } from '@/lib/theme';
import { createWorkerClient } from '@/lib/worker-client';

const { preference, setPreference } = useTheme();

const prose = ref(CURATED_EXAMPLES[0].text);
const editorRef = ref<HTMLTextAreaElement | null>(null);
const proseOutRef = ref<HTMLElement | null>(null);
let syncingScroll: 'editor' | 'prose' | null = null;
const activeExampleId = ref<string | null>(CURATED_EXAMPLES[0].id);
const activeTab = ref<'highlighted' | 'accessible' | 'ir'>('highlighted');
const activeCategoryFilter = ref<string | null>(null);
const selectedOccurrenceId = ref<number | null>(null);
const copiedIr = ref(false);
const copiedCommand = ref<'installer' | 'cargo' | null>(null);
const aboutExpanded = ref(false);
const whiteLogoUrl = `${import.meta.env.BASE_URL}colorful-logo-white.svg`;
const currentYear = new Date().getFullYear();

const analysisState = ref<AnalysisState>({
  status: 'loading',
  analysis: null,
  syntacticSpans: [],
  analyzedText: null,
  canonicalJson: null,
  error: null,
  elapsedMs: null,
  version: null,
  utf8Bytes: new TextEncoder().encode(prose.value).length,
  lastRequestId: 0,
});

// Offer only the downloads matching the engine that produced this analysis.
const releaseVersion = computed(() =>
  analysisState.value.version?.match(/^colorful (\d+\.\d+\.\d+)$/)?.[1] ?? null,
);
const installerCmd = computed(() =>
  `bash <(curl -fsSL https://raw.githubusercontent.com/flyingrobots/colorful-language/v${releaseVersion.value}/scripts/install.sh) --version ${releaseVersion.value}`,
);
const cargoCmd = computed(() =>
  `cargo install colorful-cli@${releaseVersion.value} colorful-lsp@${releaseVersion.value} --locked`,
);
const releasesUrl = 'https://github.com/flyingrobots/colorful-language/releases';

let controller: AnalysisController | null = null;
let debounceTimer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  const client = createWorkerClient();
  controller = new AnalysisController(client, (next) => {
    analysisState.value = next;
  });
  void controller.analyze(prose.value);
  const el = editorRef.value;
  if (el) {
    el.focus();
    const len = el.value.length;
    el.setSelectionRange(len, len);
  }
  const easeOut = 'cubic-bezier(0.25, 0.46, 0.45, 0.94)';
  document.querySelectorAll('[data-gsap="header"]').forEach((el) => {
    el.animate(
      [
        { opacity: 0, transform: 'translateY(-8px)' },
        { opacity: 1, transform: 'translateY(0)' },
      ],
      { duration: 350, easing: easeOut },
    );
  });
  document.querySelectorAll('[data-gsap="pane"]').forEach((el, idx) => {
    el.animate(
      [
        { opacity: 0, transform: 'translateY(6px)' },
        { opacity: 1, transform: 'translateY(0)' },
      ],
      { duration: 350, delay: 150 + idx * 60, easing: easeOut, fill: 'backwards' },
    );
  });
  document.querySelectorAll('[data-gsap="footer"]').forEach((el) => {
    el.animate([{ opacity: 0 }, { opacity: 1 }], {
      duration: 350,
      delay: 260,
      easing: easeOut,
      fill: 'backwards',
    });
  });
});

onBeforeUnmount(() => {
  if (debounceTimer) clearTimeout(debounceTimer);
  controller?.dispose();
});

watch(prose, (nextText) => {
  const matching = CURATED_EXAMPLES.find((ex) => ex.text === nextText);
  activeExampleId.value = matching ? matching.id : null;
  if (debounceTimer) clearTimeout(debounceTimer);
  debounceTimer = setTimeout(() => {
    void controller?.analyze(nextText);
  }, 40);
});

const projectedTokens = computed<ProjectedToken[]>(() => {
  if (!analysisState.value.analysis || analysisState.value.analyzedText === null) return [];
  return projectTokens(
    analysisState.value.analyzedText,
    analysisState.value.analysis,
    analysisState.value.syntacticSpans,
  );
});

const segments = computed(() => {
  if (analysisState.value.analyzedText === null) return [];
  return buildHighlightedSegments(analysisState.value.analyzedText, projectedTokens.value);
});

const selectedToken = computed<ProjectedToken | null>(() => {
  if (projectedTokens.value.length === 0 || selectedOccurrenceId.value === null) return null;
  return (
    projectedTokens.value.find((tok) => tok.occurrenceId === selectedOccurrenceId.value) ?? null
  );
});

const categoryCounts = computed(() => {
  const counts = new Map<string, number>();
  for (const tok of projectedTokens.value) {
    counts.set(tok.category, (counts.get(tok.category) ?? 0) + 1);
  }
  return counts;
});

const formattedIr = computed(() => {
  if (!analysisState.value.analysis) return '';
  return JSON.stringify(analysisState.value.analysis, null, 2);
});

interface JsonToken {
  text: string;
  cls: string;
}

const highlightedIrTokens = computed<JsonToken[]>(() => {
  const src = formattedIr.value;
  if (!src) return [];
  const out: JsonToken[] = [];
  const re = /("(?:\\u[\da-fA-F]{4}|\\[^u]|[^\\"])*"(\s*:)?|\b(?:true|false|null)\b|-?\d+(?:\.\d*)?(?:[eE][+-]?\d+)?|[{}[\],:])/g;
  let last = 0;
  let match: RegExpExecArray | null;
  while ((match = re.exec(src)) !== null) {
    if (match.index > last) {
      out.push({ text: src.slice(last, match.index), cls: '' });
    }
    const tok = match[0];
    let cls = 'text-muted-foreground';
    if (tok.startsWith('"')) {
      cls = match[2] ? 'text-chart-5' : 'text-chart-3';
    } else if (/^(true|false|null)$/.test(tok)) {
      cls = 'text-chart-1';
    } else if (/^-?\d/.test(tok)) {
      cls = 'text-chart-2';
    }
    out.push({ text: tok, cls });
    last = re.lastIndex;
  }
  if (last < src.length) {
    out.push({ text: src.slice(last), cls: '' });
  }
  return out;
});

const structureCounts = computed(() => {
  const nodes = analysisState.value.analysis?.structure ?? [];
  return {
    paragraphs: nodes.filter((n) => n.kind === 'PARAGRAPH').length,
    sentences: nodes.filter((n) => n.kind === 'SENTENCE').length,
  };
});

const wordCount = computed(() => {
  const trimmed = prose.value.trim();
  return trimmed ? trimmed.split(/\s+/).length : 0;
});

function describeToken(token: ProjectedToken): string {
  return [token.detailLabel, ...token.syntacticRoles].join(' · ');
}

function selectExample(id: string) {
  const found = CURATED_EXAMPLES.find((ex) => ex.id === id);
  if (!found) return;
  prose.value = found.text;
  activeExampleId.value = found.id;
  selectedOccurrenceId.value = null;
}

function toggleCategoryFilter(key: string) {
  activeCategoryFilter.value = activeCategoryFilter.value === key ? null : key;
}

function stepTokenSelection(delta: number) {
  const list = projectedTokens.value;
  if (list.length === 0) return;
  const currentIdx = list.findIndex((t) => t.occurrenceId === selectedToken.value?.occurrenceId);
  const nextIdx =
    currentIdx === -1 ? 0 : (currentIdx + delta + list.length) % list.length;
  selectedOccurrenceId.value = list[nextIdx].occurrenceId;
}

function handleTokenKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    selectedOccurrenceId.value = null;
    return;
  }
  if (event.key === 'ArrowRight' || event.key === 'l' || event.key === 'j') {
    event.preventDefault();
    stepTokenSelection(1);
  } else if (event.key === 'ArrowLeft' || event.key === 'h' || event.key === 'k') {
    event.preventDefault();
    stepTokenSelection(-1);
  }
}

function syncScroll(source: 'editor' | 'prose') {
  if (syncingScroll && syncingScroll !== source) return;
  const from = source === 'editor' ? editorRef.value : proseOutRef.value;
  const to = source === 'editor' ? proseOutRef.value : editorRef.value;
  if (!from || !to) return;

  const fromMax = from.scrollHeight - from.clientHeight;
  const toMax = to.scrollHeight - to.clientHeight;
  if (fromMax <= 0 || toMax <= 0) return;

  syncingScroll = source;
  to.scrollTop = (from.scrollTop / fromMax) * toMax;
  requestAnimationFrame(() => {
    syncingScroll = null;
  });
}

async function copyCanonicalIr() {
  const payload =
    analysisState.value.canonicalJson ??
    (analysisState.value.analysis ? JSON.stringify(analysisState.value.analysis) : '');
  if (!payload || typeof navigator === 'undefined' || !navigator.clipboard) return;
  try {
    await navigator.clipboard.writeText(payload);
    copiedIr.value = true;
    setTimeout(() => {
      copiedIr.value = false;
    }, 1600);
  } catch {
    copiedIr.value = false;
  }
}

async function copyInstallCommand(kind: 'installer' | 'cargo', text: string) {
  if (typeof navigator === 'undefined' || !navigator.clipboard) return;
  try {
    await navigator.clipboard.writeText(text);
    copiedCommand.value = kind;
    setTimeout(() => {
      if (copiedCommand.value === kind) copiedCommand.value = null;
    }, 1600);
  } catch {
    copiedCommand.value = null;
  }
}

watch(selectedOccurrenceId, () => {
  aboutExpanded.value = false;
});

function aboutHeading(category: string): string {
  switch (category) {
    case 'verb':
      return 'About verbs';
    case 'noun':
      return 'About nouns';
    case 'adjective':
      return 'About adjectives';
    case 'adverb':
      return 'About adverbs';
    case 'function':
      return 'About function words';
    case 'number':
      return 'About numbers';
    case 'punctuation':
      return 'About punctuation';
    default:
      return 'About content words';
  }
}

const themeOptions: Array<{ value: ThemePreference; label: string }> = [
  { value: 'light', label: 'Light' },
  { value: 'dark', label: 'Dark' },
  { value: 'system', label: 'System' },
];
</script>

<template>
  <TooltipProvider :delay-duration="250">
    <div class="min-h-screen lg:h-screen lg:overflow-hidden flex flex-col bg-background text-foreground">
      <!-- Animated Rainbow Chrome Header -->
      <header data-gsap="header" class="shrink-0 h-14 border-b border-white/20 px-4 sm:px-6 flex items-center justify-between gap-4 rainbow-card-bg text-white">
        <div class="flex items-center">
          <img
            :src="whiteLogoUrl"
            alt="Colorful Language"
            class="h-9 sm:h-10 w-auto block drop-shadow-xs"
          />
          <h1 class="sr-only">
            Colorful Language
          </h1>
        </div>

        <!-- Right Header Controls: Install / About Modal + Theme Switcher -->
        <div class="flex items-center gap-3">
          <Dialog>
            <DialogTrigger as-child>
              <Button variant="outline" size="sm" class="h-8 gap-1.5 font-mono text-xs bg-black/30 text-white border-white/25 hover:bg-black/50 hover:text-white">
                <Download class="size-3.5" />
                <RainbowHoverText text="Install & About" />
              </Button>
            </DialogTrigger>
            <DialogContent class="rainbow-card-bg text-white border-white/25">
              <img
                :src="whiteLogoUrl"
                alt="Colorful Language"
                class="h-14 sm:h-16 w-auto block drop-shadow-xs"
              />

              <DialogTitle class="sr-only">Colorful Language — Install &amp; About</DialogTitle>
              <DialogDescription class="text-white/90 leading-relaxed">
                Deterministic grammatical highlighting for English prose in Rust, WebAssembly, CLI, and LSP editors.
              </DialogDescription>

              <div v-if="releaseVersion" class="flex flex-col gap-4 border-t border-white/25 pt-4">
                <div>
                  <div class="flex items-center justify-between gap-2 mb-1.5">
                    <span class="font-mono text-[11px] uppercase tracking-wider text-white/85">
                      Installer v{{ releaseVersion }} (CLI, LSP and editor setup)
                    </span>
                    <Button
                      variant="outline"
                      size="sm"
                      class="h-7 px-2 font-mono text-xs bg-black/35 text-white border-white/30 hover:bg-black/55 hover:text-white"
                      @click="copyInstallCommand('installer', installerCmd)"
                    >
                      <Check v-if="copiedCommand === 'installer'" class="size-3.5" />
                      <Copy v-else class="size-3.5" />
                      {{ copiedCommand === 'installer' ? 'Copied' : 'Copy' }}
                    </Button>
                  </div>
                  <pre class="whitespace-pre-wrap break-all rounded-md border border-white/25 bg-black/45 px-3 py-2.5 font-mono text-xs text-white">{{ installerCmd }}</pre>
                </div>

                <div>
                  <div class="flex items-center justify-between gap-2 mb-1.5">
                    <span class="font-mono text-[11px] uppercase tracking-wider text-white/85">
                      Cargo (crates.io)
                    </span>
                    <Button
                      variant="outline"
                      size="sm"
                      class="h-7 px-2 font-mono text-xs bg-black/35 text-white border-white/30 hover:bg-black/55 hover:text-white"
                      @click="copyInstallCommand('cargo', cargoCmd)"
                    >
                      <Check v-if="copiedCommand === 'cargo'" class="size-3.5" />
                      <Copy v-else class="size-3.5" />
                      {{ copiedCommand === 'cargo' ? 'Copied' : 'Copy' }}
                    </Button>
                  </div>
                  <pre class="overflow-x-auto rounded-md border border-white/25 bg-black/45 px-3 py-2.5 font-mono text-xs text-white">{{ cargoCmd }}</pre>
                </div>
              </div>

              <div class="flex flex-wrap items-center justify-between gap-2 border-t border-white/25 pt-4 font-mono text-xs text-white/90">
                <a
                  href="https://github.com/flyingrobots/colorful-language"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="hover:text-white"
                >
                  <RainbowHoverText text="github.com/flyingrobots/colorful-language" />
                </a>
                <a
                  :href="releaseVersion ? `${releasesUrl}/tag/v${releaseVersion}` : releasesUrl"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="hover:text-white"
                >
                  <RainbowHoverText text="Releases" />
                </a>
              </div>
            </DialogContent>
          </Dialog>

          <!-- Icon-only Theme Switcher -->
          <div class="flex items-center gap-1" role="group" aria-label="Color theme">
            <Tooltip v-for="opt in themeOptions" :key="opt.value">
              <TooltipTrigger as-child>
                <Button
                  :variant="preference === opt.value ? 'secondary' : 'outline'"
                  size="icon"
                  :class="
                    preference === opt.value
                      ? 'size-8 border-white/25 bg-white text-black hover:bg-white/90 hover:text-black'
                      : 'size-8 border-white/25 bg-black/30 text-white hover:bg-black/50 hover:text-white'
                  "
                  :aria-label="opt.label"
                  :aria-pressed="preference === opt.value"
                  @click="setPreference(opt.value)"
                >
                  <Sun v-if="opt.value === 'light'" class="size-4" />
                  <Moon v-else-if="opt.value === 'dark'" class="size-4" />
                  <Monitor v-else class="size-4" />
                </Button>
              </TooltipTrigger>
              <TooltipContent>{{ opt.label }}</TooltipContent>
            </Tooltip>
          </div>
        </div>
      </header>

      <!-- 50 / 50 Split-Pane Instrument -->
      <main class="flex-1 grid grid-cols-1 lg:grid-cols-2 min-h-0 lg:overflow-hidden">
        <!-- Left Pane: Write -->
        <section data-gsap="pane" aria-label="Write" class="flex flex-col border-b lg:border-b-0 lg:border-r border-border min-h-0 lg:overflow-hidden">
          <div class="toolbar-scrollbar shrink-0 h-11 border-b border-border px-4 sm:px-6 flex items-center justify-between gap-2 overflow-x-auto">
            <div class="flex items-center gap-1.5 shrink-0" role="group" aria-label="Curated examples">
              <Tooltip v-for="example in CURATED_EXAMPLES" :key="example.id">
                <TooltipTrigger as-child>
                  <Button
                    :variant="activeExampleId === example.id ? 'default' : 'outline'"
                    size="sm"
                    class="h-7 px-2.5 text-xs"
                    @click="selectExample(example.id)"
                  >
                    <RainbowHoverText :text="example.title" />
                  </Button>
                </TooltipTrigger>
                <TooltipContent>{{ example.description }}</TooltipContent>
              </Tooltip>
            </div>
            <div class="flex items-center gap-2.5 shrink-0">
              <span class="font-mono text-[11px] tabular-nums text-muted-foreground whitespace-nowrap">
                {{ analysisState.utf8Bytes.toLocaleString() }} / {{ MAX_INPUT_BYTES.toLocaleString() }} B
              </span>
              <Button
                variant="outline"
                size="sm"
                :disabled="prose.length === 0"
                class="h-7 px-2.5 text-xs"
                @click="prose = ''"
              >
                <RotateCcw class="size-3" />
                <RainbowHoverText text="Clear" />
              </Button>
            </div>
          </div>

        <!-- Matching grid-alignment strip -->
        <div class="shrink-0 h-9 border-b border-border px-4 sm:px-6 flex items-center justify-between gap-2 font-mono text-[11px] tabular-nums text-muted-foreground">
          <span>
            {{ structureCounts.paragraphs }} {{ structureCounts.paragraphs === 1 ? 'paragraph' : 'paragraphs' }}
            ·
            {{ structureCounts.sentences }} {{ structureCounts.sentences === 1 ? 'sentence' : 'sentences' }}
          </span>
          <span>
            {{ wordCount }} {{ wordCount === 1 ? 'word' : 'words' }}
          </span>
        </div>

        <label for="prose-editor" class="sr-only">Prose editor</label>
        <textarea
          id="prose-editor"
          ref="editorRef"
          v-model="prose"
          spellcheck="false"
          placeholder="Write or paste prose…"
          class="no-scrollbar flex-1 w-full min-h-64 lg:min-h-0 p-6 sm:p-8 bg-transparent text-[19px] sm:text-[20px] leading-[1.9] text-foreground caret-foreground placeholder:text-muted-foreground/60 focus:outline-none resize-none overflow-y-auto cursor-text"
          @scroll="syncScroll('editor')"
        />
      </section>

      <!-- Right Pane: Inspect -->
      <section data-gsap="pane" aria-label="Inspect" class="flex flex-col min-h-0 lg:overflow-hidden">
        <Alert v-if="analysisState.error" variant="destructive" class="shrink-0 rounded-none border-x-0 border-t-0">
          <AlertTitle>Analysis halted ({{ analysisState.error.code }})</AlertTitle>
          <AlertDescription>
            {{ analysisState.error.message }} No partial output is shown.
          </AlertDescription>
        </Alert>

        <Tabs v-model="activeTab" default-value="highlighted" class="flex-1 flex flex-col gap-0 min-h-0 lg:overflow-hidden">
          <div class="shrink-0 h-11 border-b border-border px-4 sm:px-6 flex items-center justify-between gap-2">
            <TabsList class="bg-transparent p-0 h-11 gap-4 rounded-none">
              <TabsTrigger
                value="highlighted"
                class="rounded-none border-b-2 border-transparent data-[state=active]:border-foreground data-[state=active]:bg-transparent data-[state=active]:shadow-none px-1 py-2.5 text-xs font-medium cursor-pointer"
              >
                <Sparkles class="size-3.5" />
                <RainbowHoverText text="Highlighted" />
              </TabsTrigger>
              <TabsTrigger
                value="accessible"
                class="rounded-none border-b-2 border-transparent data-[state=active]:border-foreground data-[state=active]:bg-transparent data-[state=active]:shadow-none px-1 py-2.5 text-xs font-medium cursor-pointer"
              >
                <FileText class="size-3.5" />
                <RainbowHoverText text="Text Equivalent" />
              </TabsTrigger>
              <TabsTrigger
                value="ir"
                class="rounded-none border-b-2 border-transparent data-[state=active]:border-foreground data-[state=active]:bg-transparent data-[state=active]:shadow-none px-1 py-2.5 text-xs font-medium cursor-pointer"
              >
                <Code2 class="size-3.5" />
                <RainbowHoverText text="Canonical IR" />
              </TabsTrigger>
            </TabsList>

            <div class="flex items-center gap-3 font-mono text-[11px] tabular-nums text-muted-foreground">
              <span v-if="analysisState.status === 'analyzing'">Analyzing…</span>
              <span v-else-if="analysisState.elapsedMs !== null">{{ analysisState.elapsedMs.toFixed(1) }} ms</span>
            </div>
          </div>

          <!-- Highlighted Prose + Compact Filter Strip + Token Readout Strip -->
          <TabsContent value="highlighted" class="flex-1 flex flex-col mt-0 min-h-0 lg:overflow-hidden">
            <!-- Single-Line Compact Filter Chips -->
            <div class="shrink-0 h-9 border-b border-border px-4 sm:px-6 flex items-center gap-1 overflow-x-auto">
              <Tooltip v-for="item in CATEGORY_LEGEND" :key="item.key">
                <TooltipTrigger as-child>
                  <Button
                    :variant="activeCategoryFilter === item.key ? 'default' : 'ghost'"
                    size="sm"
                    :aria-pressed="activeCategoryFilter === item.key"
                    class="h-6 px-1.5 text-[11px] gap-1 shrink-0"
                    @click="toggleCategoryFilter(item.key)"
                  >
                    <span :class="['size-1.5 rounded-full shrink-0', item.dotClass]" />
                    <RainbowHoverText :text="item.label" />
                    <span class="font-mono text-[10px] tabular-nums opacity-70">
                      {{ categoryCounts.get(item.key) ?? 0 }}
                    </span>
                  </Button>
                </TooltipTrigger>
                <TooltipContent>{{ item.description }}</TooltipContent>
              </Tooltip>
              <Button
                v-if="activeCategoryFilter"
                variant="ghost"
                size="sm"
                class="ml-auto h-6 px-2 text-[11px] shrink-0"
                @click="activeCategoryFilter = null"
              >
                <RainbowHoverText text="Reset" />
              </Button>
            </div>

            <!-- Flowing Editorial Prose -->
            <div
              ref="proseOutRef"
              class="no-scrollbar flex-1 min-h-64 lg:min-h-0 p-6 sm:p-8 text-[19px] sm:text-[20px] leading-[1.9] whitespace-pre-wrap break-words overflow-y-auto"
              role="region"
              aria-label="Grammatically highlighted prose"
              @scroll="syncScroll('prose')"
              @keydown="handleTokenKeydown"
            >
              <template v-if="projectedTokens.length === 0 && prose.length === 0">
                <span class="opacity-65">
                  <span class="text-chart-2">Write</span>{{ ' ' }}<span class="text-chart-5">or</span>{{ ' ' }}<span class="text-chart-2">paste</span>{{ ' ' }}<span class="text-chart-1">prose</span>{{ ' ' }}<span class="text-chart-5">on</span>{{ ' ' }}<span class="text-chart-5">the</span>{{ ' ' }}<span class="text-chart-1">left</span><span class="text-muted-foreground">.</span>
                </span>
              </template>
              <template v-else>
                <template v-for="seg in segments" :key="seg.key">
                  <span v-if="seg.kind === 'gap'">{{ seg.text }}</span>
                  <HoverCard
                    v-else-if="seg.token"
                    :open="selectedToken ? selectedToken.occurrenceId === seg.token.occurrenceId : undefined"
                    :open-delay="180"
                    :close-delay="100"
                  >
                    <HoverCardTrigger as-child>
                      <button
                        type="button"
                        :aria-pressed="selectedToken?.occurrenceId === seg.token.occurrenceId"
                        :aria-label="`${seg.text}: ${describeToken(seg.token)}`"
                        :class="[
                          'inline appearance-none bg-transparent border-0 p-0 m-0 rounded-none font-[inherit] leading-[inherit] tracking-[inherit] cursor-pointer hover:underline hover:underline-offset-4 focus-visible:outline-none focus-visible:underline focus-visible:underline-offset-4',
                          seg.token.swatchClass,
                          activeCategoryFilter && activeCategoryFilter !== seg.token.category
                            ? 'opacity-25'
                            : 'opacity-100',
                          selectedToken?.occurrenceId === seg.token.occurrenceId
                            ? 'underline underline-offset-4 decoration-2'
                            : '',
                        ]"
                        @click="
                          selectedOccurrenceId =
                            selectedOccurrenceId === seg.token.occurrenceId
                              ? null
                              : seg.token.occurrenceId
                        "
                      >{{ seg.text }}</button>
                    </HoverCardTrigger>
                    <HoverCardContent
                      v-if="!selectedToken || selectedToken.occurrenceId === seg.token.occurrenceId"
                      class="w-80 rainbow-card-bg text-white border-white/25"
                    >
                      <div class="flex items-baseline justify-between gap-2 border-b border-white/25 pb-2 mb-2.5">
                        <div class="flex items-baseline gap-2 min-w-0">
                          <span class="font-mono text-xs font-semibold text-white shrink-0">
                            Word #{{ seg.token.occurrenceId }}
                          </span>
                          <code class="font-mono text-sm font-semibold text-white bg-black/30 px-1.5 py-0.5 rounded-sm truncate">
                            {{ seg.token.surface }}
                          </code>
                        </div>
                        <span class="font-mono text-[10px] text-white/80 shrink-0">
                          {{ seg.token.byteRange.startUtf8 }}..{{ seg.token.byteRange.endUtf8 }} B
                        </span>
                      </div>
                      <dl class="grid grid-cols-2 gap-x-4 gap-y-2 text-xs">
                        <div class="col-span-2">
                          <dt class="text-[10px] uppercase tracking-wider text-white/75">Role</dt>
                          <dd class="mt-0.5 font-mono text-white">{{ seg.token.detailLabel }}</dd>
                        </div>
                        <div v-if="seg.token.syntacticRoles.length > 0" class="col-span-2">
                          <dt class="text-[10px] uppercase tracking-wider text-white/75">Syntactic Span</dt>
                          <dd class="mt-0.5 font-mono text-white">{{ seg.token.syntacticRoles.join(' · ') }}</dd>
                        </div>
                        <div>
                          <dt class="text-[10px] uppercase tracking-wider text-white/75">Kind</dt>
                          <dd class="mt-0.5 font-mono text-white">{{ seg.token.tokenKind }}</dd>
                        </div>
                        <div>
                          <dt class="text-[10px] uppercase tracking-wider text-white/75">Class</dt>
                          <dd class="mt-0.5 font-mono text-white break-all">{{ seg.token.lexicalClass ?? '—' }}</dd>
                        </div>
                        <div>
                          <dt class="text-[10px] uppercase tracking-wider text-white/75">Open</dt>
                          <dd class="mt-0.5 font-mono text-white">{{ seg.token.openClassKind ?? '—' }}</dd>
                        </div>
                        <div>
                          <dt class="text-[10px] uppercase tracking-wider text-white/75">Func</dt>
                          <dd class="mt-0.5 font-mono text-white">{{ seg.token.functionKind ?? '—' }}</dd>
                        </div>
                      </dl>
                      <div class="mt-2.5 border-t border-white/25 pt-2">
                        <button
                          type="button"
                          class="flex w-full items-center justify-between font-mono text-[11px] text-white/90 hover:text-white cursor-pointer"
                          :aria-expanded="aboutExpanded"
                          @click="aboutExpanded = !aboutExpanded"
                        >
                          <span>{{ aboutHeading(seg.token.category) }}</span>
                          <span>{{ aboutExpanded ? '▾' : '▸' }}</span>
                        </button>
                        <div v-if="aboutExpanded" class="mt-2 flex flex-col gap-2 text-xs">
                          <div v-for="entry in grammarGuide(seg.token)" :key="entry.heading">
                            <div class="font-mono text-[10px] uppercase tracking-wider text-white/80">
                              {{ entry.heading }}
                            </div>
                            <p class="mt-0.5 text-white/95 leading-snug">
                              {{ entry.text }}
                            </p>
                          </div>
                        </div>
                      </div>
                    </HoverCardContent>
                  </HoverCard>
                </template>
              </template>
            </div>

            <div v-if="selectedToken" class="sr-only" aria-live="polite">
              Word #{{ selectedToken.occurrenceId }} {{ selectedToken.surface }} {{ describeToken(selectedToken) }}
            </div>
          </TabsContent>

          <!-- Accessible Text-Equivalent Breakdown -->
          <TabsContent value="accessible" class="flex-1 flex flex-col mt-0 min-h-0 lg:overflow-hidden">
            <div class="shrink-0 h-9 border-b border-border px-4 sm:px-6 flex items-center font-mono text-[11px] text-muted-foreground">
              {{ structureCounts.paragraphs }} {{ structureCounts.paragraphs === 1 ? 'paragraph' : 'paragraphs' }}
              · {{ structureCounts.sentences }} {{ structureCounts.sentences === 1 ? 'sentence' : 'sentences' }}
              · {{ wordCount }} {{ wordCount === 1 ? 'word' : 'words' }}
            </div>
            <div class="no-scrollbar flex-1 overflow-auto">
              <table class="w-full text-left text-sm">
                <thead class="border-b border-border bg-muted/30 text-muted-foreground text-[11px] uppercase tracking-wider">
                  <tr>
                    <th class="px-4 py-2 font-medium">#</th>
                    <th class="px-4 py-2 font-medium">Word</th>
                    <th class="px-4 py-2 font-medium">Classification</th>
                    <th class="px-4 py-2 font-medium">Kind</th>
                    <th class="px-4 py-2 font-medium">UTF-8 Range</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-border">
                  <tr v-for="tok in projectedTokens" :key="tok.occurrenceId" class="hover:bg-muted/30">
                    <td class="px-4 py-2 font-mono text-xs text-muted-foreground">
                      {{ tok.occurrenceId }}
                    </td>
                    <td class="px-4 py-2 font-mono font-medium">{{ tok.surface }}</td>
                    <td class="px-4 py-2">{{ describeToken(tok) }}</td>
                    <td class="px-4 py-2 font-mono text-xs">{{ tok.tokenKind }}</td>
                    <td class="px-4 py-2 font-mono text-xs text-muted-foreground">
                      [{{ tok.byteRange.startUtf8 }}, {{ tok.byteRange.endUtf8 }})
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </TabsContent>

          <!-- Canonical IR Inspector -->
          <TabsContent value="ir" class="flex-1 flex flex-col mt-0 min-h-0 lg:overflow-hidden">
            <div v-if="analysisState.analysis" class="shrink-0 h-9 border-b border-border px-4 sm:px-6 flex items-center justify-between gap-2">
              <div class="flex items-center gap-3 font-mono text-[11px] text-muted-foreground truncate">
                <span>{{ analysisState.analysis.contractVersion }}</span>
                <span class="truncate">{{ analysisState.analysis.source.contentHash.slice(0, 19) }}…</span>
              </div>
              <Button variant="ghost" size="sm" class="h-7 px-2 font-mono text-xs shrink-0" @click="copyCanonicalIr">
                <Check v-if="copiedIr" class="size-3.5" />
                <Copy v-else class="size-3.5" />
                {{ copiedIr ? 'Copied' : 'Copy IR' }}
              </Button>
            </div>
            <pre
              v-if="analysisState.analysis"
              class="no-scrollbar flex-1 min-h-0 overflow-auto p-6 font-mono text-xs leading-relaxed"
            ><span v-for="(tok, idx) in highlightedIrTokens" :key="idx" :class="tok.cls">{{ tok.text }}</span></pre>
          </TabsContent>
        </Tabs>
      </section>
    </main>

    <!-- Animated Rainbow Chrome Footer -->
    <footer data-gsap="footer" class="shrink-0 border-t border-white/20 px-4 sm:px-6 py-2.5 flex flex-wrap items-center justify-between gap-2 font-mono text-[11px] rainbow-card-bg text-white/95">
      <span>Local WASM · Zero network · Zero telemetry</span>
      <span>
        Copyright © {{ currentYear }} 🎨
        <a
          href="https://github.com/flyingrobots/colorful-language"
          target="_blank"
          rel="noopener noreferrer"
          class="text-white font-semibold"
        >
          <RainbowHoverText text="FlyingRobots" />
        </a>
      </span>
      <span>
        {{ analysisState.analysis?.contractVersion ?? 'colorful.syntax/v1' }}
        <template v-if="analysisState.version"> · {{ analysisState.version }}</template>
      </span>
    </footer>
    </div>
  </TooltipProvider>
</template>
