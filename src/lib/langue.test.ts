import { afterEach, describe, expect, it } from "vitest";
import { computed } from "vue";
import { definirLangue, langueSysteme, region, t } from "./i18n";
import { dateCourte } from "./format";
import { libelleAffiche } from "./reglages";

afterEach(() => definirLangue("fr"));

describe("choix de la langue", () => {
  it("suit Windows sans choix : anglais sauf en français", () => {
    expect(langueSysteme("fr-FR")).toBe("fr");
    expect(langueSysteme("fr-CA")).toBe("fr");
    expect(langueSysteme("en-US")).toBe("en");
    expect(langueSysteme("de")).toBe("en");
  });

  it("redessine les textes et les dates au changement", () => {
    const texte = computed(() => t("vue.changements"));
    const avant = texte.value;
    const date = dateCourte(0);
    definirLangue("en");
    expect(texte.value).not.toBe(avant);
    expect(dateCourte(0)).not.toBe(date);
    expect(libelleAffiche("outilAccesDistance", "Bureau à distance")).toBe("Remote Desktop");
    expect(libelleAffiche("outilAccesDistance", "AnyDesk")).toBe("AnyDesk");
    expect(region()).toBe("en-GB");
  });
});
