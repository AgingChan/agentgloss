export interface OutlineEntry {
  id: string;
  level: number;
  depth: number;
  text: string;
  line: number | null;
}

function normalizeText(value: string): string {
  return value.replace(/\s+/g, " ").trim();
}

/**
 * Builds a table of contents from the headings in a rendered document.
 * Headings without an id get a stable, collision-free anchor so the
 * sidebar can scroll to them.
 */
export function outlineFrom(root: ParentNode): OutlineEntry[] {
  const headings = Array.from(
    root.querySelectorAll<HTMLElement>("h1, h2, h3, h4, h5, h6"),
  );
  if (headings.length === 0) {
    return [];
  }
  const used = new Set<string>();
  for (const node of Array.from(root.querySelectorAll<HTMLElement>("[id]"))) {
    if (node.id) {
      used.add(node.id);
    }
  }
  let counter = 0;
  const entries: OutlineEntry[] = [];
  for (const heading of headings) {
    const level = Number(heading.tagName.slice(1)) || 1;
    const text = normalizeText(heading.textContent ?? "");
    if (!text) {
      continue;
    }
    let id = heading.id;
    if (!id) {
      do {
        counter += 1;
        id = `agloss-heading-${counter}`;
      } while (used.has(id));
      heading.id = id;
    }
    used.add(id);
    const line = Number(heading.dataset.startLine);
    entries.push({
      id,
      level,
      depth: 0,
      text,
      line: Number.isInteger(line) && line > 0 ? line : null,
    });
  }
  const minLevel = entries.reduce(
    (minimum, entry) => Math.min(minimum, entry.level),
    6,
  );
  for (const entry of entries) {
    entry.depth = Math.max(0, entry.level - minLevel);
  }
  return entries;
}
