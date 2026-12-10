import { describe, expect, it } from "vitest";
import { duree } from "./format";

describe("format", () => {
  it("durées", () => {
    expect(duree(12)).toBe("12 ms");
    expect(duree(1500).replace(/\s/g, " ")).toBe("1,5 s");
  });
});
