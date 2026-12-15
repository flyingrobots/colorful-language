const encoder = new TextEncoder();

export const CATEGORY_LEGEND = [
  {
    key: 'noun',
    label: 'Noun',
    description: 'Open-class nouns and named entities.',
    swatchClass: 'text-chart-1',
    underlineClass: '',
    dotClass: 'bg-chart-1',
  },
  {
    key: 'verb',
    label: 'Verb',
    description: 'Open-class actions, states, and predicates.',
    swatchClass: 'text-chart-2',
    underlineClass: '',
    dotClass: 'bg-chart-2',
  },
  {
    key: 'adjective',
    label: 'Adjective',
    description: 'Open-class modifiers of nouns.',
    swatchClass: 'text-chart-3',
    underlineClass: '',
    dotClass: 'bg-chart-3',
  },
  {
    key: 'adverb',
    label: 'Adverb',
    description: 'Open-class modifiers of verbs, clauses, or adjectives.',
    swatchClass: 'text-chart-4',
    underlineClass: '',
    dotClass: 'bg-chart-4',
  },
  {
    key: 'function',
    label: 'Function',
    description: 'Closed-class words: articles, prepositions, pronouns, conjunctions.',
    swatchClass: 'text-chart-5',
    underlineClass: '',
    dotClass: 'bg-chart-5',
  },
  {
    key: 'content',
    label: 'Content',
    description: 'Open-class content words without a narrower open-class tag.',
    swatchClass: 'text-foreground',
    underlineClass: '',
    dotClass: 'bg-foreground/60',
  },
  {
    key: 'number',
    label: 'Number',
    description: 'Numeric literals and quantities.',
    swatchClass: 'text-destructive',
    underlineClass: '',
    dotClass: 'bg-destructive',
  },
  {
    key: 'punctuation',
    label: 'Punct',
    description: 'Sentence delimiters, quotes, and symbols.',
    swatchClass: 'text-muted-foreground',
    underlineClass: '',
    dotClass: 'bg-muted-foreground/50',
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

export function grammarGuide(token) {
  switch (token.category) {
    case 'verb':
      return [
        {
          heading: 'Action & State',
          text: 'Action (run, think), Stative (know, believe), or Linking (be, seem, feel).',
        },
        {
          heading: 'Object & Form',
          text: 'Transitive (takes an object) vs. Intransitive (sleep, arrive); Regular (-ed) vs. Irregular (go → went); Phrasal (give up, break down).',
        },
        {
          heading: 'Helping & Modals',
          text: 'Pairs with auxiliaries (be, do, have) and modals (can, must, should, will) for tense, voice, or mood.',
        },
      ];
    case 'noun':
      return [
        {
          heading: 'Entities & Concepts',
          text: 'Names people, places, things, ideas, or proper nouns.',
        },
        {
          heading: 'Roles in Clause',
          text: 'Serves as subject, direct/indirect object, or object of a preposition.',
        },
      ];
    case 'adjective':
      return [
        {
          heading: 'Modification',
          text: 'Describes or narrows a noun (quick, bright, vertical); appears attributively or after a linking verb.',
        },
      ];
    case 'adverb':
      return [
        {
          heading: 'Modification',
          text: 'Modifies a verb, adjective, clause, or another adverb (quietly, independently, fast).',
        },
      ];
    case 'function':
      if (token.functionKind === 'AUXILIARY') {
        return [
          {
            heading: 'Helping & Modals',
            text: 'Auxiliary (be, do, have) or Modal (can, could, may, might, must, should, will, would) — teams up with a main verb for tense, voice, or mood.',
          },
        ];
      }
      return [
        {
          heading: 'Sentence Skeleton',
          text: 'Closed-class structure word (article, preposition, pronoun, conjunction, or auxiliary) that binds content words together.',
        },
      ];
    case 'number':
      return [
        {
          heading: 'Numeric Literal',
          text: 'Cardinal, decimal, or Unicode numeral representing a quantity or identifier.',
        },
      ];
    case 'punctuation':
      return [
        {
          heading: 'Delimiter & Cadence',
          text: 'Marks sentence boundaries, clauses, quotes, or symbols.',
        },
      ];
    default:
      return [
        {
          heading: 'Open-Class Content',
          text: 'Content word not yet narrowed to a specific noun, verb, adjective, or adverb entry.',
        },
      ];
  }
}

const SYNTACTIC_ROLE_LABELS = {
  SUBJECT: 'Subject',
  MENTION: 'Mention',
  UTTERANCE: 'Utterance',
};

function formatSyntacticRole(role) {
  return SYNTACTIC_ROLE_LABELS[role] ?? role;
}

function tokenSyntacticRoles(token, syntacticSpans) {
  if (!Array.isArray(syntacticSpans) || syntacticSpans.length === 0 || token.tokenKind !== 'WORD') {
    return [];
  }
  const roles = [];
  for (const span of syntacticSpans) {
    if (
      span?.byteRange &&
      token.byteRange.startUtf8 >= span.byteRange.startUtf8 &&
      token.byteRange.endUtf8 <= span.byteRange.endUtf8 &&
      Array.isArray(span.roles)
    ) {
      for (const role of span.roles) {
        const label = formatSyntacticRole(role);
        if (!roles.includes(label)) {
          roles.push(label);
        }
      }
    }
  }
  return roles;
}

export function projectTokens(text, ir, syntacticSpans = []) {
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
    const syntacticRoles = tokenSyntacticRoles(token, syntacticSpans);

    return {
      ...token,
      ...meta,
      syntacticRoles,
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
