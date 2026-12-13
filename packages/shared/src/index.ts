/** Small, dependency-free helpers shared across apps and packages. */

export function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}
