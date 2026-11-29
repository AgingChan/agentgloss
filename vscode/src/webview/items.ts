export interface ReviewItemLike {
  id: string;
  kind: string;
  status: string;
  body?: string | null;
  anchor: { line_start: number; line_end: number };
  suggestion?: {
    original?: string | null;
    replacement?: string | null;
  } | null;
}

export function itemVisible(
  item: { status: string },
  showResolved: boolean,
): boolean {
  return showResolved || item.status !== "resolved";
}

export function sortItems<T extends ReviewItemLike>(
  items: readonly T[],
): T[] {
  return [...items].sort(
    (left, right) =>
      left.anchor.line_start - right.anchor.line_start ||
      String(left.id).localeCompare(String(right.id)),
  );
}

export function itemSnippet(item: ReviewItemLike, maxLength = 120): string {
  const candidates = [
    item.body,
    item.suggestion?.replacement,
    item.suggestion?.original,
  ];
  const chosen = candidates.find(
    (value): value is string => typeof value === "string" && value.trim() !== "",
  );
  const normalized = (chosen ?? "").replace(/\s+/g, " ").trim();
  if (normalized.length <= maxLength) {
    return normalized;
  }
  return `${normalized.slice(0, Math.max(1, maxLength - 1)).trimEnd()}…`;
}
