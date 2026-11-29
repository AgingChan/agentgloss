import { describe, expect, it } from "vitest";
import {
  centeredTransform,
  clampZoom,
  fitTransform,
  MAX_ZOOM,
  MIN_ZOOM,
  zoomAround,
} from "../src/webview/zoom";

describe("diagram zoom math", () => {
  it("clamps zoom levels", () => {
    expect(clampZoom(0)).toBe(MIN_ZOOM);
    expect(clampZoom(100)).toBe(MAX_ZOOM);
    expect(clampZoom(Number.NaN)).toBe(1);
    expect(clampZoom(2)).toBe(2);
  });

  it("fits a wide diagram to the viewport and centers it", () => {
    const transform = fitTransform(1000, 800, 4000, 500);
    expect(transform.scale).toBeCloseTo(936 / 4000);
    expect(transform.x).toBeCloseTo(32);
    expect(transform.y).toBeCloseTo((800 - 500 * (936 / 4000)) / 2);
  });

  it("never scales a small diagram past actual size when fitting", () => {
    const transform = fitTransform(1200, 900, 320, 200);
    expect(transform.scale).toBe(1);
    expect(transform.x).toBe(440);
    expect(transform.y).toBe(350);
  });

  it("keeps the anchored content point fixed while zooming", () => {
    const before = { scale: 1, x: 10, y: 20 };
    const after = zoomAround(before, 2, 110, 220);
    expect(after).toEqual({ scale: 2, x: -90, y: -180 });
    expect((110 - after.x) / after.scale).toBeCloseTo(100);
    expect((220 - after.y) / after.scale).toBeCloseTo(200);
  });

  it("clamps zooming while preserving the anchor", () => {
    const after = zoomAround({ scale: 1, x: 0, y: 0 }, 1000, 50, 60);
    expect(after.scale).toBe(MAX_ZOOM);
    expect((50 - after.x) / after.scale).toBeCloseTo(50);
    expect((60 - after.y) / after.scale).toBeCloseTo(60);
  });

  it("centers actual-size content", () => {
    const transform = centeredTransform(900, 700, 300, 200, 1);
    expect(transform).toEqual({ scale: 1, x: 300, y: 250 });
  });
});
