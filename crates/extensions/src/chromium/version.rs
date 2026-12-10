//! Comparaison des dossiers de version d'extension (`1.10.0_0` > `1.9.2_0`).

use std::cmp::Ordering;

/// Découpe `1.10.0_3` en `[1, 10, 0]` et `3`. Tout segment non numérique
/// vaut 0 : on ne plante jamais sur un nom inattendu.
fn cle(nom: &str) -> (Vec<u64>, u64) {
    let (version, suffixe) = nom.rsplit_once('_').unwrap_or((nom, "0"));
    let parties = version
        .split('.')
        .map(|p| p.parse::<u64>().unwrap_or(0))
        .collect();
    (parties, suffixe.parse().unwrap_or(0))
}

pub fn comparer(a: &str, b: &str) -> Ordering {
    let (va, sa) = cle(a);
    let (vb, sb) = cle(b);
    let n = va.len().max(vb.len());
    for i in 0..n {
        let o = va.get(i).unwrap_or(&0).cmp(vb.get(i).unwrap_or(&0));
        if o != Ordering::Equal {
            return o;
        }
    }
    sa.cmp(&sb).then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordre_numerique() {
        let mut v = vec!["1.9.2_0", "1.10.0_0", "1.10.0_1", "2", "abc", "1.10"];
        v.sort_by(|a, b| comparer(a, b));
        assert_eq!(v, ["abc", "1.9.2_0", "1.10", "1.10.0_0", "1.10.0_1", "2"]);
    }
}
