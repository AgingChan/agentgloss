import { describe, expect, it } from "vitest";
import { itemSnippet, itemVisible, sortItems } from "../src/webview/items";

function item(
  id: string,
  line: number,
  status = "open",
  body = "",
  kind = "comment",
): any {
  return {
    id,
    kind,
    status,
    body,
    anchor: { line_start: line, line_end: line + 1 },
  };
}

describe("review item presentation", () => {
  it("sorts by line and then by id", () => {
    const sorted = sortItems([
      item("C10", 8),
      item("C2", 3),
      item("C1", 8),
      item("C3", 1),
    ]);
    expect(sorted.map((entry) => entry.id)).toEqual(["C3", "C2", "C1", "C10"]);
  });

  it("hides resolved items only while the toggle is off", () => {
    expect(itemVisible(item("C1", 1, "resolved"), false)).toBe(false);
    expect(itemVisible(item("C1", 1, "resolved"), true)).toBe(true);
    expect(itemVisible(item("C2", 1, "open"), false)).toBe(true);
    expect(itemVisible(item("C3", 1, "stale"), false)).toBe(true);
  });

  it("prefers the comment body and collapses whitespace", () => {
    expect(
      itemSnippet(item("C1", 1, "open", "  first   line\n\nsecond\tline ")),
    ).toBe("first line second line");
  });

  it("falls back to a suggested replacement", () => {
    const suggestion = item("C1", 1, "open", "", "suggestion");
    suggestion.suggestion = { original: "old", replacement: "  new\nvalue " };
    expect(itemSnippet(suggestion)).toBe("new value");
  });

  it("truncates long text with an ellipsis", () => {
    const snippet = itemSnippet(item("C1", 1, "open", "x".repeat(200)), 20);
    expect(snippet).toHaveLength(20);
    expect(snippet.endsWith("…")).toBe(true);
  });

  it("renders an empty snippet when there is no text", () => {
    expect(itemSnippet(item("C1", 1))).toBe("");
  });
});
