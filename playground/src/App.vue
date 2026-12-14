<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import {
  Check,
  Code2,
  Copy,
  FileText,
  Info,
  Lock,
  Monitor,
  Moon,
  RotateCcw,
  Sparkles,
  Sun,
} from 'lucide-vue-next';

import Alert from '@/components/ui/Alert.vue';
import AlertDescription from '@/components/ui/AlertDescription.vue';
import AlertTitle from '@/components/ui/AlertTitle.vue';
import Badge from '@/components/ui/Badge.vue';
import Button from '@/components/ui/Button.vue';
import Card from '@/components/ui/Card.vue';
import CardContent from '@/components/ui/CardContent.vue';
import CardDescription from '@/components/ui/CardDescription.vue';
import CardFooter from '@/components/ui/CardFooter.vue';
import CardHeader from '@/components/ui/CardHeader.vue';
import CardTitle from '@/components/ui/CardTitle.vue';
import Kbd from '@/components/ui/Kbd.vue';
import Separator from '@/components/ui/Separator.vue';
import Tabs from '@/components/ui/Tabs.vue';
import TabsContent from '@/components/ui/TabsContent.vue';
import TabsList from '@/components/ui/TabsList.vue';
import TabsTrigger from '@/components/ui/TabsTrigger.vue';

import {
  AnalysisController,
  MAX_INPUT_BYTES,
  type AnalysisState,
} from '@/lib/analysis-controller';
import {
  buildHighlightedSegments,
  CATEGORY_LEGEND,
  CURATED_EXAMPLES,
  projectTokens,
  type ProjectedToken,
} from '@/lib/ir-projection';
import { useTheme, type ThemePreference } from '@/lib/theme';
import { createWorkerClient } from '@/lib/worker-client';

const { preference, setPreference } = useTheme();

const prose = ref(CURATED_EXAMPLES[0].text);
const activeExampleId = ref<string | null>(CURATED_EXAMPLES[0].id);
const activeTab = ref<'highlighted' | 'accessible' | 'ir'>('highlighted');
const activeCategoryFilter = ref<string | null>(null);
const selectedOccurrenceId = ref<number | null>(null);
const irExpanded = ref(false);
const copiedIr = ref(false);

const analysisState = ref<AnalysisState>({
  status: 'loading',
  analysis: null,
  analyzedText: null,
  canonicalJson: null,
  error: null,
  elapsedMs: null,
  version: null,
  utf8Bytes: new TextEncoder().encode(prose.value).length,
  lastRequestId: 0,
});

let controller: AnalysisController | null = null;
let debounceTimer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  const client = createWorkerClient();
  controller = new AnalysisController(client, (next) => {
    analysisState.value = next;
  });
  void controller.analyze(prose.value);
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
  return projectTokens(analysisState.value.analyzedText, analysisState.value.analysis);
});

const segments = computed(() => {
  if (analysisState.value.analyzedText === null) return [];
  return buildHighlightedSegments(analysisState.value.analyzedText, projectedTokens.value);
});

const selectedToken = computed<ProjectedToken | null>(() => {
  if (projectedTokens.value.length === 0) return null;
  if (selectedOccurrenceId.value !== null) {
    const found = projectedTokens.value.find(
      (tok) => tok.occurrenceId === selectedOccurrenceId.value,
    );
    if (found) return found;
  }
  return projectedTokens.value[0] ?? null;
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

const structureCounts = computed(() => {
  const nodes = analysisState.value.analysis?.structure ?? [];
  return {
    paragraphs: nodes.filter((n) => n.kind === 'PARAGRAPH').length,
    sentences: nodes.filter((n) => n.kind === 'SENTENCE').length,
  };
});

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
  if (event.key === 'ArrowRight' || event.key === 'l' || event.key === 'j') {
    event.preventDefault();
    stepTokenSelection(1);
  } else if (event.key === 'ArrowLeft' || event.key === 'h' || event.key === 'k') {
    event.preventDefault();
    stepTokenSelection(-1);
  }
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

const themeOptions: Array<{ value: ThemePreference; label: string }> = [
  { value: 'light', label: 'Light' },
  { value: 'dark', label: 'Dark' },
  { value: 'system', label: 'System' },
];
</script>

<template>
  <div class="min-h-screen flex flex-col bg-background text-foreground">
    <!-- Top Bar -->
    <header class="border-b border-border bg-card/60 backdrop-blur-sm">
      <div class="mx-auto w-full max-w-[1600px] px-4 py-4 sm:px-6 lg:px-8 flex flex-wrap items-center justify-between gap-4">
        <div class="flex flex-col gap-1">
          <div class="flex flex-wrap items-center gap-2.5">
            <h1 class="text-2xl sm:text-3xl font-bold tracking-tight">
              Colorful Language
            </h1>
            <Badge variant="secondary">
              <Sparkles class="size-3.5" />
              WASM Playground
            </Badge>
            <Badge v-if="analysisState.version" variant="outline">
              {{ analysisState.version }}
            </Badge>
          </div>
          <p class="text-sm text-muted-foreground">
            Live grammatical highlighting powered by the production Rust parser, lexicon, and IR projection in WebAssembly.
          </p>
        </div>

        <!-- Theme Switcher -->
        <div class="flex items-center gap-2" role="group" aria-label="Color theme">
          <Button
            v-for="opt in themeOptions"
            :key="opt.value"
            :variant="preference === opt.value ? 'default' : 'outline'"
            size="sm"
            :aria-pressed="preference === opt.value"
            @click="setPreference(opt.value)"
          >
            <Sun v-if="opt.value === 'light'" />
            <Moon v-else-if="opt.value === 'dark'" />
            <Monitor v-else />
            {{ opt.label }}
          </Button>
        </div>
      </div>
    </header>

    <!-- Main Content -->
    <main class="mx-auto w-full max-w-[1600px] flex-1 px-4 py-6 sm:px-6 lg:px-8 flex flex-col gap-6">
      <!-- Curated Examples -->
      <section aria-label="Curated examples" class="flex flex-col gap-2.5">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
            Try an example
          </span>
          <span class="text-xs text-muted-foreground">
            Click any example to load it into the editor
          </span>
        </div>
        <div class="flex flex-wrap gap-2">
          <Button
            v-for="example in CURATED_EXAMPLES"
            :key="example.id"
            :variant="activeExampleId === example.id ? 'default' : 'outline'"
            size="sm"
            :title="example.description"
            @click="selectExample(example.id)"
          >
            {{ example.title }}
          </Button>
        </div>
      </section>

      <!-- Responsive Two-Column Workspace -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
        <!-- Left Column: Editor + Legend -->
        <div class="lg:col-span-6 flex flex-col gap-6">
          <Card>
            <CardHeader>
              <div class="flex items-center justify-between gap-2">
                <CardTitle>Write</CardTitle>
                <div class="flex items-center gap-2">
                  <Badge variant="muted">
                    {{ analysisState.utf8Bytes.toLocaleString() }} / {{ MAX_INPUT_BYTES.toLocaleString() }} B
                  </Badge>
                  <Button
                    variant="ghost"
                    size="sm"
                    :disabled="prose.length === 0"
                    @click="prose = ''"
                  >
                    <RotateCcw />
                    Clear
                  </Button>
                </div>
              </div>
              <CardDescription>
                Type or paste prose below. Every edit is segmented and classified locally inside a Web Worker.
              </CardDescription>
            </CardHeader>
            <CardContent class="flex flex-col gap-3">
              <label for="prose-editor" class="sr-only">Prose editor</label>
              <textarea
                id="prose-editor"
                v-model="prose"
                rows="8"
                spellcheck="false"
                placeholder="Type a sentence to see its grammatical structure..."
                class="w-full min-h-48 rounded-lg border border-input bg-background px-4 py-3 text-base sm:text-lg leading-relaxed text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring resize-y"
              />
              <p class="flex items-center gap-2 text-xs sm:text-sm text-muted-foreground">
                <Lock class="size-4 shrink-0 text-primary" />
                <span>
                  <strong class="font-medium text-foreground">Your writing stays in your browser.</strong>
                  Zero network calls, zero telemetry, zero analytics.
                </span>
              </p>
            </CardContent>
          </Card>

          <!-- Interactive Color Legend -->
          <Card>
            <CardHeader>
              <div class="flex items-center justify-between gap-2">
                <CardTitle>Color Legend</CardTitle>
                <Button
                  v-if="activeCategoryFilter"
                  variant="ghost"
                  size="sm"
                  @click="activeCategoryFilter = null"
                >
                  Show all
                </Button>
              </div>
              <CardDescription>
                Click any grammatical category to isolate matching tokens in the highlighted view.
              </CardDescription>
            </CardHeader>
            <CardContent class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
              <button
                v-for="item in CATEGORY_LEGEND"
                :key="item.key"
                type="button"
                :aria-pressed="activeCategoryFilter === item.key"
                :class="[
                  'flex items-start justify-between gap-3 rounded-lg border p-3 text-left transition-all cursor-pointer focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
                  activeCategoryFilter === item.key
                    ? 'border-primary bg-accent/60 shadow-sm'
                    : 'border-border bg-background hover:bg-accent/40',
                ]"
                @click="toggleCategoryFilter(item.key)"
              >
                <div class="flex flex-col gap-1">
                  <div class="flex items-center gap-2">
                    <span
                      :class="[
                        'inline-block rounded border px-2 py-0.5 text-xs font-semibold',
                        item.swatchClass,
                      ]"
                    >
                      {{ item.label }}
                    </span>
                  </div>
                  <span class="text-xs text-muted-foreground">
                    {{ item.description }}
                  </span>
                </div>
                <Badge variant="muted">
                  {{ categoryCounts.get(item.key) ?? 0 }}
                </Badge>
              </button>
            </CardContent>
          </Card>
        </div>

        <!-- Right Column: Error Banner + Highlighted / Accessible / IR Inspector -->
        <div class="lg:col-span-6 flex flex-col gap-6">
          <Alert v-if="analysisState.error" variant="destructive">
            <AlertTitle>Analysis halted ({{ analysisState.error.code }})</AlertTitle>
            <AlertDescription>
              {{ analysisState.error.message }} No partial output is shown.
            </AlertDescription>
          </Alert>

          <Card>
            <CardHeader>
              <div class="flex flex-wrap items-center justify-between gap-2">
                <CardTitle>Explore &amp; Inspect</CardTitle>
                <div class="flex flex-wrap items-center gap-2">
                  <Badge v-if="analysisState.status === 'analyzing'" variant="secondary">
                    Analyzing…
                  </Badge>
                  <Badge v-else-if="analysisState.elapsedMs !== null" variant="outline">
                    {{ analysisState.elapsedMs.toFixed(1) }} ms
                  </Badge>
                  <Badge v-if="analysisState.analysis" variant="muted">
                    {{ projectedTokens.length }} tokens
                  </Badge>
                </div>
              </div>
              <CardDescription>
                Switch between interactive highlights, a non-color text breakdown, and the canonical IR output.
              </CardDescription>
            </CardHeader>

            <CardContent>
              <Tabs v-model="activeTab" default-value="highlighted">
                <TabsList class="w-full justify-start overflow-x-auto">
                  <TabsTrigger value="highlighted">
                    <Sparkles class="size-4" />
                    Highlighted
                  </TabsTrigger>
                  <TabsTrigger value="accessible">
                    <FileText class="size-4" />
                    Text Equivalent
                  </TabsTrigger>
                  <TabsTrigger value="ir">
                    <Code2 class="size-4" />
                    Canonical IR
                  </TabsTrigger>
                </TabsList>

                <!-- Highlighted Prose + Token Inspector -->
                <TabsContent value="highlighted" class="flex flex-col gap-4 pt-2">
                  <div
                    class="min-h-44 rounded-lg border border-border bg-background p-4 sm:p-5 text-lg sm:text-xl leading-loose whitespace-pre-wrap break-words"
                    role="region"
                    aria-label="Grammatically highlighted prose"
                    @keydown="handleTokenKeydown"
                  >
                    <template v-if="projectedTokens.length === 0 && prose.length === 0">
                      <span class="text-base text-muted-foreground">
                        Start typing in the editor to inspect grammatical highlights.
                      </span>
                    </template>
                    <template v-else>
                      <template v-for="seg in segments" :key="seg.key">
                        <span v-if="seg.kind === 'gap'">{{ seg.text }}</span>
                        <button
                          v-else-if="seg.token"
                          type="button"
                          :aria-pressed="selectedToken?.occurrenceId === seg.token.occurrenceId"
                          :aria-label="`${seg.text}: ${seg.token.detailLabel}`"
                          :class="[
                            'inline rounded px-1 py-0.5 mx-0.5 border-b-2 transition-all cursor-pointer focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
                            seg.token.swatchClass,
                            seg.token.underlineClass,
                            activeCategoryFilter && activeCategoryFilter !== seg.token.category
                              ? 'opacity-30'
                              : 'opacity-100',
                            selectedToken?.occurrenceId === seg.token.occurrenceId
                              ? 'ring-2 ring-primary font-semibold'
                              : '',
                          ]"
                          @click="selectedOccurrenceId = seg.token.occurrenceId"
                        >
                          {{ seg.text }}
                        </button>
                      </template>
                    </template>
                  </div>

                  <Separator />

                  <!-- Selected Token Inspector -->
                  <div
                    v-if="selectedToken"
                    class="rounded-lg border border-border bg-muted/40 p-4 flex flex-col gap-3"
                    aria-live="polite"
                  >
                    <div class="flex flex-wrap items-center justify-between gap-2">
                      <div class="flex items-center gap-2.5">
                        <Info class="size-4 text-primary" />
                        <span class="text-sm font-semibold">Token #{{ selectedToken.occurrenceId }}</span>
                        <code class="rounded bg-background px-2 py-0.5 text-sm font-mono border border-border">
                          {{ selectedToken.surface }}
                        </code>
                      </div>
                      <div class="flex items-center gap-1.5 text-xs text-muted-foreground">
                        <span>Navigate:</span>
                        <Kbd>←</Kbd>
                        <Kbd>→</Kbd>
                        <span>or</span>
                        <Kbd>h</Kbd>
                        <Kbd>l</Kbd>
                      </div>
                    </div>

                    <dl class="grid grid-cols-2 sm:grid-cols-3 gap-3 text-sm">
                      <div class="rounded-md bg-background p-2.5 border border-border">
                        <dt class="text-xs text-muted-foreground">Role</dt>
                        <dd class="font-medium">{{ selectedToken.detailLabel }}</dd>
                      </div>
                      <div class="rounded-md bg-background p-2.5 border border-border">
                        <dt class="text-xs text-muted-foreground">Token Kind</dt>
                        <dd class="font-mono text-xs sm:text-sm">{{ selectedToken.tokenKind }}</dd>
                      </div>
                      <div class="rounded-md bg-background p-2.5 border border-border">
                        <dt class="text-xs text-muted-foreground">UTF-8 Bytes</dt>
                        <dd class="font-mono text-xs sm:text-sm">
                          {{ selectedToken.byteRange.startUtf8 }}..{{ selectedToken.byteRange.endUtf8 }}
                        </dd>
                      </div>
                      <div class="rounded-md bg-background p-2.5 border border-border">
                        <dt class="text-xs text-muted-foreground">Lexical Class</dt>
                        <dd class="font-mono text-xs sm:text-sm">{{ selectedToken.lexicalClass ?? '—' }}</dd>
                      </div>
                      <div class="rounded-md bg-background p-2.5 border border-border">
                        <dt class="text-xs text-muted-foreground">Open Class</dt>
                        <dd class="font-mono text-xs sm:text-sm">{{ selectedToken.openClassKind ?? '—' }}</dd>
                      </div>
                      <div class="rounded-md bg-background p-2.5 border border-border">
                        <dt class="text-xs text-muted-foreground">Function Kind</dt>
                        <dd class="font-mono text-xs sm:text-sm">{{ selectedToken.functionKind ?? '—' }}</dd>
                      </div>
                    </dl>
                  </div>
                </TabsContent>

                <!-- Accessible Text-Equivalent Results -->
                <TabsContent value="accessible" class="flex flex-col gap-3 pt-2">
                  <p class="text-sm text-muted-foreground">
                    Non-color text-equivalent breakdown: {{ structureCounts.paragraphs }} paragraph(s),
                    {{ structureCounts.sentences }} sentence(s), {{ projectedTokens.length }} token(s).
                  </p>
                  <div class="max-h-96 overflow-auto rounded-lg border border-border">
                    <table class="w-full text-left text-sm">
                      <thead class="bg-muted text-muted-foreground text-xs uppercase">
                        <tr>
                          <th class="px-3 py-2 font-semibold">#</th>
                          <th class="px-3 py-2 font-semibold">Token</th>
                          <th class="px-3 py-2 font-semibold">Classification</th>
                          <th class="px-3 py-2 font-semibold">Token Kind</th>
                          <th class="px-3 py-2 font-semibold">UTF-8 Range</th>
                        </tr>
                      </thead>
                      <tbody class="divide-y divide-border bg-background">
                        <tr v-for="tok in projectedTokens" :key="tok.occurrenceId">
                          <td class="px-3 py-2 font-mono text-xs text-muted-foreground">
                            {{ tok.occurrenceId }}
                          </td>
                          <td class="px-3 py-2 font-mono font-medium">{{ tok.surface }}</td>
                          <td class="px-3 py-2">{{ tok.detailLabel }}</td>
                          <td class="px-3 py-2 font-mono text-xs">{{ tok.tokenKind }}</td>
                          <td class="px-3 py-2 font-mono text-xs text-muted-foreground">
                            [{{ tok.byteRange.startUtf8 }}, {{ tok.byteRange.endUtf8 }})
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>
                </TabsContent>

                <!-- Expandable Canonical IR Inspector -->
                <TabsContent value="ir" class="flex flex-col gap-3 pt-2">
                  <div v-if="analysisState.analysis" class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex flex-wrap items-center gap-2">
                      <Badge variant="outline">{{ analysisState.analysis.contractVersion }}</Badge>
                      <Badge variant="muted">
                        {{ analysisState.analysis.source.contentHash.slice(0, 19) }}…
                      </Badge>
                    </div>
                    <div class="flex items-center gap-2">
                      <Button variant="outline" size="sm" @click="irExpanded = !irExpanded">
                        {{ irExpanded ? 'Collapse JSON' : 'Expand JSON' }}
                      </Button>
                      <Button variant="secondary" size="sm" @click="copyCanonicalIr">
                        <Check v-if="copiedIr" />
                        <Copy v-else />
                        {{ copiedIr ? 'Copied' : 'Copy IR' }}
                      </Button>
                    </div>
                  </div>
                  <pre
                    v-if="analysisState.analysis"
                    :class="[
                      'overflow-auto rounded-lg border border-border bg-muted/40 p-4 font-mono text-xs leading-relaxed',
                      irExpanded ? 'max-h-[34rem]' : 'max-h-56',
                    ]"
                  >{{ formattedIr }}</pre>
                </TabsContent>
              </Tabs>
            </CardContent>

            <CardFooter class="text-xs text-muted-foreground border-t border-border pt-4">
              <span>Schema: {{ analysisState.analysis?.contractVersion ?? 'colorful.syntax/v1' }}</span>
              <span>ABI v1 · Pure Rust → wasm32-unknown-unknown</span>
            </CardFooter>
          </Card>
        </div>
      </div>
    </main>
  </div>
</template>
