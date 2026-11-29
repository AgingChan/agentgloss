import { describe, expect, it } from "vitest";
import { renderMarkdown } from "../src/render";
import { outlineFrom } from "../src/webview/outline";

function mount(source: string): HTMLElement {
  document.body.innerHTML = `<main id="doc">${renderMarkdown({
    source,
    documentDir: "/tmp",
    allowedRoots: ["/tmp"],
    imageUri: () => undefined,
  })}</main>`;
  return document.getElementById("doc") as HTMLElement;
}

describe("outline", () => {
  it("collects headings with levels, relative depth, and source lines", () => {
    const root = mount(
      ["# Title", "", "intro", "", "## Setup", "", "### Details", "", "## Use", ""].join(
        "\n",
      ),
    );
    const entries = outlineFrom(root);
    expect(entries.map((entry) => entry.text)).toEqual([
      "Title",
      "Setup",
      "Details",
      "Use",
    ]);
    expect(entries.map((entry) => entry.level)).toEqual([1, 2, 3, 2]);
    expect(entries.map((entry) => entry.depth)).toEqual([0, 1, 2, 1]);
    expect(entries.map((entry) => entry.line)).toEqual([1, 5, 7, 9]);
  });

  it("anchors every heading and keeps existing ids", () => {
    const root = mount("# Title\n\n## Section\n");
    root.querySelector("h2")!.id = "custom-section";
    const entries = outlineFrom(root);
    expect(entries.map((entry) => entry.id)).toEqual([
      "agloss-heading-1",
      "custom-section",
    ]);
    expect(root.querySelector("h1")?.id).toBe("agloss-heading-1");
    root.querySelectorAll("h1, h2").forEach((heading) => {
      expect(heading.id).toBeTruthy();
      expect(document.getElementById(heading.id)).toBe(heading);
    });
  });

  it("bases depth on the shallowest heading present", () => {
    const root = mount("## First\n\n### Second\n\n#### Third\n");
    expect(outlineFrom(root).map((entry) => entry.depth)).toEqual([0, 1, 2]);
  });

  it("returns an empty outline for documents without headings", () => {
    const root = mount("just text\n");
    expect(outlineFrom(root)).toEqual([]);
  });
});
