const encoder = new TextEncoder();

export const CATEGORY_LEGEND = [
  {
    key: 'noun',
    label: 'Noun',
    description: 'Open-class nouns and named entities.',
    swatchClass: 'bg-chart-1/20 text-foreground border-chart-1',
    underlineClass: 'decoration-chart-1',
  },
  {
    key: 'verb',
    label: 'Verb',
    description: 'Open-class actions, states, and predicates.',
    swatchClass: 'bg-chart-2/20 text-foreground border-chart-2',
    underlineClass: 'decoration-chart-2',
  },
  {
    key: 'adjective',
    label: 'Adjective',
    description: 'Open-class modifiers of nouns.',
    swatchClass: 'bg-chart-3/20 text-foreground border-chart-3',
    underlineClass: 'decoration-chart-3',
  },
  {
    key: 'adverb',
    label: 'Adverb',
    description: 'Open-class modifiers of verbs, clauses, or adjectives.',
    swatchClass: 'bg-chart-4/20 text-foreground border-chart-4',
    underlineClass: 'decoration-chart-4',
  },
  {
    key: 'function',
    label: 'Function',
    description: 'Closed-class words: articles, prepositions, pronouns, conjunctions.',
    swatchClass: 'bg-chart-5/20 text-foreground border-chart-5',
    underlineClass: 'decoration-chart-5',
  },
  {
    key: 'content',
    label: 'Content (Unclassified)',
    description: 'Open-class content words without a narrower open-class tag.',
    swatchClass: 'bg-secondary text-secondary-foreground border-border',
    underlineClass: 'decoration-primary',
  },
  {
    key: 'number',
    label: 'Number',
    description: 'Numeric literals and quantities.',
    swatchClass: 'bg-accent text-accent-foreground border-border',
    underlineClass: 'decoration-muted-foreground',
  },
  {
    key: 'punctuation',
    label: 'Punctuation / Symbol',
    description: 'Sentence delimiters, quotes, and symbols.',
    swatchClass: 'bg-muted text-muted-foreground border-border',
    underlineClass: 'decoration-muted-foreground/60',
  },
];

const CATEGORY_MAP = new Map(CATEGORY_LEGEND.map((item) => [item.key, item]));

export const CURATED_EXAMPLES = [
  {
    id: 'showcase',
    title: 'Color & Grammar',
    description: 'Open-class words, function words, and punctuation in one sentence.',
    text: 'The quick brown fox jumps over the lazy dog while bright ideas shimmer quietly.',
  },
  {
    id: 'ambiguity',
    title: 'Contextual Ambiguity',
    description: 'Words whose grammatical role shifts with surrounding context.',
    text: 'Time flies like an arrow; fruit flies like a banana. Light travels fast, yet a light pack helps.',
  },
  {
    id: 'unicode',
    title: 'Unicode & Emoji',
    description: 'Exact UTF-8 byte-range alignment across accents, emoji, CJK, and RTL text.',
    text: 'Café naïve coöperate 🚀 漢字とかな مرحبا.',
  },
  {
    id: 'technical',
    title: 'Technical Prose',
    description: 'How the pure analysis stack segments structured sentences and numbers.',
    text: 'In 2026, WebAssembly compiles pure Rust parsers into deterministic 1.0 MB browser modules.',
  },
];

/**
 * Build an array mapping every UTF-8 byte offset `0..utf8Len` to its UTF-16
 * code unit offset in `text`. Invalid/mid-codepoint offsets clamp to the next
 * valid code point boundary.
 */
export function buildUtf8ToUtf16Map(text) {
  const utf8Len = encoder.encode(text).length;
  const map = new Int32Array(utf8Len + 1);
  let bytePos = 0;
  let utf16Pos = 0;

  for (const cp of text) {
    const cpUtf16Len = cp.length;
    const cpUtf8Len = encoder.encode(cp).length;
    for (let i = 0; i < cpUtf8Len; i += 1) {
      map[bytePos + i] = utf16Pos;
    }
    bytePos += cpUtf8Len;
    utf16Pos += cpUtf16Len;
  }
  map[bytePos] = utf16Pos;
  return map;
}

function titleCase(value) {
  if (!value) return '';
  return value.charAt(0).toUpperCase() + value.slice(1).toLowerCase();
}

export function classifyToken(token) {
  if (token.openClassKind) {
    const key = token.openClassKind.toLowerCase();
    const known = CATEGORY_MAP.get(key) ?? CATEGORY_MAP.get('content');
    return {
      category: known.key,
      roleLabel: titleCase(token.openClassKind),
      detailLabel: `Content · ${titleCase(token.openClassKind)}`,
      swatchClass: known.swatchClass,
      underlineClass: known.underlineClass,
    };
  }
  if (token.lexicalClass === 'FUNCTION') {
    const known = CATEGORY_MAP.get('function');
    const detail = token.functionKind ? `Function · ${titleCase(token.functionKind)}` : 'Function';
    return {
      category: 'function',
      roleLabel: token.functionKind ? titleCase(token.functionKind) : 'Function',
      detailLabel: detail,
      swatchClass: known.swatchClass,
      underlineClass: known.underlineClass,
    };
  }
  if (token.lexicalClass === 'PROPER_NOUN_CANDIDATE') {
    const known = CATEGORY_MAP.get('noun');
    return {
      category: 'noun',
      roleLabel: 'Proper Noun',
      detailLabel: 'Proper Noun Candidate',
      swatchClass: known.swatchClass,
      underlineClass: known.underlineClass,
    };
  }
  if (token.lexicalClass === 'CONTENT') {
    const known = CATEGORY_MAP.get('content');
    return {
      category: 'content',
      roleLabel: 'Content',
      detailLabel: 'Content · Unclassified',
      swatchClass: known.swatchClass,
      underlineClass: known.underlineClass,
    };
  }
  if (token.tokenKind === 'NUMBER') {
    const known = CATEGORY_MAP.get('number');
    return {
      category: 'number',
      roleLabel: 'Number',
      detailLabel: 'Number',
      swatchClass: known.swatchClass,
      underlineClass: known.underlineClass,
    };
  }
  const known = CATEGORY_MAP.get('punctuation');
  return {
    category: 'punctuation',
    roleLabel: titleCase(token.tokenKind || 'Symbol'),
    detailLabel: titleCase(token.tokenKind || 'Symbol'),
    swatchClass: known.swatchClass,
    underlineClass: known.underlineClass,
  };
}

export function projectTokens(text, ir) {
  if (!ir || !Array.isArray(ir.tokens)) return [];
  const map = buildUtf8ToUtf16Map(text);
  const maxByte = map.length - 1;

  return ir.tokens.map((token) => {
    const startByte = Math.max(0, Math.min(token.byteRange.startUtf8, maxByte));
    const endByte = Math.max(startByte, Math.min(token.byteRange.endUtf8, maxByte));
    const startUtf16 = map[startByte];
    const endUtf16 = map[endByte];
    const surface = text.slice(startUtf16, endUtf16);
    const meta = classifyToken(token);

    return {
      ...token,
      ...meta,
      surface,
      utf16Range: { startUtf16, endUtf16 },
    };
  });
}

export function buildHighlightedSegments(text, projectedTokens) {
  const segments = [];
  let cursor = 0;

  for (const token of projectedTokens) {
    const { startUtf16, endUtf16 } = token.utf16Range;
    if (startUtf16 > cursor) {
      segments.push({
        kind: 'gap',
        key: `gap-${cursor}-${startUtf16}`,
        text: text.slice(cursor, startUtf16),
      });
    }
    if (endUtf16 >= cursor) {
      segments.push({
        kind: 'token',
        key: `tok-${token.occurrenceId}`,
        text: text.slice(startUtf16, endUtf16),
        token,
      });
      cursor = endUtf16;
    }
  }

  if (cursor < text.length) {
    segments.push({
      kind: 'gap',
      key: `gap-${cursor}-${text.length}`,
      text: text.slice(cursor),
    });
  }

  return segments;
}
