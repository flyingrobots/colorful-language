export interface ByteRange {
  startUtf8: number;
  endUtf8: number;
}

export interface IrToken {
  occurrenceId: number;
  tokenKind: string;
  lexicalClass: string | null;
  openClassKind: string | null;
  functionKind: string | null;
  byteRange: ByteRange;
}

export interface StructureNode {
  nodeId: number;
  kind: string;
  depth: number;
  childNodeIds: number[];
  byteRange: ByteRange;
}

export interface DocumentAnalysis {
  contractVersion: string;
  schemaHash?: string;
  vocabularyHash?: string;
  source: {
    unitId: string;
    utf8ByteLength: number;
    contentHash: string;
  };
  structure: StructureNode[];
  tokens: IrToken[];
  derivation: Array<{
    passId: string;
    ruleId: string;
    compilerBuildHash: string;
    sourceRanges: ByteRange[];
  }>;
  diagnostics: unknown[];
}

export interface SyntacticSpan {
  byteRange: ByteRange;
  roles: string[];
}

export interface ProjectedToken extends IrToken {
  category: string;
  roleLabel: string;
  detailLabel: string;
  syntacticRoles: string[];
  swatchClass: string;
  underlineClass: string;
  surface: string;
  utf16Range: {
    startUtf16: number;
    endUtf16: number;
  };
}

export interface HighlightSegment {
  kind: 'gap' | 'token';
  key: string;
  text: string;
  token?: ProjectedToken;
}

export interface CategoryLegendItem {
  key: string;
  label: string;
  description: string;
  swatchClass: string;
  underlineClass: string;
  dotClass: string;
}

export interface CuratedExample {
  id: string;
  title: string;
  description: string;
  text: string;
}

export const CATEGORY_LEGEND: CategoryLegendItem[];
export const CURATED_EXAMPLES: CuratedExample[];

export function buildUtf8ToUtf16Map(text: string): Int32Array;
export function classifyToken(token: IrToken): {
  category: string;
  roleLabel: string;
  detailLabel: string;
  swatchClass: string;
  underlineClass: string;
};
export interface GrammarGuideEntry {
  heading: string;
  text: string;
}

export function grammarGuide(token: ProjectedToken): GrammarGuideEntry[];
export function projectTokens(
  text: string,
  ir: Pick<DocumentAnalysis, 'tokens'> | null | undefined,
  syntacticSpans?: SyntacticSpan[] | null,
  work?: Partial<Record<'mapped' | 'visited' | 'enters' | 'exits' | 'depth' | 'labels', number>>,
): ProjectedToken[];
export function buildHighlightedSegments(text: string, projectedTokens: ProjectedToken[]): HighlightSegment[];
