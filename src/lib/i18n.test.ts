import { describe, expect, it } from "vitest";
import { _catalogues, clesFeuilles, definirLangue, t } from "./i18n";

describe("i18n", () => {
  it("fr et en ont exactement les mêmes clés", () => {
    expect(clesFeuilles(_catalogues.en).sort()).toEqual(clesFeuilles(_catalogues.fr).sort());
  });

  it("remplace les paramètres et gère les pluriels", () => {
    definirLangue("fr");
    expect(t("resultat.elements", { n: 0 })).toBe("Aucun élément");
    expect(t("resultat.elements", { n: 1 })).toBe("1 élément");
    expect(t("resultat.elements", { n: 3 })).toBe("3 éléments");
  });

  it("se replie sur la clé si elle n'existe pas", () => {
    expect(t("inexistante.cle")).toBe("inexistante.cle");
  });

  it("aucun texte d'interface ne finit par un point d'exclamation", () => {
    const fr = _catalogues.fr;
    for (const cle of clesFeuilles(fr)) {
      expect(t(cle, { n: 2 }).trim().endsWith("!"), cle).toBe(false);
    }
  });
});
