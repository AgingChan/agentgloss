import mermaid from "mermaid";
import { itemSnippet, itemVisible, sortItems } from "./items";
import {
  findTargetElement,
  itemLineRange,
  LineRange,
  selectionLineRange,
} from "./mapping";
import { OutlineEntry, outlineFrom } from "./outline";
import {
  centeredTransform,
  fitTransform,
  ViewTransform,
  zoomAround,
} from "./zoom";

interface VsCodeApi {
  postMessage(message: unknown): void;
  getState(): unknown;
  setState(state: unknown): void;
}

declare function acquireVsCodeApi(): VsCodeApi;

const vscode = acquireVsCodeApi();
let state: any = null;
let theme: "dark" | "light" = "dark";
let sourceHtml = "";
let showResolved = false;
let pendingSelection: LineRange | null = null;
let mermaidCounter = 0;
let mermaidGeneration = 0;
let selectionTimer: number | undefined;
let toastTimer: number | undefined;
let outline: OutlineEntry[] = [];
let activeItemId: string | null = null;
let activeHeadingId: string | null = null;
let scrollFrame = 0;
let viewerTransform: ViewTransform = { scale: 1, x: 0, y: 0 };
let viewerContentWidth = 1;
let viewerContentHeight = 1;
let viewerTrigger: HTMLElement | null = null;
let viewerDrag: {
  pointerId: number;
  startX: number;
  startY: number;
  originX: number;
  originY: number;
  onBackground: boolean;
  moved: boolean;
} | null = null;

const bannerState = new Map<string, { kind: string; message: string }>();

const TOC_ICON = `<svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" focusable="false"><path fill="currentColor" d="M2 3h2.2v1.2H2zm3.8 0H14v1.2H5.8zM2 7.4h2.2v1.2H2zm3.8 0H14v1.2H5.8zM2 11.8h2.2V13H2zm3.8 0H14V13H5.8z"/></svg>`;
const COMMENT_ICON = `<svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" focusable="false"><path fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" d="M2.6 3h10.8v7.2H7.3L4.4 13v-2.8H2.6z"/></svg>`;
const SOURCE_ICON = `<svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true" focusable="false"><path fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" d="M6.5 3.5h-3v9h9V9M9 3.5h3.5V7M12.2 3.8 7.6 8.4"/></svg>`;
const EXPAND_ICON = `<svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false"><path fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" d="M9.5 3.5h3v3M13 3 9.2 6.8M6.5 12.5h-3v-3M3 13l3.8-3.8"/></svg>`;

const app = document.getElementById("app");
if (!app) {
  throw new Error("agentgloss: missing webview root");
}
app.innerHTML = `
  <div id="banners" class="banners"></div>
  <div id="summary" class="summary"></div>
  <div class="workspace">
    <aside id="toc" class="sidebar sidebar-toc" aria-label="Table of contents">
      <div class="sidebar-header">
        <span class="sidebar-title">Contents</span>
        <button class="icon-button sidebar-hide" data-toggle="toc" type="button" title="Hide contents" aria-label="Hide contents">×</button>
      </div>
      <nav id="toc-nav" class="toc-nav"></nav>
    </aside>
    <main id="doc" class="doc" role="document"></main>
    <aside id="comments" class="sidebar sidebar-comments" aria-label="Comments and suggestions">
      <div class="sidebar-header">
        <span class="sidebar-title">Comments</span>
        <span id="comments-count" class="sidebar-count"></span>
        <button class="icon-button sidebar-hide" data-toggle="comments" type="button" title="Hide comments" aria-label="Hide comments">×</button>
      </div>
      <div id="comment-list" class="comment-list"></div>
    </aside>
  </div>
  <div id="toolbar" class="selection-toolbar hidden">
    <span id="toolbar-range" class="toolbar-range"></span>
    <button data-toolbar="comment">Comment</button>
    <button data-toolbar="suggest">Suggest edit</button>
  </div>
  <div id="composer" class="composer hidden"></div>
  <div id="diagram-viewer" class="diagram-viewer hidden" role="dialog" aria-modal="true" aria-labelledby="diagram-title">
    <header class="diagram-header">
      <span id="diagram-title" class="diagram-title">Diagram</span>
      <span class="diagram-hint">Scroll to zoom · Drag to pan</span>
      <div class="diagram-actions">
        <button type="button" data-zoom="out" title="Zoom out" aria-label="Zoom out">−</button>
        <span id="diagram-zoom" class="diagram-zoom">100%</span>
        <button type="button" data-zoom="in" title="Zoom in" aria-label="Zoom in">+</button>
        <button type="button" data-zoom="fit" title="Fit diagram to window (0)">Fit</button>
        <button type="button" data-zoom="reset" title="Actual size (1:1)">1:1</button>
        <button type="button" data-zoom="close" title="Close (Esc)" aria-label="Close diagram viewer">×</button>
      </div>
    </header>
    <div id="diagram-canvas" class="diagram-canvas">
      <div id="diagram-stage" class="diagram-stage"></div>
    </div>
  </div>
  <div id="toast" class="toast hidden"></div>
`;

const bannersEl = document.getElementById("banners") as HTMLElement;
const summaryEl = document.getElementById("summary") as HTMLElement;
const tocEl = document.getElementById("toc") as HTMLElement;
const tocNavEl = document.getElementById("toc-nav") as HTMLElement;
const docEl = document.getElementById("doc") as HTMLElement;
const commentsEl = document.getElementById("comments") as HTMLElement;
const commentsCountEl = document.getElementById(
  "comments-count",
) as HTMLElement;
const commentListEl = document.getElementById("comment-list") as HTMLElement;
const toolbarEl = document.getElementById("toolbar") as HTMLElement;
const toolbarRangeEl = document.getElementById("toolbar-range") as HTMLElement;
const composerEl = document.getElementById("composer") as HTMLElement;
const toastEl = document.getElementById("toast") as HTMLElement;
const viewerEl = document.getElementById("diagram-viewer") as HTMLElement;
const viewerCanvas = document.getElementById("diagram-canvas") as HTMLElement;
const viewerStage = document.getElementById("diagram-stage") as HTMLElement;
const viewerZoomEl = document.getElementById(
  "diagram-zoom",
) as HTMLElement;

interface UiState {
  tocVisible: boolean;
  commentsVisible: boolean;
}

function readUiState(): UiState | null {
  const saved = vscode.getState();
  if (!saved || typeof saved !== "object") {
    return null;
  }
  const ui = (saved as { ui?: unknown }).ui;
  if (!ui || typeof ui !== "object") {
    return null;
  }
  const candidate = ui as { tocVisible?: unknown; commentsVisible?: unknown };
  return {
    tocVisible: candidate.tocVisible !== false,
    commentsVisible: candidate.commentsVisible !== false,
  };
}

const savedUi = readUiState();
const roomy = window.matchMedia("(min-width: 1181px)").matches;
let tocVisible = savedUi?.tocVisible ?? roomy;
let commentsVisible = savedUi?.commentsVisible ?? roomy;

app.addEventListener("click", (event) => {
  const toggle = (event.target as Element).closest<HTMLElement>(
    "[data-toggle]",
  );
  if (!toggle) {
    return;
  }
  event.preventDefault();
  if (toggle.dataset.toggle === "toc") {
    tocVisible = !tocVisible;
  } else if (toggle.dataset.toggle === "comments") {
    commentsVisible = !commentsVisible;
  }
  applySidebarVisibility();
});

tocNavEl.addEventListener("click", (event) => {
  const link = (event.target as Element).closest<HTMLElement>("[data-target]");
  const id = link?.dataset.target;
  if (!id) {
    return;
  }
  event.preventDefault();
  const heading = document.getElementById(id);
  if (heading) {
    revealElement(heading);
  }
});

commentListEl.addEventListener("click", (event) => {
  const target = event.target as Element;
  const reveal = target.closest<HTMLElement>("[data-reveal-line]");
  if (reveal) {
    event.preventDefault();
    const line = Number(reveal.dataset.revealLine);
    if (Number.isInteger(line) && line > 0) {
      vscode.postMessage({ type: "revealLine", line });
    }
    return;
  }
  const card = target.closest<HTMLElement>("[data-comment-id]");
  if (card?.dataset.commentId) {
    focusItem(card.dataset.commentId);
  }
});

window.addEventListener("scroll", scheduleScrollUpdate, { passive: true });
window.addEventListener("resize", scheduleScrollUpdate, { passive: true });
if (typeof ResizeObserver !== "undefined") {
  new ResizeObserver(() => updateLayoutMetrics()).observe(summaryEl);
}

function applySidebarVisibility(): void {
  const root = app as HTMLElement;
  root.classList.toggle("hide-toc", !tocVisible);
  root.classList.toggle("hide-comments", !commentsVisible);
  for (const toggle of Array.from(
    root.querySelectorAll<HTMLElement>("[data-toggle]"),
  )) {
    if (!toggle.closest(".summary")) {
      continue;
    }
    const visible =
      toggle.dataset.toggle === "toc" ? tocVisible : commentsVisible;
    toggle.classList.toggle("is-active", visible);
    toggle.setAttribute("aria-pressed", String(visible));
  }
  vscode.setState({ ui: { tocVisible, commentsVisible } });
  updateLayoutMetrics();
  scheduleScrollUpdate();
}

function updateLayoutMetrics(): void {
  const height = summaryEl.offsetHeight;
  document.documentElement.style.setProperty(
    "--summary-height",
    `${height}px`,
  );
}

function scheduleScrollUpdate(): void {
  if (scrollFrame) {
    return;
  }
  scrollFrame = window.requestAnimationFrame(() => {
    scrollFrame = 0;
    updateLayoutMetrics();
    updateActiveHeading();
  });
}

function updateActiveHeading(): void {
  if (outline.length === 0) {
    return;
  }
  const offset = summaryEl.offsetHeight + 32;
  let current = outline[0].id;
  for (const entry of outline) {
    const heading = document.getElementById(entry.id);
    if (!heading) {
      continue;
    }
    if (heading.getBoundingClientRect().top <= offset) {
      current = entry.id;
    } else {
      break;
    }
  }
  const nearBottom =
    window.innerHeight + window.scrollY >=
    document.documentElement.scrollHeight - 4;
  if (nearBottom) {
    current = outline[outline.length - 1].id;
  }
  if (current === activeHeadingId) {
    return;
  }
  activeHeadingId = current;
  for (const link of Array.from(
    tocNavEl.querySelectorAll<HTMLElement>("[data-target]"),
  )) {
    const active = link.dataset.target === current;
    link.classList.toggle("active", active);
    if (active) {
      keepTocLinkVisible(link);
    }
  }
}

function keepTocLinkVisible(link: HTMLElement): void {
  const scroller = tocEl.getBoundingClientRect();
  const rect = link.getBoundingClientRect();
  const headerHeight = 34;
  if (rect.top < scroller.top + headerHeight) {
    tocEl.scrollTop += rect.top - scroller.top - headerHeight - 2;
  } else if (rect.bottom > scroller.bottom) {
    tocEl.scrollTop += rect.bottom - scroller.bottom + 6;
  }
}

function revealElement(element: HTMLElement): void {
  element.scrollIntoView({ behavior: "smooth", block: "start" });
  element.classList.remove("target-flash");
  void element.offsetWidth;
  element.classList.add("target-flash");
  window.setTimeout(() => element.classList.remove("target-flash"), 1800);
}

function findThread(id: string): HTMLElement | null {
  return (
    Array.from(docEl.querySelectorAll<HTMLElement>(".thread")).find(
      (thread) => thread.dataset.id === id,
    ) ?? null
  );
}

function setActiveItem(id: string | null): void {
  activeItemId = id;
  docEl
    .querySelectorAll<HTMLElement>(".thread-active")
    .forEach((thread) => thread.classList.remove("thread-active"));
  if (id) {
    findThread(id)?.classList.add("thread-active");
  }
  commentListEl
    .querySelectorAll<HTMLElement>("[data-comment-id]")
    .forEach((card) => {
      card.classList.toggle("is-active", card.dataset.commentId === id);
    });
  if (id) {
    const active = Array.from(
      commentListEl.querySelectorAll<HTMLElement>("[data-comment-id]"),
    ).find((card) => card.dataset.commentId === id);
    if (active) {
      keepCommentVisible(active);
    }
  }
}

function keepCommentVisible(card: HTMLElement): void {
  const scroller = commentsEl.getBoundingClientRect();
  const rect = card.getBoundingClientRect();
  const headerHeight = 34;
  if (rect.top < scroller.top + headerHeight) {
    commentsEl.scrollTop += rect.top - scroller.top - headerHeight - 2;
  } else if (rect.bottom > scroller.bottom) {
    commentsEl.scrollTop += rect.bottom - scroller.bottom + 6;
  }
}

function focusItem(id: string): void {
  const item = findItem(id);
  if (!item) {
    return;
  }
  if (item.status === "resolved" && !showResolved) {
    setShowResolved(true);
  }
  setActiveItem(id);
  const thread = findThread(id);
  if (thread) {
    revealElement(thread);
    return;
  }
  const target = findTargetElement(docEl, itemLineRange(item));
  if (target) {
    revealElement(target);
  }
}

function setShowResolved(value: boolean): void {
  showResolved = value;
  const checkbox = summaryEl.querySelector<HTMLInputElement>(
    ".resolved-toggle input",
  );
  if (checkbox) {
    checkbox.checked = value;
  }
  renderThreads();
  renderCommentList();
}

/* Mermaid viewer -------------------------------------------------------- */

function applyViewerTransform(): void {
  viewerStage.style.transform = `translate(${viewerTransform.x}px, ${viewerTransform.y}px) scale(${viewerTransform.scale})`;
  viewerZoomEl.textContent = `${Math.round(viewerTransform.scale * 100)}%`;
}

function setViewerTransform(transform: ViewTransform): void {
  viewerTransform = transform;
  applyViewerTransform();
}

function fitViewer(): void {
  setViewerTransform(
    fitTransform(
      viewerCanvas.clientWidth,
      viewerCanvas.clientHeight,
      viewerContentWidth,
      viewerContentHeight,
    ),
  );
}

function resetViewer(): void {
  setViewerTransform(
    centeredTransform(
      viewerCanvas.clientWidth,
      viewerCanvas.clientHeight,
      viewerContentWidth,
      viewerContentHeight,
      1,
    ),
  );
}

function zoomViewer(factor: number, anchorX?: number, anchorY?: number): void {
  const x = anchorX ?? viewerCanvas.clientWidth / 2;
  const y = anchorY ?? viewerCanvas.clientHeight / 2;
  setViewerTransform(
    zoomAround(viewerTransform, viewerTransform.scale * factor, x, y),
  );
}

function openDiagramViewer(
  block: HTMLElement | null,
  trigger: HTMLElement | null = null,
): void {
  const svg = block?.querySelector<SVGSVGElement>("svg");
  if (!svg) {
    return;
  }
  const viewBox = svg.viewBox?.baseVal;
  const rect = svg.getBoundingClientRect();
  viewerContentWidth = Math.max(
    1,
    viewBox && viewBox.width > 0 ? viewBox.width : rect.width,
  );
  viewerContentHeight = Math.max(
    1,
    viewBox && viewBox.height > 0 ? viewBox.height : rect.height,
  );
  const clone = svg.cloneNode(true) as SVGSVGElement;
  clone.style.maxWidth = "none";
  clone.style.width = `${viewerContentWidth}px`;
  clone.style.height = `${viewerContentHeight}px`;
  viewerStage.replaceChildren(clone);
  viewerTrigger = trigger;
  viewerEl.classList.remove("hidden");
  document.body.classList.add("viewer-open");
  fitViewer();
  viewerEl.querySelector<HTMLButtonElement>("[data-zoom='close']")?.focus();
}

function closeDiagramViewer(restoreFocus = true): void {
  if (viewerEl.classList.contains("hidden")) {
    return;
  }
  viewerEl.classList.add("hidden");
  document.body.classList.remove("viewer-open");
  viewerStage.replaceChildren();
  viewerDrag = null;
  viewerCanvas.classList.remove("dragging");
  if (restoreFocus && viewerTrigger?.isConnected) {
    viewerTrigger.focus();
  }
  viewerTrigger = null;
}

function trapViewerFocus(event: KeyboardEvent): void {
  const focusable = Array.from(
    viewerEl.querySelectorAll<HTMLButtonElement>("button:not([disabled])"),
  );
  if (focusable.length === 0) {
    return;
  }
  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  const active = document.activeElement;
  const outside = !active || !viewerEl.contains(active);
  if (event.shiftKey ? active === first || outside : active === last || outside) {
    event.preventDefault();
    (event.shiftKey ? last : first).focus();
  }
}

viewerEl.addEventListener("click", (event) => {
  const button = (event.target as Element).closest<HTMLButtonElement>(
    "[data-zoom]",
  );
  if (!button) {
    return;
  }
  event.preventDefault();
  switch (button.dataset.zoom) {
    case "in":
      zoomViewer(1.25);
      break;
    case "out":
      zoomViewer(1 / 1.25);
      break;
    case "fit":
      fitViewer();
      break;
    case "reset":
      resetViewer();
      break;
    case "close":
      closeDiagramViewer();
      break;
  }
});

viewerCanvas.addEventListener(
  "wheel",
  (event) => {
    if (viewerEl.classList.contains("hidden")) {
      return;
    }
    event.preventDefault();
    const rect = viewerCanvas.getBoundingClientRect();
    const factor = Math.exp(-event.deltaY * 0.0015);
    zoomViewer(factor, event.clientX - rect.left, event.clientY - rect.top);
  },
  { passive: false },
);

viewerCanvas.addEventListener("pointerdown", (event) => {
  if (event.button !== 0 || (event.target as Element).closest("button")) {
    return;
  }
  viewerCanvas.setPointerCapture(event.pointerId);
  viewerDrag = {
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    originX: viewerTransform.x,
    originY: viewerTransform.y,
    onBackground: event.target === viewerCanvas || event.target === viewerStage,
    moved: false,
  };
  viewerCanvas.classList.add("dragging");
});

viewerCanvas.addEventListener("pointermove", (event) => {
  if (!viewerDrag || event.pointerId !== viewerDrag.pointerId) {
    return;
  }
  const dx = event.clientX - viewerDrag.startX;
  const dy = event.clientY - viewerDrag.startY;
  if (Math.abs(dx) + Math.abs(dy) > 3) {
    viewerDrag.moved = true;
  }
  setViewerTransform({
    ...viewerTransform,
    x: viewerDrag.originX + dx,
    y: viewerDrag.originY + dy,
  });
});

function endViewerDrag(event: PointerEvent): void {
  if (!viewerDrag || event.pointerId !== viewerDrag.pointerId) {
    return;
  }
  const clickedBackground = !viewerDrag.moved && viewerDrag.onBackground;
  viewerDrag = null;
  viewerCanvas.classList.remove("dragging");
  if (viewerCanvas.hasPointerCapture(event.pointerId)) {
    viewerCanvas.releasePointerCapture(event.pointerId);
  }
  if (clickedBackground) {
    closeDiagramViewer();
  }
}

viewerCanvas.addEventListener("pointerup", endViewerDrag);
viewerCanvas.addEventListener("pointercancel", endViewerDrag);

window.addEventListener("keydown", (event) => {
  if (viewerEl.classList.contains("hidden")) {
    return;
  }
  if (event.key === "Escape") {
    event.preventDefault();
    closeDiagramViewer();
    return;
  }
  if (event.key === "Tab") {
    trapViewerFocus(event);
    return;
  }
  if (event.metaKey || event.ctrlKey || event.altKey) {
    return;
  }
  if (event.key === "+" || event.key === "=") {
    event.preventDefault();
    zoomViewer(1.25);
  } else if (event.key === "-" || event.key === "_") {
    event.preventDefault();
    zoomViewer(1 / 1.25);
  } else if (event.key === "0") {
    event.preventDefault();
    fitViewer();
  }
});

function diagramExpandButton(): HTMLButtonElement {
  const expand = document.createElement("button");
  expand.type = "button";
  expand.className = "mermaid-expand";
  expand.title = "Open diagram viewer";
  expand.setAttribute("aria-label", "Open diagram viewer");
  expand.innerHTML = EXPAND_ICON;
  return expand;
}

toolbarEl.addEventListener("mousedown", (event) => event.preventDefault());
toolbarEl.addEventListener("click", (event) => {
  const button = (event.target as Element).closest<HTMLButtonElement>(
    "button[data-toolbar]",
  );
  if (!button || !pendingSelection) {
    return;
  }
  if (button.dataset.toolbar === "comment") {
    openComposerForSelection("comment");
  } else if (button.dataset.toolbar === "suggest") {
    openComposerForSelection("suggestion");
  }
});

docEl.addEventListener("click", (event) => {
  const target = event.target as Element;
  const expand = target.closest<HTMLElement>(".mermaid-expand");
  if (expand) {
    event.preventDefault();
    openDiagramViewer(expand.closest<HTMLElement>(".mermaid-block"), expand);
    return;
  }
  const diagram = target.closest<SVGElement>(".mermaid-block.rendered svg");
  if (diagram) {
    event.preventDefault();
    const block = diagram.closest<HTMLElement>(".mermaid-block");
    openDiagramViewer(
      block,
      block?.querySelector<HTMLElement>(".mermaid-expand") ?? null,
    );
    return;
  }
  const thread = target.closest<HTMLElement>(".thread");
  if (thread?.dataset.id) {
    setActiveItem(thread.dataset.id);
  }
  const button = target.closest<HTMLButtonElement>("button[data-action]");
  if (button) {
    event.preventDefault();
    handleThreadAction(button);
    return;
  }
  const link = target.closest<HTMLAnchorElement>("a[href]");
  if (link) {
    event.preventDefault();
    const href = link.getAttribute("href") ?? "";
    if (href.startsWith("#")) {
      const id = decodeURIComponent(href.slice(1));
      document.getElementById(id)?.scrollIntoView({
        behavior: "smooth",
        block: "center",
      });
      return;
    }
    if (link.dataset.blocked === "true") {
      showToast("Blocked unsafe link", "warn");
      return;
    }
    vscode.postMessage({ type: "openLink", href });
  }
});

window.addEventListener("message", (event: MessageEvent) => {
  const message = event.data as any;
  if (!message || typeof message !== "object") {
    return;
  }
  switch (message.type) {
    case "render":
      state = message.state;
      theme = message.theme === "light" ? "light" : "dark";
      sourceHtml = String(message.html ?? "");
      draw();
      break;
    case "state":
      state = message.state;
      if (message.theme === "light" || message.theme === "dark") {
        theme = message.theme;
      }
      drawState();
      break;
    case "theme":
      theme = message.theme === "light" ? "light" : "dark";
      closeDiagramViewer(false);
      void renderMermaid();
      break;
    case "banner":
      setBanner(
        String(message.key ?? "banner"),
        String(message.kind ?? "warn"),
        message.message == null ? null : String(message.message),
      );
      break;
    case "toast":
      showToast(String(message.message ?? ""), String(message.kind ?? "info"));
      break;
  }
});

vscode.postMessage({ type: "ready" });

document.addEventListener("selectionchange", () => {
  window.clearTimeout(selectionTimer);
  selectionTimer = window.setTimeout(updateToolbar, 120);
});
document.addEventListener("mouseup", updateToolbar);
composerEl.addEventListener("mousedown", (event) => {
  if (event.target === composerEl) {
    closeComposer();
  }
});

function draw(): void {
  closeDiagramViewer(false);
  closeComposer();
  hideToolbar();
  docEl.innerHTML = sourceHtml;
  activeItemId = null;
  activeHeadingId = null;
  outline = outlineFrom(docEl);
  renderOutline();
  drawState();
  void renderMermaid();
}

function drawState(): void {
  if (!state) {
    return;
  }
  renderSummary();
  updateDerivedBanners();
  renderThreads();
  renderCommentList();
  window.requestAnimationFrame(() => {
    updateLayoutMetrics();
    updateActiveHeading();
  });
}

function renderOutline(): void {
  tocNavEl.replaceChildren();
  if (outline.length === 0) {
    const empty = el("p", "sidebar-empty");
    empty.textContent = "No headings in this document.";
    tocNavEl.append(empty);
    return;
  }
  for (const entry of outline) {
    const link = document.createElement("a");
    link.className = `toc-entry toc-depth-${Math.min(entry.depth, 5)}`;
    link.href = `#${entry.id}`;
    link.dataset.target = entry.id;
    link.title = entry.line ? `Line ${entry.line}: ${entry.text}` : entry.text;
    const label = el("span", "toc-label");
    label.textContent = entry.text;
    link.append(label);
    if (entry.line) {
      const line = el("span", "toc-line");
      line.textContent = String(entry.line);
      link.append(line);
    }
    tocNavEl.append(link);
  }
}

function renderCommentList(): void {
  commentListEl.replaceChildren();
  const items: any[] = Array.isArray(state?.review?.items)
    ? state.review.items
    : [];
  const counts = state?.counts ?? {
    open: 0,
    stale: 0,
    resolved: 0,
    total: 0,
  };
  const summaryParts = [`${counts.open} open`];
  if (counts.stale > 0) {
    summaryParts.push(`${counts.stale} stale`);
  }
  if (showResolved) {
    summaryParts.push(`${counts.resolved} resolved`);
  }
  commentsCountEl.textContent = summaryParts.join(" · ");

  const visible = sortItems(items).filter((item) =>
    itemVisible(item, showResolved),
  );
  if (visible.length === 0) {
    const empty = el("p", "sidebar-empty");
    empty.textContent =
      counts.total === 0
        ? "No comments or suggestions yet."
        : "No items to show.";
    commentListEl.append(empty);
    const hint = el("p", "sidebar-hint");
    hint.textContent =
      counts.total === 0
        ? "Select text in the preview to add one."
        : "Turn on Show resolved to see resolved items.";
    commentListEl.append(hint);
    return;
  }
  for (const item of visible) {
    const range = itemLineRange(item);
    const row = el("div", "comment-row");
    const card = document.createElement("button");
    card.type = "button";
    card.className = `comment-card status-${safeClass(String(item.status))}`;
    card.dataset.commentId = String(item.id);
    card.classList.toggle("is-active", activeItemId === String(item.id));
    card.title = `Go to ${item.id} in the preview`;

    const top = el("span", "comment-top");
    const glyph = el("span", "comment-glyph");
    glyph.textContent = item.kind === "suggestion" ? "✎" : "●";
    const id = el("span", "comment-id");
    id.textContent = String(item.id);
    const status = el(
      "span",
      `comment-status ${safeClass(String(item.status))}`,
    );
    status.textContent = String(item.status);
    const lines = el("span", "comment-lines");
    lines.textContent = `L${range.start_line}${
      range.end_line > range.start_line ? `–${range.end_line}` : ""
    }`;
    top.append(glyph, id, status, lines);

    const snippet = el("span", "comment-snippet");
    snippet.textContent =
      itemSnippet(item) ||
      (item.kind === "suggestion" ? "(suggested edit)" : "(no text)");
    card.append(top, snippet);

    const reveal = document.createElement("button");
    reveal.type = "button";
    reveal.className = "comment-source";
    reveal.title = `Reveal line ${range.start_line} in the Markdown editor`;
    reveal.setAttribute(
      "aria-label",
      `Reveal line ${range.start_line} in the Markdown editor`,
    );
    reveal.dataset.revealLine = String(range.start_line);
    reveal.innerHTML = SOURCE_ICON;

    row.append(card, reveal);
    commentListEl.append(row);
  }
}

function renderSummary(): void {
  summaryEl.replaceChildren();
  const review = state.review;
  const counts = state.counts ?? {
    open: 0,
    stale: 0,
    resolved: 0,
    total: 0,
  };

  const main = el("div", "summary-main");
  const status = el("span", `status status-${safeClass(String(state.status))}`);
  status.textContent = String(state.status ?? "pending");
  const round = el("span", "summary-meta");
  round.textContent = `Round ${review?.round ?? 1}`;
  const countsEl = el("span", "summary-meta");
  countsEl.textContent = `${counts.open} open · ${counts.stale} stale · ${counts.resolved} resolved`;
  main.append(status, round, countsEl);
  if (review?.last_signoff) {
    const signoff = el("span", "summary-meta");
    signoff.textContent = `Last signoff: ${review.last_signoff}`;
    main.append(signoff);
  }

  const actions = el("div", "summary-actions");
  const icons = el("div", "summary-icons");
  icons.append(
    sidebarToggle("toc", "Table of contents", TOC_ICON, tocVisible),
    sidebarToggle(
      "comments",
      "Comments and suggestions",
      COMMENT_ICON,
      commentsVisible,
    ),
  );
  const toggle = el("label", "resolved-toggle");
  const checkbox = document.createElement("input");
  checkbox.type = "checkbox";
  checkbox.checked = showResolved;
  checkbox.addEventListener("change", () => {
    setShowResolved(checkbox.checked);
  });
  toggle.append(checkbox, document.createTextNode(" Show resolved"));
  const sync = button("Sync", "sync");
  sync.addEventListener("click", () => vscode.postMessage({ type: "sync" }));
  const signoff = button("Sign off", "signoff");
  signoff.addEventListener("click", () =>
    vscode.postMessage({ type: "signoff" }),
  );
  actions.append(icons, toggle, sync, signoff);

  summaryEl.append(main, actions);
  applySidebarVisibility();
}

function sidebarToggle(
  kind: "toc" | "comments",
  label: string,
  icon: string,
  active: boolean,
): HTMLButtonElement {
  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "icon-button summary-icon";
  toggle.dataset.toggle = kind;
  toggle.title = label;
  toggle.setAttribute("aria-label", label);
  toggle.setAttribute("aria-pressed", String(active));
  toggle.classList.toggle("is-active", active);
  toggle.innerHTML = icon;
  return toggle;
}

function updateDerivedBanners(): void {
  if (state?.doc_changed) {
    setBanner(
      "changed",
      "warn",
      "The document changed on disk. Run Sync to re-anchor items.",
    );
  } else {
    setBanner("changed", "warn", null);
  }
  if (state?.status === "invalidated") {
    setBanner(
      "invalidated",
      "warn",
      "The previous approval no longer matches this document.",
    );
  } else {
    setBanner("invalidated", "warn", null);
  }
}

function setBanner(
  key: string,
  kind: string,
  message: string | null,
): void {
  if (message == null || message === "") {
    bannerState.delete(key);
  } else {
    bannerState.set(key, { kind, message });
  }
  renderBanners();
}

function renderBanners(): void {
  bannersEl.replaceChildren();
  for (const { kind, message } of bannerState.values()) {
    const banner = el("div", `banner banner-${safeClass(kind)}`);
    banner.textContent = message;
    bannersEl.append(banner);
  }
}

function renderThreads(): void {
  docEl
    .querySelectorAll(".thread, .stale-section, .detached-note")
    .forEach((node) => node.remove());
  const items: any[] = Array.isArray(state?.review?.items)
    ? state.review.items
    : [];
  const staleItems: any[] = [];
  const insertAfter = new Map<HTMLElement, HTMLElement>();
  for (const item of sortItems(items)) {
    if (!itemVisible(item, showResolved)) {
      continue;
    }
    const range = itemLineRange(item);
    if (item.status === "stale") {
      staleItems.push(item);
      continue;
    }
    const target = findTargetElement(docEl, range);
    const thread = buildThread(item, range, false);
    if (target) {
      if (target.tagName === "LI") {
        target.append(thread);
        insertAfter.set(target, thread);
      } else {
        const previous = insertAfter.get(target) ?? target;
        previous.insertAdjacentElement("afterend", thread);
        insertAfter.set(target, thread);
      }
    } else {
      const note = el("div", "detached-note");
      note.textContent = `${item.id} is attached to lines ${range.start_line}-${range.end_line} (no rendered block found).`;
      thread.prepend(note);
      docEl.append(thread);
    }
  }
  if (staleItems.length > 0) {
    const section = el("section", "stale-section");
    const heading = el("h3", "stale-heading");
    heading.textContent = `Stale items (${staleItems.length})`;
    section.append(heading);
    const help = el("p", "stale-help");
    help.textContent =
      "These items could not be re-anchored. Select the intended block, then choose Reattach.";
    section.append(help);
    for (const item of staleItems) {
      section.append(buildThread(item, itemLineRange(item), true));
    }
    docEl.append(section);
  }
  if (activeItemId && !findItem(activeItemId)) {
    activeItemId = null;
  }
  setActiveItem(activeItemId);
}

function buildThread(
  item: any,
  range: LineRange,
  stale: boolean,
): HTMLElement {
  const thread = el(
    "div",
    `thread thread-${safeClass(item.status)}${stale ? " stale-card" : ""}`,
  );
  thread.dataset.id = String(item.id);

  const header = el("div", "thread-header");
  const kind = el("span", "thread-kind");
  kind.textContent = item.kind === "suggestion" ? "✎ suggestion" : "● comment";
  const id = el("span", "thread-id");
  id.textContent = String(item.id);
  const status = el("span", `thread-status ${safeClass(item.status)}`);
  status.textContent = String(item.status);
  const lines = el("span", "thread-lines");
  lines.textContent = `Lines ${range.start_line}-${range.end_line}`;
  header.append(kind, id, status, lines);
  thread.append(header);

  if (item.kind === "suggestion" && item.suggestion) {
    const diff = el("div", "thread-suggestion");
    const original = el("pre", "suggestion-original");
    original.textContent = String(item.suggestion.original ?? "");
    const replacement = el("pre", "suggestion-replacement");
    replacement.textContent = String(item.suggestion.replacement ?? "");
    diff.append(
      el("span", "suggestion-label"),
      original,
      el("span", "suggestion-label"),
      replacement,
    );
    const labels = diff.querySelectorAll(".suggestion-label");
    if (labels[0]) {
      labels[0].textContent = "Original";
    }
    if (labels[1]) {
      labels[1].textContent = "Replacement";
    }
    thread.append(diff);
  }

  if (item.body) {
    const body = el("div", "thread-body");
    body.textContent = String(item.body);
    thread.append(body);
  }

  const actions = el("div", "thread-actions");
  if (stale) {
    actions.append(
      actionButton("reattach", "Reattach"),
      actionButton("edit", "Edit"),
      actionButton("delete", "Delete"),
    );
  } else if (item.status === "open") {
    actions.append(
      actionButton("resolve", "Resolve"),
      actionButton("edit", "Edit"),
      actionButton("delete", "Delete"),
    );
  } else {
    actions.append(
      actionButton("reopen", "Reopen"),
      actionButton("edit", "Edit"),
      actionButton("delete", "Delete"),
    );
  }
  thread.append(actions);
  return thread;
}

function actionButton(action: string, label: string): HTMLButtonElement {
  const element = button(label, action);
  element.dataset.action = action;
  return element;
}

function handleThreadAction(button: HTMLButtonElement): void {
  const thread = button.closest<HTMLElement>(".thread");
  const id = thread?.dataset.id;
  const action = button.dataset.action;
  if (!id || !action) {
    return;
  }
  const item = findItem(id);
  switch (action) {
    case "resolve":
      sendApply({ op: "resolve", id });
      break;
    case "reopen":
      sendApply({ op: "unresolve", id });
      break;
    case "delete":
      openComposer({
        title: `Delete ${id}?`,
        submitLabel: "Delete",
        fields: [],
        onSubmit: () => {
          sendApply({ op: "delete", id });
          return true;
        },
      });
      break;
    case "edit":
      if (item) {
        openEditor(item);
      }
      break;
    case "reattach":
      if (!pendingSelection) {
        showToast("Select the intended block first, then choose Reattach.", "warn");
        return;
      }
      sendApply({
        op: "reattach",
        id,
        selection: pendingSelection,
      });
      break;
  }
}

function findItem(id: string): any {
  return (state?.review?.items ?? []).find((item: any) => item.id === id);
}

function sendApply(partial: Record<string, unknown>): void {
  closeComposer();
  vscode.postMessage({
    type: "apply",
    request: { ...partial, include_source: false },
  });
}

function updateToolbar(): void {
  const selection = window.getSelection();
  if (!selection || selection.rangeCount === 0 || selection.isCollapsed) {
    hideToolbar();
    return;
  }
  if (!docEl.contains(selection.anchorNode) && !docEl.contains(selection.focusNode)) {
    hideToolbar();
    return;
  }
  const range = selection.getRangeAt(0);
  const lines = selectionLineRange(docEl, range);
  if (!lines) {
    hideToolbar();
    return;
  }
  pendingSelection = lines;
  toolbarRangeEl.textContent = `Lines ${lines.start_line}-${lines.end_line}`;
  const rect = range.getBoundingClientRect();
  const left = Math.min(
    Math.max(rect.left + rect.width / 2, 120),
    window.innerWidth - 120,
  );
  const top = Math.max(rect.top - 44, 8);
  toolbarEl.style.left = `${left}px`;
  toolbarEl.style.top = `${top}px`;
  toolbarEl.classList.remove("hidden");
}

function hideToolbar(): void {
  toolbarEl.classList.add("hidden");
  pendingSelection = null;
}

function openComposerForSelection(kind: "comment" | "suggestion"): void {
  if (!pendingSelection) {
    return;
  }
  const selection = pendingSelection;
  if (kind === "comment") {
    openComposer({
      title: `Comment on lines ${selection.start_line}-${selection.end_line}`,
      submitLabel: "Add comment",
      fields: [{ key: "body", label: "Comment", value: "", multiline: true }],
      onSubmit: (values) => {
        if (!values.body.trim()) {
          showToast("Comment cannot be empty.", "warn");
          return false;
        }
        sendApply({ op: "comment", selection, body: values.body });
        return true;
      },
    });
  } else {
    openComposer({
      title: `Suggest an edit for lines ${selection.start_line}-${selection.end_line}`,
      submitLabel: "Add suggestion",
      fields: [
        {
          key: "replacement",
          label: "Replacement",
          value: sourceForLines(selection),
          multiline: true,
        },
        {
          key: "body",
          label: "Note (optional)",
          value: "",
          multiline: true,
        },
      ],
      onSubmit: (values) => {
        if (!values.replacement.trim()) {
          showToast("Replacement cannot be empty.", "warn");
          return false;
        }
        sendApply({
          op: "suggestion",
          selection,
          body: values.body,
          replacement: values.replacement,
        });
        return true;
      },
    });
  }
}

function openEditor(item: any): void {
  const range = itemLineRange(item);
  if (item.kind === "comment") {
    openComposer({
      title: `Edit ${item.id}`,
      submitLabel: "Save",
      fields: [
        {
          key: "body",
          label: "Comment",
          value: String(item.body ?? ""),
          multiline: true,
        },
      ],
      onSubmit: (values) => {
        if (!values.body.trim()) {
          showToast("Comment cannot be empty.", "warn");
          return false;
        }
        sendApply({ op: "edit", id: item.id, body: values.body });
        return true;
      },
    });
  } else {
    openComposer({
      title: `Edit ${item.id} (lines ${range.start_line}-${range.end_line})`,
      submitLabel: "Save",
      fields: [
        {
          key: "replacement",
          label: "Replacement",
          value: String(item.suggestion?.replacement ?? ""),
          multiline: true,
        },
        {
          key: "body",
          label: "Note (optional)",
          value: String(item.body ?? ""),
          multiline: true,
        },
      ],
      onSubmit: (values) => {
        if (!values.replacement.trim()) {
          showToast("Replacement cannot be empty.", "warn");
          return false;
        }
        sendApply({
          op: "edit",
          id: item.id,
          body: values.body,
          replacement: values.replacement,
        });
        return true;
      },
    });
  }
}

interface ComposerField {
  key: string;
  label: string;
  value: string;
  multiline: boolean;
}

function openComposer(options: {
  title: string;
  submitLabel: string;
  fields: ComposerField[];
  onSubmit: (values: Record<string, string>) => boolean;
}): void {
  composerEl.replaceChildren();
  const card = el("div", "composer-card");
  const heading = el("h2", "composer-title");
  heading.textContent = options.title;
  card.append(heading);

  const inputs = new Map<string, HTMLTextAreaElement | HTMLInputElement>();
  for (const field of options.fields) {
    const label = el("label", "composer-field");
    const caption = el("span", "composer-label");
    caption.textContent = field.label;
    let input: HTMLTextAreaElement | HTMLInputElement;
    if (field.multiline) {
      const textarea = document.createElement("textarea");
      textarea.rows = field.key === "replacement" ? 6 : 4;
      textarea.value = field.value;
      input = textarea;
    } else {
      const text = document.createElement("input");
      text.type = "text";
      text.value = field.value;
      input = text;
    }
    input.spellcheck = true;
    label.append(caption, input);
    card.append(label);
    inputs.set(field.key, input);
  }

  const actions = el("div", "composer-actions");
  const cancel = button("Cancel", "cancel");
  cancel.addEventListener("click", () => closeComposer());
  const submit = button(options.submitLabel, "primary");
  submit.addEventListener("click", () => {
    const values: Record<string, string> = {};
    for (const [key, input] of inputs) {
      values[key] = input.value;
    }
    if (options.onSubmit(values)) {
      closeComposer();
    }
  });
  actions.append(cancel, submit);
  card.append(actions);
  composerEl.append(card);
  composerEl.classList.remove("hidden");
  const first = inputs.values().next().value;
  first?.focus();
}

function closeComposer(): void {
  composerEl.classList.add("hidden");
  composerEl.replaceChildren();
}

function sourceForLines(range: LineRange): string {
  const lines = String(state?.source ?? "").split("\n");
  return lines
    .slice(range.start_line - 1, range.end_line)
    .map((line) => line.replace(/\r$/, ""))
    .join("\n");
}

async function renderMermaid(): Promise<void> {
  const generation = ++mermaidGeneration;
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: "strict",
    suppressErrorRendering: true,
    theme: theme === "dark" ? "dark" : "default",
  });
  const blocks = Array.from(
    docEl.querySelectorAll<HTMLElement>(".mermaid-block"),
  );
  for (const block of blocks) {
    const source = block.querySelector(".mermaid-source")?.textContent ?? "";
    block.querySelector("svg")?.remove();
    block.querySelector(".mermaid-error")?.remove();
    block.querySelector(".mermaid-expand")?.remove();
    block.classList.remove("rendered", "failed");
    if (!source.trim()) {
      continue;
    }
    try {
      const result = await mermaid.render(
        `agentgloss-mermaid-${++mermaidCounter}`,
        source,
      );
      if (generation !== mermaidGeneration) {
        return;
      }
      block.insertAdjacentHTML("beforeend", result.svg);
      block.classList.add("rendered");
      block.append(diagramExpandButton());
    } catch {
      if (generation !== mermaidGeneration) {
        return;
      }
      block.classList.add("failed");
      const note = el("div", "mermaid-error");
      note.textContent = "Diagram failed to render; showing source.";
      block.append(note);
    }
  }
}

function showToast(message: string, kind: string): void {
  if (!message) {
    return;
  }
  toastEl.textContent = message;
  toastEl.className = `toast toast-${safeClass(kind)}`;
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    toastEl.className = "toast hidden";
  }, 3500);
}

function el(tag: string, className = ""): HTMLElement {
  const element = document.createElement(tag);
  if (className) {
    element.className = className;
  }
  return element;
}

function button(label: string, className = ""): HTMLButtonElement {
  const element = document.createElement("button");
  element.type = "button";
  if (className) {
    element.className = className;
  }
  element.textContent = label;
  return element;
}

function safeClass(value: string): string {
  return value.replace(/[^a-zA-Z0-9_-]/g, "-");
}
