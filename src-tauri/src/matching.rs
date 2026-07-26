use crate::banlist::Banlist;
use crate::lobby::{LobbyPlayer, MatchKind};

pub const POSSIBLE_THRESHOLD: f64 = 0.85;

pub fn normalize(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_was_space = true;
    for c in name.chars() {
        let folded = match c {
            'á' | 'à' | 'ã' | 'â' | 'ä' | 'Á' | 'À' | 'Ã' | 'Â' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'õ' | 'ô' | 'ö' | 'Ó' | 'Ò' | 'Õ' | 'Ô' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            other => other,
        };
        for up in folded.to_uppercase() {
            let up = match up {
                '0' => 'O',
                '1' | 'L' => 'I',
                '2' => 'Z',
                '3' | '8' => 'B',
                '5' => 'S',
                '6' => 'G',
                other => other,
            };
            if up.is_whitespace() {
                if !last_was_space {
                    out.push(' ');
                    last_was_space = true;
                }
            } else {
                out.push(up);
                last_was_space = false;
            }
        }
    }
    if last_was_space {
        out.pop();
    }
    out.trim_matches(|c: char| !c.is_alphanumeric()).to_string()
}

#[allow(dead_code)]
pub fn similarity(a: &str, b: &str) -> f64 {
    similarity_normalized(&normalize(a), &normalize(b))
}

pub fn similarity_normalized(na: &str, nb: &str) -> f64 {
    if na.is_empty() || nb.is_empty() {
        return 0.0;
    }
    strsim::normalized_levenshtein(na, nb)
}

pub fn classify(player: &LobbyPlayer, banlist: &Banlist) -> (MatchKind, Option<String>) {
    if !player.steam_id.is_empty() {
        if let Some(entry) = banlist.find(&player.steam_id) {
            return (MatchKind::Exact, Some(entry.note.clone()));
        }
    }

    let player_norm = normalize(&player.name);
    let mut best: Option<(f64, &crate::banlist::BanEntry)> = None;
    for entry in &banlist.entries {
        if entry.platform != player.platform {
            continue;
        }
        let sim = similarity_normalized(&player_norm, &normalize(&entry.name));
        if sim >= 1.0 {
            return (MatchKind::Exact, Some(entry.note.clone()));
        }
        if sim >= POSSIBLE_THRESHOLD && best.map(|(s, _)| sim > s).unwrap_or(true) {
            best = Some((sim, entry));
        }
    }

    match best {
        Some((_, entry)) => (MatchKind::Possible, Some(entry.note.clone())),
        None => (MatchKind::None, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banlist::BanEntry;
    use crate::lobby::Platform;

    #[test]
    fn normalize_basic() {
        assert_eq!(normalize("  thalíta   lyra "), "THAIITA IYRA"); 
        assert_eq!(normalize("IDPBBRISA"), "IDPBBRISA");
        assert_eq!(normalize("çaçada ñandu"), "CACADA NANDU");
    }

    #[test]
    fn normalize_ocr_confusables() {
        assert_eq!(normalize("IDP3BRlSA"), normalize("IDPBBRISA"));
        assert_eq!(normalize("KR1STIAN_356"), normalize("KRISTIAN_356"));
    }

    #[test]
    fn normalize_decorative_edges() {
        assert_eq!(normalize("\"ROGER\""), "ROGER");
        assert_eq!(normalize("★Nome★"), "NOME");
        assert_eq!(normalize("_KRISTIAN_356_"), normalize("KRISTIAN_356"));
    }

    #[test]
    fn similarity_cases() {
        assert_eq!(similarity("IDPBBRISA", "idpbbrisa"), 1.0);
        assert!(similarity("KRISTIAN_356", "KR1STIAN_356") > 0.85);
        assert!(similarity("KRISTIAN", "PEDRO") < 0.5);
    }

    fn entry(name: &str, platform: Platform, steam_id: &str) -> BanEntry {
        BanEntry {
            steam_id: steam_id.to_string(),
            name: name.to_string(),
            platform,
            avatar_url: String::new(),
            note: "nota".to_string(),
            added_at: 0,
        }
    }

    fn player(name: &str, platform: Platform, steam_id: &str) -> LobbyPlayer {
        LobbyPlayer {
            steam_id: steam_id.to_string(),
            name: name.to_string(),
            platform,
            avatar_url: String::new(),
            profile_url: String::new(),
            match_kind: MatchKind::None,
            match_key: String::new(),
            note: String::new(),
            stats: None,
        }
    }

    #[test]
    fn exact_by_steam_id() {
        let mut list = Banlist::default();
        list.add(entry("Qualquer Nome", Platform::Steam, "76561198012345678"));
        let p = player("Nome Mudou", Platform::Steam, "76561198012345678");
        assert_eq!(classify(&p, &list).0, MatchKind::Exact);
    }

    #[test]
    fn exact_by_name_same_platform() {
        let mut list = Banlist::default();
        list.add(entry("IDPBBRISA", Platform::Steam, ""));
        let p = player("idpbbrisa", Platform::Steam, "");
        assert_eq!(classify(&p, &list).0, MatchKind::Exact);
    }

    #[test]
    fn no_match_across_platforms() {
        let mut list = Banlist::default();
        list.add(entry("IDPBBRISA", Platform::Other, ""));
        let p = player("IDPBBRISA", Platform::Steam, "");
        assert_eq!(classify(&p, &list).0, MatchKind::None);
    }

    #[test]
    fn possible_by_similarity() {
        let mut list = Banlist::default();
        list.add(entry("KRISTIAN_356", Platform::Other, ""));
        let p = player("KRISTIAN_355", Platform::Other, "");
        assert_eq!(classify(&p, &list).0, MatchKind::Possible);
    }
}
