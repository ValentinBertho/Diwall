//! Outil interne de publication de la base de réputation (VIG-62).
//!
//! Il n'est **pas** livré avec l'application et n'est pas une dépendance de
//! `src-tauri`. Commandes :
//!
//! ```text
//! publier-base generer-cle <fichier-cle-privee>
//! publier-base signer --cle <fichier-cle-privee> <charge.json> <base.json> [--copie <fichier>]…
//! publier-base signer --cle-env <VARIABLE> <charge.json> <base.json> [--copie <fichier>]…
//! publier-base compiler <dossier reputation/> <charge.json> <base signée actuelle> --date AAAA-MM-JJ [--forcer]
//! publier-base identifiant --cle-env <VARIABLE>
//! publier-base verifier <base.json> [--cle-publique <hex>]
//! publier-base extraire <base.json>
//! ```
//!
//! Règles :
//! - la clé privée (graine de 32 octets, en hexadécimal) n'est écrite qu'à
//!   l'endroit indiqué, jamais par défaut dans le dépôt ; un fichier
//!   existant n'est jamais écrasé ; droits 0600 sous Unix ;
//! - `signer` valide la charge avec le même code que l'application avant de
//!   la signer, puis revérifie l'enveloppe produite ;
//! - aucune clé, aucun secret n'est affiché, hormis la clé publique ;
//! - `--copie` écrit les mêmes octets à un autre endroit : la copie publiée
//!   par le site (`site/www/reputation/v1/base.json`, VIG-61) reste ainsi
//!   identique à la copie embarquée dans l'exe ;
//! - `--cle-env` lit la clé dans une variable d'environnement : dans GitHub
//!   Actions, le secret n'est ainsi jamais écrit sur le disque du runner ;
//! - `compiler` calcule la section `extensions` à partir des preuves
//!   (voir [`compiler`]) ; aucun accès réseau.

mod compiler;

use std::path::Path;
use std::process::ExitCode;

use ed25519_compact::{KeyPair, Noise, PublicKey, Seed};
use reputation::{
    Base, CLES_DE_CONFIANCE, VERSION_ENVELOPPE, hex, identifiant_cle, message_signe, ouvrir,
};

const AIDE: &str = "Utilisation :
  publier-base generer-cle <fichier-cle-privee>
  publier-base signer --cle <fichier-cle-privee> <charge.json> <base.json> [--copie <fichier>]…
  publier-base signer --cle-env <VARIABLE> <charge.json> <base.json> [--copie <fichier>]…
  publier-base compiler <dossier reputation/> <charge.json> <base signée actuelle> --date AAAA-MM-JJ [--forcer]
  publier-base identifiant --cle-env <VARIABLE>
  publier-base verifier <base.json> [--cle-publique <hex>]
  publier-base extraire <base.json>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executer(&args) {
        Ok(sortie) => {
            println!("{sortie}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("erreur : {e}");
            ExitCode::FAILURE
        }
    }
}

/// Point d'entrée testable : renvoie le texte à afficher.
pub fn executer(args: &[String]) -> Result<String, String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["generer-cle", fichier] => generer_cle(Path::new(fichier)),
        [
            "signer",
            option @ ("--cle" | "--cle-env"),
            cle,
            charge,
            sortie,
            copies @ ..,
        ] => {
            let mut chemins = vec![Path::new(*sortie)];
            for paire in copies.chunks(2) {
                match paire {
                    ["--copie", c] => chemins.push(Path::new(*c)),
                    _ => return Err(AIDE.to_owned()),
                }
            }
            let paire = if *option == "--cle" {
                lire_cle(Path::new(cle))?
            } else {
                let texte = std::env::var(cle)
                    .map_err(|_| format!("variable d'environnement {cle} absente ou vide"))?;
                paire_depuis_texte(&texte)?
            };
            signer(&paire, Path::new(charge), &chemins)
        }
        [
            "compiler",
            dossier,
            charge,
            base,
            "--date",
            date,
            reste @ ..,
        ] => {
            let forcer = match reste {
                [] => false,
                ["--forcer"] => true,
                _ => return Err(AIDE.to_owned()),
            };
            compiler::commande(
                Path::new(dossier),
                Path::new(charge),
                Path::new(base),
                date,
                forcer,
            )
        }
        // Identifiant public de la clé d'un secret (le workflow de
        // publication le compare à celui de la base actuelle).
        ["identifiant", "--cle-env", variable] => {
            let texte = std::env::var(variable)
                .map_err(|_| format!("variable d'environnement {variable} absente ou vide"))?;
            Ok(identifiant_cle(&paire_depuis_texte(&texte)?.pk))
        }
        ["verifier", base] => verifier(Path::new(base), None),
        ["verifier", base, "--cle-publique", cle] => verifier(Path::new(base), Some(cle)),
        ["extraire", base] => extraire(Path::new(base)),
        _ => Err(AIDE.to_owned()),
    }
}

fn description_cle(pk: &PublicKey) -> String {
    let octets: [u8; 32] = **pk;
    let tableau = octets
        .chunks(16)
        .map(|l| {
            l.iter()
                .map(|o| format!("0x{o:02x}"))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .collect::<Vec<_>>()
        .join(",\n    ");
    format!(
        "clé publique : {}\nidentifiant : {}\npour crates/reputation/src/enveloppe.rs :\n[\n    {tableau},\n]",
        hex::encoder(&octets),
        identifiant_cle(&octets)
    )
}

fn ecrire_nouveau(chemin: &Path, contenu: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut f = options.open(chemin).map_err(|e| {
        format!(
            "{} : {e} (un fichier existant n'est jamais écrasé)",
            chemin.display()
        )
    })?;
    f.write_all(contenu)
        .and_then(|()| f.sync_all())
        .map_err(|e| e.to_string())
}

fn generer_cle(fichier: &Path) -> Result<String, String> {
    let paire = KeyPair::from_seed(Seed::generate());
    let graine = paire.sk.seed();
    ecrire_nouveau(
        fichier,
        format!("{}\n", hex::encoder(graine.as_ref())).as_bytes(),
    )?;
    Ok(format!(
        "clé privée écrite dans {} : à conserver hors du dépôt, sauvegardée et protégée\n{}",
        fichier.display(),
        description_cle(&paire.pk)
    ))
}

fn lire_cle(fichier: &Path) -> Result<KeyPair, String> {
    let texte =
        std::fs::read_to_string(fichier).map_err(|e| format!("{} : {e}", fichier.display()))?;
    paire_depuis_texte(&texte)
}

fn paire_depuis_texte(texte: &str) -> Result<KeyPair, String> {
    let graine = hex::decoder::<32>(texte.trim())
        .ok_or("clé privée mal formée (64 caractères hexadécimaux attendus)")?;
    Ok(KeyPair::from_seed(Seed::new(graine)))
}

/// Enveloppe signée pour une charge (fonction pure, testée).
pub fn envelopper(paire: &KeyPair, charge: &str) -> Result<String, String> {
    Base::depuis_json(charge).map_err(|e| format!("charge refusée : {e}"))?;
    let signature = paire.sk.sign(message_signe(charge), Some(Noise::default()));
    let enveloppe = serde_json::json!({
        "enveloppe": VERSION_ENVELOPPE,
        "cle": identifiant_cle(&paire.pk),
        "signature": hex::encoder(signature.as_ref()),
        "charge": charge,
    });
    serde_json::to_string_pretty(&enveloppe)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}

fn signer(paire: &KeyPair, charge: &Path, sorties: &[&Path]) -> Result<String, String> {
    let texte =
        std::fs::read_to_string(charge).map_err(|e| format!("{} : {e}", charge.display()))?;
    let enveloppe = envelopper(paire, &texte)?;
    // Revérification avec la seule clé utilisée : l'enveloppe écrite est
    // forcément lisible par l'application qui fait confiance à cette clé.
    let base = ouvrir(enveloppe.as_bytes(), &[*paire.pk]).map_err(|e| e.to_string())?;
    for sortie in sorties {
        std::fs::write(sortie, &enveloppe).map_err(|e| format!("{} : {e}", sortie.display()))?;
    }
    let confiance = CLES_DE_CONFIANCE.contains(&*paire.pk);
    let noms: Vec<String> = sorties.iter().map(|s| s.display().to_string()).collect();
    Ok(format!(
        "{} signée : révision {}, publiée le {}, clé {}{}",
        noms.join(", "),
        base.revision(),
        base.publie_le(),
        identifiant_cle(&paire.pk),
        if confiance {
            ""
        } else {
            "\nattention : cette clé ne figure pas parmi les clés de confiance de l'application"
        }
    ))
}

fn verifier(base: &Path, cle: Option<&str>) -> Result<String, String> {
    let octets = std::fs::read(base).map_err(|e| format!("{} : {e}", base.display()))?;
    let cles: Vec<[u8; 32]> = match cle {
        Some(h) => vec![hex::decoder::<32>(h).ok_or("clé publique mal formée")?],
        None => CLES_DE_CONFIANCE.to_vec(),
    };
    let b = ouvrir(&octets, &cles).map_err(|e| e.to_string())?;
    Ok(format!(
        "valide : révision {}, publiée le {}, {} extension(s), {} outil(s) d'accès à distance, cycle de vie {}",
        b.revision(),
        b.publie_le(),
        b.nombre_extensions(),
        b.acces_distance().len(),
        if b.cycle_de_vie().is_some() {
            "présent"
        } else {
            "absent"
        }
    ))
}

fn extraire(base: &Path) -> Result<String, String> {
    let octets = std::fs::read(base).map_err(|e| format!("{} : {e}", base.display()))?;
    let v: serde_json::Value = serde_json::from_slice(&octets).map_err(|e| e.to_string())?;
    v.get("charge")
        .and_then(|c| c.as_str())
        .map(str::to_owned)
        .ok_or_else(|| "pas de charge dans ce fichier".to_owned())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const CHARGE: &str = r#"{"versionFormat":1,"revision":7,"publieLe":"2026-12-11"}"#;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn cycle_complet_generer_signer_verifier() {
        let d = tempfile::tempdir().unwrap();
        let cle = d.path().join("cle-privee.txt");
        let charge = d.path().join("charge.json");
        let base = d.path().join("base.json");
        std::fs::write(&charge, CHARGE).unwrap();

        let sortie = executer(&args(&["generer-cle", cle.to_str().unwrap()])).unwrap();
        let pk = sortie
            .lines()
            .find_map(|l| l.strip_prefix("clé publique : "))
            .unwrap()
            .to_owned();
        // Jamais d'écrasement d'une clé existante.
        assert!(executer(&args(&["generer-cle", cle.to_str().unwrap()])).is_err());

        let s = executer(&args(&[
            "signer",
            "--cle",
            cle.to_str().unwrap(),
            charge.to_str().unwrap(),
            base.to_str().unwrap(),
        ]))
        .unwrap();
        assert!(s.contains("révision 7"));
        assert!(s.contains("ne figure pas parmi les clés de confiance"));

        let v = executer(&args(&[
            "verifier",
            base.to_str().unwrap(),
            "--cle-publique",
            &pk,
        ]))
        .unwrap();
        assert!(v.starts_with("valide : révision 7"));
        // Avec les clés de confiance de l'application : clé inconnue.
        assert!(executer(&args(&["verifier", base.to_str().unwrap()])).is_err());
        assert_eq!(
            executer(&args(&["extraire", base.to_str().unwrap()])).unwrap(),
            CHARGE
        );
    }

    #[test]
    fn copies_identiques() {
        let d = tempfile::tempdir().unwrap();
        let cle = d.path().join("cle.txt");
        std::fs::write(&cle, format!("{}\n", "11".repeat(32))).unwrap();
        let charge = d.path().join("charge.json");
        std::fs::write(&charge, CHARGE).unwrap();
        let (a, b) = (d.path().join("a.json"), d.path().join("b.json"));
        let p = |c: &std::path::PathBuf| c.to_str().unwrap().to_owned();
        executer(&args(&[
            "signer",
            "--cle",
            &p(&cle),
            &p(&charge),
            &p(&a),
            "--copie",
            &p(&b),
        ]))
        .unwrap();
        assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        // Option mal formée : rien n'est signé.
        let c = d.path().join("c.json");
        assert!(
            executer(&args(&[
                "signer",
                "--cle",
                &p(&cle),
                &p(&charge),
                &p(&c),
                "--autre"
            ]))
            .is_err()
        );
        assert!(!c.exists());
    }

    #[test]
    fn charge_invalide_refusee_avant_signature() {
        let paire = KeyPair::from_seed(Seed::new([7; 32]));
        assert!(envelopper(&paire, r#"{"versionFormat":1,"revision":1,"publieLe":"x"}"#).is_err());
        assert!(envelopper(&paire, "pas du json").is_err());
    }

    #[test]
    fn aide() {
        assert!(executer(&args(&[])).unwrap_err().starts_with("Utilisation"));
        assert!(executer(&args(&["signer", "x"])).is_err());
    }
}
