use crate::matching::normalize;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

const DEFAULT_CHARACTERS: &[&str] = &[
    "Ace Visconti", "Ada Wong", "Adam Francis", "Aestri Yazar",
    "Alan Wake", "Ash Williams", "Bill Overbeck", "William \"Bill\" Overbeck",
    "Baermar Uraz",
    "Cheryl Mason", "Claudette Morel", "David King", "David Tapp",
    "Dustin Henderson", "Dwight Fairfield", "Eleven", "Ellen Ripley",
    "Felix Richter", "Feng Min", "Gabriel Soma", "Haddie Kaur",
    "Jake Park", "Jane Romero", "Jeff Johansen", "Jill Valentine",
    "Jonah Vasquez", "Kate Denson", "Kwon Tae-young", "Lara Croft",
    "Laurie Strode", "Yun-Jin Lee", "Lee Yun-jin", "Leon S. Kennedy",
    "Leon Scott Kennedy", "Meg Thomas", "Michonne Grimes", "Mikaela Reid",
    "Nancy Wheeler", "Nea Karlsson", "Nicolas Cage", "Orela Rose",
    "Quentin Smith", "Rebecca Chambers", "Renato Lyra", "Rick Grimes",
    "Sable Ward", "Shane Wiigwaas", "Steve Harrington", "Taurie Cain",
    "Thalita Lyra", "Trevor Belmont", "Vee Boonyasak", "Vittorio Toscano",
    "Yoichi Asakawa", "Yui Kimura", "Zarina Kassir", "Élodie Rakoto",
    "The Trapper", "Trapper", "The Wraith", "Wraith", "The Hillbilly",
    "Hillbilly", "The Nurse", "Nurse", "The Huntress", "Huntress",
    "The Shape", "The Hag", "Hag", "The Doctor", "Doctor",
    "The Cannibal", "Cannibal", "The Nightmare", "Nightmare", "The Pig",
    "Pig", "The Clown", "Clown", "The Spirit", "Spirit", "The Legion",
    "Legion", "The Plague", "Plague", "The Ghost Face", "Ghost Face",
    "The Demogorgon", "Demogorgon", "The Oni", "Oni", "The Deathslinger",
    "Deathslinger", "The Executioner", "Executioner", "The Blight", "Blight",
    "The Twins", "Twins", "The Trickster", "Trickster", "The Nemesis",
    "Nemesis", "The Cenobite", "Cenobite", "The Artist", "Artist",
    "The Onryō", "Onryō", "The Dredge", "Dredge", "The Mastermind",
    "Mastermind", "The Knight", "Knight", "The Skull Merchant",
    "Skull Merchant", "The Singularity", "Singularity", "The Xenomorph",
    "Xenomorph", "The Good Guy", "Good Guy", "The Unknown", "The Lich",
    "Lich", "The Dark Lord", "Dark Lord", "The Houndmaster", "Houndmaster",
    "The Ghoul", "Ghoul", "The Animatronic", "Animatronic", "The Krasue",
    "Krasue", "The First", "The Slasher",
];

const LEGENDARY_SKINS: &[&str] = &[
    "Alucard", "Attack Titan", "Baba Yaga", "Boulet Artist",
    "Carlos Oliveira", "Chatterer", "Chris Redfield", "Claire Redfield",
    "Crystallize Attack Titan", "Cybil Bennett", "Daryl Dixon",
    "Eddie Munson", "Eddie's Tribute", "Ember Attack Titan",
    "Endless Suffering (Deep Rift)", "Endless Suffering", "Facemelter Eddie",
    "Forest Guide", "Forest Guide (Deep Rift)", "Frumious Jabberwock",
    "Geralt Of Rivia", "Glitchtrap", "Half Spirits' Torments",
    "Henry Creel", "Hinako Shimizu", "Hunk", "James Sunderland",
    "Jonathan Byers", "Lisa Garland", "Maggie Rhee", "Maria",
    "Miss Fuchi", "Nightmare Serpent", "Nightmare Serpent (Deep Rift)",
    "Pharaoh Eddie", "Rain Carradine", "Richter Belmont", "Rize Kamishiro",
    "Robin Buckley", "Rose Marigold", "Saga Anderson", "Samurai Eddie",
    "Sheva Alomar", "Soma Cruz", "Soma Cruz (Deep Rift)", "Stranger Eddie",
    "The Good Gal", "The Krampus", "The Leshen", "The Minotaur", "Tomie",
    "Tubarão", "William Birkin", "William Hudson", "Xenomorph Queen",
    "Yellow Rabbit",
];

#[derive(serde::Deserialize)]
struct TrickyCustomization {
    name: String,
    rarity: Option<String>,
}

pub fn parse_legendary_names(json: &str) -> Vec<String> {
    let map: std::collections::HashMap<String, TrickyCustomization> =
        match serde_json::from_str(json) {
            Ok(m) => m,
            Err(_) => return vec![],
        };
    map.into_values()
        .filter(|c| {
            c.rarity
                .as_deref()
                .map(|r| r.eq_ignore_ascii_case("legendary"))
                .unwrap_or(false)
        })
        .map(|c| c.name.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect()
}

pub async fn refresh_legendary_cache(client: &reqwest::Client, data_dir: &Path) {
    const FAILURE_BACKOFF: Duration = Duration::from_secs(15 * 60);
    static LAST_FAILURE: Mutex<Option<Instant>> = Mutex::new(None);

    let path = data_dir.join("legendary.json");
    let stale = path
        .metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.elapsed().ok())
        .map(|e| e.as_secs() > 86_400)
        .unwrap_or(true);
    if !stale {
        return;
    }
    if let Ok(guard) = LAST_FAILURE.lock() {
        if guard.is_some_and(|t| t.elapsed() < FAILURE_BACKOFF) {
            return;
        }
    }

    let fetch = async {
        let resp = client
            .get("https://dbd.tricky.lol/api/customizations?type=outfit")
            .header(reqwest::header::USER_AGENT, "DbdTricky.Lib/1.0")
            .send()
            .await
            .ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let body = resp.text().await.ok()?;
        let names = parse_legendary_names(&body);
        if names.is_empty() {
            return None;
        }
        serde_json::to_string_pretty(&names).ok()
    };

    match fetch.await {
        Some(json) => {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                std::fs::rename(&tmp, &path).ok();
            }
        }
        None => {
            if let Ok(mut guard) = LAST_FAILURE.lock() {
                *guard = Some(Instant::now());
            }
        }
    }
}

type RosterCacheEntry = (std::path::PathBuf, [Option<SystemTime>; 2], Vec<String>);
static ROSTER_CACHE: Mutex<Option<RosterCacheEntry>> = Mutex::new(None);

pub fn load_characters(data_dir: &Path) -> Vec<String> {
    let files = ["characters.json", "legendary.json"];
    let mtimes: [Option<SystemTime>; 2] = files.map(|f| {
        data_dir
            .join(f)
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
    });
    if let Ok(guard) = ROSTER_CACHE.lock() {
        if let Some((dir, cached_mtimes, roster)) = guard.as_ref() {
            if dir == data_dir && *cached_mtimes == mtimes {
                return roster.clone();
            }
        }
    }

    let roster = build_roster(data_dir, &files);
    if let Ok(mut guard) = ROSTER_CACHE.lock() {
        *guard = Some((data_dir.to_path_buf(), mtimes, roster.clone()));
    }
    roster
}

fn build_roster(data_dir: &Path, files: &[&str; 2]) -> Vec<String> {
    let mut set: Vec<String> = DEFAULT_CHARACTERS
        .iter()
        .chain(LEGENDARY_SKINS.iter())
        .map(|c| normalize(c))
        .collect();

    for file in files {
        let path = data_dir.join(file);
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(extra) = serde_json::from_str::<Vec<String>>(&content) {
                for name in extra {
                    let n = normalize(&name);
                    if !n.is_empty() && !set.contains(&n) {
                        set.push(n);
                    }
                }
            }
        }
    }
    set
}

fn skeleton(normalized: &str) -> String {
    normalized
        .split_whitespace()
        .map(|word| word.chars().filter(|c| c.is_alphanumeric()).collect::<String>())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn is_character_name(normalized_characters: &[String], name: &str) -> bool {
    let n = normalize(name);
    if n.is_empty() {
        return false;
    }
    if normalized_characters.iter().any(|c| c == &n) {
        return true;
    }
    let sk = skeleton(&n);
    !sk.is_empty()
        && normalized_characters
            .iter()
            .any(|c| skeleton(c) == sk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_character_case_insensitive() {
        let chars = load_characters(Path::new("."));
        assert!(is_character_name(&chars, "THALITA LYRA"));
        assert!(is_character_name(&chars, "thalita lyra"));
        assert!(is_character_name(&chars, "Cheryl Mason"));
    }

    #[test]
    fn rejects_player_nicks() {
        let chars = load_characters(Path::new("."));
        assert!(!is_character_name(&chars, "IDPBBRISA"));
        assert!(!is_character_name(&chars, "KRISTIAN_356"));
        assert!(!is_character_name(&chars, ""));
        assert!(!is_character_name(&chars, "SAPAYO"));
        assert!(!is_character_name(&chars, "BILLS OVERBECK"));
    }

    #[test]
    fn detects_bill_display_variant() {
        let chars = load_characters(Path::new("."));
        assert!(is_character_name(&chars, "WILLIAM \"BILL\" OVERBECK"));
        assert!(is_character_name(&chars, "William «Bill» Overbeck"));
        assert!(is_character_name(&chars, "william 'bill' overbeck"));
        assert!(is_character_name(&chars, "Bill Overbeck"));
    }

    #[test]
    fn parses_legendary_names_from_tricky() {
        let json = r#"{
            "a": {"type": "outfit", "name": "Hinako Shimizu", "rarity": "legendary"},
            "b": {"type": "outfit", "name": "Skin Rara", "rarity": "rare"},
            "c": {"type": "outfit", "name": "Glitchtrap ", "rarity": "Legendary"}
        }"#;
        let names = parse_legendary_names(json);
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"Hinako Shimizu".to_string()));
        assert!(names.contains(&"Glitchtrap".to_string()));
        assert!(!names.contains(&"Skin Rara".to_string()));
    }

    #[test]
    fn legendary_skins_in_roster() {
        let chars = load_characters(Path::new("."));
        assert!(is_character_name(&chars, "HINAKO SHIMIZU"));
        assert!(is_character_name(&chars, "James Sunderland"));
    }
}
