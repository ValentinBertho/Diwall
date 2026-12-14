import { describe, expect, it } from "vitest";
import { existe } from "./i18n";
import { messageMiseAJour } from "./miseAJourBase";

describe("messageMiseAJour", () => {
  it("base plus récente", () => {
    const m = messageMiseAJour({ status: "ok", data: { type: "miseAJour", ancienne: 1, nouvelle: 4, publieLe: "2026-12-20" } });
    expect(m).toEqual({ cle: "miseAJourBase.miseAJour", params: { n: 4, date: "2026-12-20" }, ton: "succes" });
  });

  it("déjà à jour", () => {
    const m = messageMiseAJour({ status: "ok", data: { type: "dejaAJour", revision: 3 } });
    expect(m.cle).toBe("miseAJourBase.dejaAJour");
    expect(m.ton).toBe("neutre");
  });

  it("erreurs propres à la mise à jour, annulation sans alarme", () => {
    for (const code of ["reseau", "delai", "certificat", "baseRefusee", "miseAJourEnCours"] as const) {
      const m = messageMiseAJour({ status: "error", error: { code, detail: "" } });
      expect(m.cle).toBe(`miseAJourBase.erreur.${code}`);
      expect(m.ton).toBe("erreur");
    }
    expect(messageMiseAJour({ status: "error", error: { code: "annulee", detail: "" } }).ton).toBe("neutre");
  });

  it("autres erreurs : textes communs", () => {
    const m = messageMiseAJour({ status: "error", error: { code: "donneesIndisponibles", detail: "" } });
    expect(m.cle).toBe("erreur.donneesIndisponibles");
  });

  it("chaque message est traduit", () => {
    const cas = [
      messageMiseAJour({ status: "ok", data: { type: "dejaAJour", revision: 1 } }),
      messageMiseAJour({ status: "ok", data: { type: "miseAJour", ancienne: 1, nouvelle: 2, publieLe: "2026-12-11" } }),
      ...(["reseau", "delai", "certificat", "baseRefusee", "annulee", "miseAJourEnCours", "interne"] as const).map((code) =>
        messageMiseAJour({ status: "error", error: { code, detail: "" } }),
      ),
    ];
    for (const m of cas) expect(existe(m.cle), m.cle).toBe(true);
  });
});
