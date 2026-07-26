use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::{LazyLock, OnceLock};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SteamProfile {
    pub steam_id: String,
    pub name: String,
    pub avatar_url: String,
    pub profile_url: String,
}

#[derive(Deserialize)]
struct ApiResponse<T> {
    response: T,
}

#[derive(Deserialize)]
struct Summaries {
    players: Vec<PlayerSummary>,
}

#[derive(Deserialize)]
struct PlayerSummary {
    steamid: String,
    personaname: Option<String>,
    avatarfull: Option<String>,
    profileurl: Option<String>,
}

#[derive(Deserialize)]
struct VanityResult {
    success: Option<u32>,
    steamid: Option<String>,
    message: Option<String>,
}

pub enum SteamIdInput {
    Id(String),
    Vanity(String),
}

pub fn parse_input(input: &str) -> Result<SteamIdInput, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("Entrada vazia".into());
    }

    if let Some(pos) = s.find("steamcommunity.com/") {
        let rest = &s[pos + "steamcommunity.com/".len()..];
        let mut parts = rest.split('/').filter(|p| !p.is_empty());
        match parts.next() {
            Some("profiles") => {
                let segment = parts.next().ok_or("URL de perfil inválida")?;
                let id: String = segment.chars().take_while(|c| c.is_ascii_digit()).collect();
                if id.len() == 17 {
                    return Ok(SteamIdInput::Id(id));
                }
                return Err("URL de perfil inválida".into());
            }
            Some("id") => {
                let vanity = parts.next().ok_or("URL de perfil inválida")?;
                return Ok(SteamIdInput::Vanity(vanity.to_string()));
            }
            _ => return Err("URL da Steam não reconhecida".into()),
        }
    }

    if s.chars().all(|c| c.is_ascii_digit()) {
        if s.len() == 17 && s.starts_with("7656") {
            return Ok(SteamIdInput::Id(s.to_string()));
        }
        return Err("SteamID64 deve ter 17 dígitos e começar com 7656".into());
    }

    if s
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
    {
        return Ok(SteamIdInput::Vanity(s.to_string()));
    }

    Err("Formato inválido. Use SteamID64, URL do perfil ou vanity.".into())
}

pub async fn resolve_vanity(client: &Client, key: &str, vanity: &str) -> Result<String, String> {
    let url = "https://api.steampowered.com/ISteamUser/ResolveVanityURL/v0001/";
    let resp: ApiResponse<VanityResult> = client
        .get(url)
        .query(&[("key", key), ("vanityurl", vanity)])
        .send()
        .await
        .map_err(|e| format!("falha na requisição à Steam: {e}"))?
        .json()
        .await
        .map_err(|e| format!("resposta inválida da Steam: {e}"))?;

    match resp.response {
        VanityResult {
            success: Some(1),
            steamid: Some(id),
            ..
        } => Ok(id),
        VanityResult {
            message: Some(msg), ..
        } => Err(format!("Steam: {msg}")),
        _ => Err("Perfil não encontrado".into()),
    }
}

pub async fn get_summaries(
    client: &Client,
    key: &str,
    ids: &[String],
) -> Result<Vec<SteamProfile>, String> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let url = "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v0002/";
    let mut out = Vec::new();
    for chunk in ids.chunks(100) {
        let resp: ApiResponse<Summaries> = client
            .get(url)
            .query(&[("key", key), ("steamids", &chunk.join(","))])
            .send()
            .await
            .map_err(|e| format!("falha na requisição à Steam: {e}"))?
            .json()
            .await
            .map_err(|e| format!("resposta inválida da Steam: {e}"))?;
        out.extend(resp.response.players.into_iter().map(|p| SteamProfile {
            steam_id: p.steamid,
            name: p.personaname.unwrap_or_else(|| "Desconhecido".to_string()),
            avatar_url: p.avatarfull.unwrap_or_default(),
            profile_url: p.profileurl.unwrap_or_default(),
        }));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_steamid64() {
        match parse_input("76561198012345678").unwrap() {
            SteamIdInput::Id(id) => assert_eq!(id, "76561198012345678"),
            _ => panic!("esperava Id"),
        }
    }

    #[test]
    fn parse_profile_url() {
        match parse_input("https://steamcommunity.com/profiles/76561198012345678").unwrap() {
            SteamIdInput::Id(id) => assert_eq!(id, "76561198012345678"),
            _ => panic!("esperava Id"),
        }
    }

    #[test]
    fn parse_profile_url_with_query_string() {
        match parse_input("https://steamcommunity.com/profiles/76561198012345678?l=english")
            .unwrap()
        {
            SteamIdInput::Id(id) => assert_eq!(id, "76561198012345678"),
            _ => panic!("esperava Id"),
        }
    }

    #[test]
    fn parse_vanity_url() {
        match parse_input("https://steamcommunity.com/id/gabelogannewell").unwrap() {
            SteamIdInput::Vanity(v) => assert_eq!(v, "gabelogannewell"),
            _ => panic!("esperava Vanity"),
        }
    }

    #[test]
    fn parse_vanity_plain() {
        match parse_input("gabelogannewell").unwrap() {
            SteamIdInput::Vanity(v) => assert_eq!(v, "gabelogannewell"),
            _ => panic!("esperava Vanity"),
        }
    }

    #[test]
    fn parse_invalid_digits() {
        assert!(parse_input("12345").is_err());
    }

    #[test]
    fn parse_empty() {
        assert!(parse_input("   ").is_err());
    }
}


fn xml_tag_regex(tag: &str) -> Regex {
    Regex::new(&format!(
        r"<{tag}>(?:<!\[CDATA\[)?(.*?)(?:\]\]>)?</{tag}>"
    ))
    .unwrap()
}

static RE_TAG_STEAMID64: LazyLock<Regex> = LazyLock::new(|| xml_tag_regex("steamID64"));
static RE_TAG_STEAMID: LazyLock<Regex> = LazyLock::new(|| xml_tag_regex("steamID"));
static RE_TAG_AVATAR_FULL: LazyLock<Regex> = LazyLock::new(|| xml_tag_regex("avatarFull"));

fn extract_xml_tag(xml: &str, re: &Regex) -> Option<String> {
    let cap = re.captures(xml)?;
    Some(unescape_html(cap[1].trim()))
}

pub fn parse_profile_xml(xml: &str, profile_url: &str) -> Result<SteamProfile, String> {
    let steam_id = extract_xml_tag(xml, &RE_TAG_STEAMID64)
        .ok_or_else(|| "perfil não encontrado ou indisponível".to_string())?;
    let name =
        extract_xml_tag(xml, &RE_TAG_STEAMID).unwrap_or_else(|| "Desconhecido".to_string());
    let avatar_url = extract_xml_tag(xml, &RE_TAG_AVATAR_FULL).unwrap_or_default();
    Ok(SteamProfile {
        steam_id,
        name,
        avatar_url,
        profile_url: profile_url.to_string(),
    })
}

pub async fn resolve_profile_xml(
    client: &Client,
    input: &SteamIdInput,
) -> Result<SteamProfile, String> {
    let url = match input {
        SteamIdInput::Id(id) => format!("https://steamcommunity.com/profiles/{id}/?xml=1"),
        SteamIdInput::Vanity(v) => format!("https://steamcommunity.com/id/{v}/?xml=1"),
    };
    let xml = client
        .get(&url)
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64)",
        )
        .send()
        .await
        .map_err(|e| format!("falha na requisição: {e}"))?
        .text()
        .await
        .map_err(|e| format!("falha ao ler resposta: {e}"))?;

    let profile_url = url.trim_end_matches("/?xml=1").to_string();
    parse_profile_xml(&xml, &profile_url)
}

#[cfg(test)]
mod xml_tests {
    use super::*;

    const PROFILE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
        <profile>
            <steamID64>76561198014457822</steamID64>
            <steamID><![CDATA[IDPBBRISA]]></steamID>
            <avatarFull><![CDATA[https://avatars.steamstatic.com/abc_full.jpg]]></avatarFull>
            <privacyState>public</privacyState>
        </profile>"#;

    #[test]
    fn parses_profile_xml() {
        let p = parse_profile_xml(PROFILE_XML, "https://steamcommunity.com/id/IDPBBRISA").unwrap();
        assert_eq!(p.steam_id, "76561198014457822");
        assert_eq!(p.name, "IDPBBRISA");
        assert!(p.avatar_url.ends_with("abc_full.jpg"));
    }

    #[test]
    fn errors_on_not_found() {
        let xml = r#"<?xml version="1.0"?><response><error>Profile not found</error></response>"#;
        assert!(parse_profile_xml(xml, "").is_err());
    }
}


const LOGINUSERS_FALLBACK_PATHS: [&str; 2] = [
    r"C:\Program Files (x86)\Steam\config\loginusers.vdf",
    r"C:\Program Files\Steam\config\loginusers.vdf",
];

#[cfg(windows)]
fn reg_read_sz(root: windows::Win32::System::Registry::HKEY, subkey: &str, value: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, KEY_READ,
    };

    let subkey_wide: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let value_wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            root,
            PCWSTR(subkey_wide.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return None;
        }

        let mut size = 0u32;
        let _ = RegQueryValueExW(
            hkey,
            PCWSTR(value_wide.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        );
        if size == 0 {
            let _ = RegCloseKey(hkey);
            return None;
        }
        let mut buf = vec![0u16; (size as usize + 1) / 2 + 1];
        let result = RegQueryValueExW(
            hkey,
            PCWSTR(value_wide.as_ptr()),
            None,
            None,
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if result.is_err() {
            return None;
        }

        let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        String::from_utf16(&buf[..len]).ok()
    }
}

fn loginusers_candidates() -> Vec<std::path::PathBuf> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();

    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        for (root, subkey, value) in [
            (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
            (HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
            (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        ] {
            if let Some(p) = reg_read_sz(root, subkey, value) {
                dirs.push(std::path::PathBuf::from(p).join("config").join("loginusers.vdf"));
            }
        }
    }

    dirs.extend(LOGINUSERS_FALLBACK_PATHS.iter().map(std::path::PathBuf::from));
    dirs
}

static RE_USER_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""(\d{17})"\s*\{([^{}]*)\}"#).unwrap());
static RE_PERSONA_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""PersonaName"\s*"([^"]*)""#).unwrap());
static RE_MOST_RECENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""MostRecent"\s*"1""#).unwrap());

pub fn parse_loginusers(content: &str) -> Vec<(String, String, bool)> {
    RE_USER_BLOCK
        .captures_iter(content)
        .map(|cap| {
            let body = &cap[2];
            let name = RE_PERSONA_NAME
                .captures(body)
                .map(|c| c[1].to_string())
                .unwrap_or_default();
            (cap[1].to_string(), name, RE_MOST_RECENT.is_match(body))
        })
        .collect()
}

static LOCAL_USER: OnceLock<Option<(String, String)>> = OnceLock::new();

pub fn current_steam_user() -> Option<(String, String)> {
    LOCAL_USER.get_or_init(detect_steam_user).clone()
}

fn detect_steam_user() -> Option<(String, String)> {
    for path in loginusers_candidates() {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let users = parse_loginusers(&content);
            if users.is_empty() {
                continue;
            }
            let chosen = users
                .iter()
                .find(|(_, _, recent)| *recent)
                .unwrap_or(&users[0]);
            return Some((chosen.0.clone(), chosen.1.clone()));
        }
    }
    None
}

#[cfg(test)]
mod loginusers_tests {
    use super::*;

    const VDF: &str = r#"
"users"
{
    "76561198000000011"
    {
        "AccountName"    "contaantiga"
        "PersonaName"    "Conta Antiga"
        "RememberPassword"    "1"
        "MostRecent"    "0"
    }
    "76561198014457822"
    {
        "AccountName"    "idpbbrisa"
        "PersonaName"    "IDPBBRISA"
        "RememberPassword"    "1"
        "MostRecent"    "1"
    }
}
"#;

    #[test]
    fn parses_users_and_most_recent() {
        let users = parse_loginusers(VDF);
        assert_eq!(users.len(), 2);
        let recent = users.iter().find(|(_, _, r)| *r).unwrap();
        assert_eq!(recent.0, "76561198014457822");
        assert_eq!(recent.1, "IDPBBRISA");
    }
}


#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SearchCandidate {
    pub name: String,
    pub profile_url: String,
    pub steam_id: String,
    pub vanity: String,
}

fn unescape_html(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn candidate_from_url(url: &str, name: &str) -> Option<SearchCandidate> {
    let name = unescape_html(name.trim());
    if name.is_empty() {
        return None;
    }
    if let Some(pos) = url.find("steamcommunity.com/profiles/") {
        let id = &url[pos + "steamcommunity.com/profiles/".len()..];
        let id: String = id.chars().take_while(|c| c.is_ascii_digit()).collect();
        if id.len() == 17 {
            return Some(SearchCandidate {
                name,
                profile_url: format!("https://steamcommunity.com/profiles/{id}"),
                steam_id: id,
                vanity: String::new(),
            });
        }
        return None;
    }
    if let Some(pos) = url.find("steamcommunity.com/id/") {
        let vanity = &url[pos + "steamcommunity.com/id/".len()..];
        let vanity: String = vanity
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
            .collect();
        if vanity.is_empty() {
            return None;
        }
        return Some(SearchCandidate {
            name,
            profile_url: format!("https://steamcommunity.com/id/{vanity}"),
            steam_id: String::new(),
            vanity,
        });
    }
    None
}

fn push_unique(out: &mut Vec<SearchCandidate>, c: SearchCandidate) {
    let dup = out
        .iter()
        .any(|e| e.profile_url == c.profile_url || (!c.steam_id.is_empty() && e.steam_id == c.steam_id));
    if !dup {
        out.push(c);
    }
}

static RE_SEARCH_ANCHOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<a[^>]+href="(https://steamcommunity\.com/(?:profiles/\d+|id/[^"/]+)[^"]*)"[^>]*>(.*?)</a>"#,
    )
    .unwrap()
});
static RE_TAG_STRIP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static RE_JSON_ID_FIRST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#""steamid"\s*:\s*"(7656\d{13})"[^{}]*?"personaname"\s*:\s*"([^"]+)""#).unwrap()
});
static RE_JSON_NAME_FIRST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#""personaname"\s*:\s*"([^"]+)"[^{}]*?"steamid"\s*:\s*"(7656\d{13})""#).unwrap()
});

pub fn parse_search_results(html: &str) -> Vec<SearchCandidate> {
    let mut out: Vec<SearchCandidate> = Vec::new();

    for cap in RE_SEARCH_ANCHOR.captures_iter(html) {
        let url = &cap[1];
        let raw_text = RE_TAG_STRIP.replace_all(&cap[2], "").to_string();
        if let Some(c) = candidate_from_url(url, &raw_text) {
            push_unique(&mut out, c);
        }
    }

    if out.is_empty() {
        let unescaped = unescape_html(html);
        for cap in RE_JSON_ID_FIRST.captures_iter(&unescaped) {
            push_json_candidate(&mut out, &cap[1], &cap[2]);
        }
        for cap in RE_JSON_NAME_FIRST.captures_iter(&unescaped) {
            push_json_candidate(&mut out, &cap[2], &cap[1]);
        }
    }

    out
}

fn push_json_candidate(out: &mut Vec<SearchCandidate>, id: &str, name: &str) {
    let url = format!("https://steamcommunity.com/profiles/{id}");
    if let Some(c) = candidate_from_url(&url, name) {
        push_unique(out, c);
    }
}

pub async fn search_users(
    client: &Client,
    cookie: &str,
    name: &str,
) -> Result<Vec<SearchCandidate>, String> {
    let resp = client
        .get("https://steamcommunity.com/search/users/")
        .query(&[("text", name)])
        .header(
            reqwest::header::COOKIE,
            format!("steamLoginSecure={cookie}"),
        )
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36",
        )
        .send()
        .await
        .map_err(|e| format!("falha na busca do steamcommunity: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("steamcommunity respondeu {}", resp.status()));
    }

    let html = resp
        .text()
        .await
        .map_err(|e| format!("falha ao ler resposta: {e}"))?;

    Ok(parse_search_results(&html))
}

#[cfg(test)]
mod search_tests {
    use super::*;

    const HTML_SERVER_RENDERED: &str = r#"
        <div class="search_row">
            <div class="mediumHolder_default">
                <a class="searchPersonaName" href="https://steamcommunity.com/profiles/76561198012345678">IDPBBRISA</a>
            </div>
        </div>
        <div class="search_row">
            <a class="searchPersonaName" href="https://steamcommunity.com/id/somevanity/">Brisa do CS</a>
        </div>
        <a class="menuitem" href="https://steamcommunity.com/login/home/?goto=search">sign in</a>
    "#;

    #[test]
    fn parses_server_rendered_results() {
        let results = parse_search_results(HTML_SERVER_RENDERED);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].name, "IDPBBRISA");
        assert_eq!(results[0].steam_id, "76561198012345678");
        assert_eq!(results[1].name, "Brisa do CS");
        assert_eq!(results[1].vanity, "somevanity");
        assert!(results[1].steam_id.is_empty());
    }

    const HTML_HYDRATION: &str = r#"
        <script>window.__DATA__ = {"results":[{"steamid":"76561198012345678","personaname":"IDPBBRISA"},{"personaname":"Outra Pessoa","steamid":"76561198099999999"}]};</script>
    "#;

    #[test]
    fn parses_hydration_json() {
        let results = parse_search_results(HTML_HYDRATION);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].steam_id, "76561198012345678");
        assert_eq!(results[0].name, "IDPBBRISA");
        assert_eq!(results[1].steam_id, "76561198099999999");
    }

    #[test]
    fn hydration_persona_starting_with_7656() {
        let html = r#"<script>{"results":[{"personaname":"7656 Gamer","steamid":"76561198099999999"}]}</script>"#;
        let results = parse_search_results(html);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].steam_id, "76561198099999999");
        assert_eq!(results[0].name, "7656 Gamer");
    }

    #[test]
    fn anonymous_page_has_no_results() {
        let html = r#"<a href="https://steamcommunity.com/login/home/?goto=search%2Fusers%2F%3Ftext%3Dfoo">sign in</a>"#;
        assert!(parse_search_results(html).is_empty());
    }

    #[test]
    fn dedupes_by_profile() {
        let html = r#"
            <a class="searchPersonaName" href="https://steamcommunity.com/profiles/76561198012345678">IDPBBRISA</a>
            <a class="searchPersonaName" href="https://steamcommunity.com/profiles/76561198012345678">IDPBBRISA</a>
        "#;
        assert_eq!(parse_search_results(html).len(), 1);
    }
}
