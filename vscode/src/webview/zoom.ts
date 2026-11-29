export interface ViewTransform {
  scale: number;
  x: number;
  y: number;
}

export const MIN_ZOOM = 0.05;
export const MAX_ZOOM = 12;
const FIT_PADDING = 32;

export function clampZoom(value: number): number {
  if (!Number.isFinite(value)) {
    return 1;
  }
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, value));
}

/**
 * Scales the content down to fit the viewport, never past actual size, and
 * centers it.
 */
export function fitTransform(
  containerWidth: number,
  containerHeight: number,
  contentWidth: number,
  contentHeight: number,
  padding = FIT_PADDING,
): ViewTransform {
  const width = Math.max(1, contentWidth);
  const height = Math.max(1, contentHeight);
  const availableWidth = Math.max(1, containerWidth - padding * 2);
  const availableHeight = Math.max(1, containerHeight - padding * 2);
  const scale = clampZoom(
    Math.min(1, availableWidth / width, availableHeight / height),
  );
  return {
    scale,
    x: (containerWidth - width * scale) / 2,
    y: (containerHeight - height * scale) / 2,
  };
}

export function centeredTransform(
  containerWidth: number,
  containerHeight: number,
  contentWidth: number,
  contentHeight: number,
  scale: number,
): ViewTransform {
  const clamped = clampZoom(scale);
  return {
    scale: clamped,
    x: (containerWidth - contentWidth * clamped) / 2,
    y: (containerHeight - contentHeight * clamped) / 2,
  };
}

/** Zooms while keeping the content point under (anchorX, anchorY) fixed. */
export function zoomAround(
  transform: ViewTransform,
  nextScale: number,
  anchorX: number,
  anchorY: number,
): ViewTransform {
  const scale = clampZoom(nextScale);
  const contentX = (anchorX - transform.x) / transform.scale;
  const contentY = (anchorY - transform.y) / transform.scale;
  return {
    scale,
    x: anchorX - contentX * scale,
    y: anchorY - contentY * scale,
  };
}
