use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TrickyStats {
    pub bloodpoints: i64,
    pub survivor_rank: i32,
    pub killer_rank: i32,
    pub playtime_hours: f64,
}

#[derive(Deserialize)]
struct RawStats {
    bloodpoints: Option<i64>,
    survivor_rank: Option<i32>,
    killer_rank: Option<i32>,
    playtime: Option<i64>,
}

pub fn parse_stats(json: &str) -> Result<TrickyStats, String> {
    let raw: RawStats = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(TrickyStats {
        bloodpoints: raw.bloodpoints.unwrap_or(0),
        survivor_rank: raw.survivor_rank.unwrap_or(0),
        killer_rank: raw.killer_rank.unwrap_or(0),
        playtime_hours: (raw.playtime.unwrap_or(0) as f64 / 6.0).round() / 10.0,
    })
}

pub async fn get_player_stats(
    client: &Client,
    steam_id: &str,
) -> Result<Option<TrickyStats>, String> {
    let resp = client
        .get("https://dbd.tricky.lol/api/playerstats")
        .timeout(Duration::from_secs(10))
        .query(&[("steamid", steam_id)])
        .header(reqwest::header::USER_AGENT, "DbdTricky.Lib/1.0")
        .send()
        .await
        .map_err(|e| format!("falha no dbd.tricky.lol: {e}"))?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(format!("dbd.tricky.lol respondeu {}", resp.status()));
    }

    let body = resp.text().await.map_err(|e| e.to_string())?;
    parse_stats(&body).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_response() {
        let json = r#"{
            "steamid": 76561198014457822,
            "bloodpoints": 559183742,
            "survivor_rank": 3,
            "killer_rank": 20,
            "gensrepaired": 10425,
            "playtime": 88948
        }"#;
        let stats = parse_stats(json).unwrap();
        assert_eq!(stats.bloodpoints, 559183742);
        assert_eq!(stats.survivor_rank, 3);
        assert_eq!(stats.killer_rank, 20);
        assert_eq!(stats.playtime_hours, 1482.5);
    }

    #[test]
    fn tolerates_missing_fields() {
        let stats = parse_stats(r#"{"steamid": 1}"#).unwrap();
        assert_eq!(stats.bloodpoints, 0);
        assert_eq!(stats.playtime_hours, 0.0);
    }
}
