import { describe, expect, it } from "vitest";
import { depuis, duree } from "./format";

describe("format", () => {
  it("durées", () => {
    expect(duree(12)).toBe("12 ms");
    expect(duree(1500).replace(/\s/g, " ")).toBe("1,5 s");
  });

  it("ancienneté relative : instant, minutes, heures, puis jours", () => {
    const t0 = new Date(2026, 11, 10, 14, 0).getTime();
    expect(depuis(t0, t0 + 20_000)).toBe("à l'instant");
    expect(depuis(t0, t0 + 2 * 60_000)).toBe("il y a 2 min");
    expect(depuis(t0, t0 + 3 * 3_600_000)).toBe("il y a 3 h");
    expect(depuis(t0, t0 + 2 * 86_400_000)).toBe("il y a 2 jours");
    expect(depuis(t0 + 1000, t0)).toBe("à l'instant");
  });
});
