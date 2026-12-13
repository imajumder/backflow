import { describe, expect, it } from "vitest";
import { clamp } from "@desktop-canvas/shared";

describe("workspace smoke test", () => {
  it("resolves workspace packages", () => {
    expect(clamp(11, 0, 10)).toBe(10);
  });
});
