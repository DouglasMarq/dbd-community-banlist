use super::{LobbyPlayer, MatchKind, Platform};
use crate::matching::normalize;
use crate::ocr::OcrLineBox;
use crate::{capture, ocr, roster};
use image::{GrayImage, RgbaImage};
use std::path::Path;
use std::sync::OnceLock;

const GLOBE_TEMPLATE_BYTES: &[u8] = include_bytes!("../../assets/globe-template.png");
const GLOBE_NCC_THRESHOLD: f64 = 0.70;

pub fn scan(pid: u32, data_dir: &Path) -> Result<Vec<LobbyPlayer>, String> {
    let img = capture::capture_dbd_window(pid)?;
    let characters = roster::load_characters(data_dir);
    let lines = ocr::recognize(&img)?;
    Ok(parse_lobby(&img, &lines, &characters))
}

pub fn load_template() -> Result<GrayImage, String> {
    let img = image::load_from_memory(GLOBE_TEMPLATE_BYTES)
        .map_err(|e| format!("template do globo inválido: {e}"))?;
    Ok(image::imageops::grayscale(&img))
}

fn globe_template() -> &'static GrayImage {
    static TEMPLATE: OnceLock<GrayImage> = OnceLock::new();
    TEMPLATE.get_or_init(|| load_template().expect("template do globo embutido inválido"))
}

fn scaled_templates() -> &'static [GrayImage] {
    static SCALED: OnceLock<Vec<GrayImage>> = OnceLock::new();
    SCALED.get_or_init(|| {
        (14u32..=56)
            .step_by(2)
            .map(|size| {
                let scaled = image::imageops::resize(
                    globe_template(),
                    size,
                    size,
                    image::imageops::FilterType::Triangle,
                );
                binarize_otsu(&scaled)
            })
            .collect()
    })
}

pub(crate) fn parse_lobby(
    img: &RgbaImage,
    lines: &[OcrLineBox],
    characters: &[String],
) -> Vec<LobbyPlayer> {
    let mut players: Vec<LobbyPlayer> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut paired_char_indices: Vec<usize> = Vec::new();

    for (i, char_line) in lines.iter().enumerate() {
        if !is_character_line(characters, &char_line.text) {
            continue;
        }

        let nick_line = lines
            .iter()
            .enumerate()
            .filter(|(j, l)| {
                if *j == i {
                    return false;
                }
                let vgap = l.y - char_line.y;
                if vgap < char_line.h * 0.6 || vgap > char_line.h * 2.2 {
                    return false;
                }
                let margin = char_line.h * 0.25;
                l.x < char_line.x + char_line.w + margin
                    && char_line.x < l.x + l.w + margin
            })
            .min_by(|(_, a), (_, b)| {
                a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(_, l)| l);
        let Some(nick_line) = nick_line else {
            continue;
        };
        paired_char_indices.push(i);

        let nick = nick_line.text.trim().to_string();
        if nick.len() < 2 {
            continue;
        }

        if roster::is_character_name(characters, &nick) {
            continue;
        }

        let has_globe = detect_globe(img, char_line);
        let platform = if has_globe {
            Platform::Other
        } else {
            Platform::Steam
        };

        let key = format!("{}|{:?}", normalize(&nick), platform);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);

        players.push(LobbyPlayer {
            steam_id: String::new(),
            name: nick,
            platform,
            avatar_url: String::new(),
            profile_url: String::new(),
            match_kind: MatchKind::None,
            match_key: String::new(),
            note: String::new(),
            stats: None,
        });
    }

    let unpaired: Vec<&OcrLineBox> = lines
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            !paired_char_indices.contains(i) && is_character_line(characters, &l.text)
        })
        .map(|(_, l)| l)
        .collect();

    if !unpaired.is_empty() {
        let used: Vec<String> = players.iter().map(|p| normalize(&p.name)).collect();
        let left: Vec<String> = lines
            .iter()
            .filter_map(|l| chat_suffix_nick(&l.text, "left"))
            .map(|n| normalize(&n))
            .collect();
        let candidates: Vec<(String, String)> = lines
            .iter()
            .filter_map(|l| chat_suffix_nick(&l.text, "joined"))
            .map(|n| {
                let norm = normalize(&n);
                (n, norm)
            })
            .filter(|(_, nn)| {
                !used
                    .iter()
                    .any(|u| crate::matching::similarity_normalized(nn, u) >= 0.85)
            })
            .filter(|(_, nn)| {
                !left
                    .iter()
                    .any(|x| crate::matching::similarity_normalized(nn, x) >= 0.85)
            })
            .filter(|(n, _)| !roster::is_character_name(characters, n))
            .collect();
        let mut kept: Vec<(String, String)> = Vec::new();
        for cand in candidates {
            if !kept
                .iter()
                .any(|(_, kn)| crate::matching::similarity_normalized(kn, &cand.1) >= 0.95)
            {
                kept.push(cand);
            }
        }

        if unpaired.len() == 1 && kept.len() == 1 {
            let char_line = unpaired[0];
            let has_globe = detect_globe(img, char_line);
            let platform = if has_globe {
                Platform::Other
            } else {
                Platform::Steam
            };
            let (nick, _) = kept.remove(0);
            let key = format!("{}|{:?}", normalize(&nick), platform);
            if !seen.contains(&key) {
                seen.push(key);
                players.push(LobbyPlayer {
                    steam_id: String::new(),
                    name: nick,
                    platform,
                    avatar_url: String::new(),
                    profile_url: String::new(),
                    match_kind: MatchKind::None,
                    match_key: String::new(),
                    note: String::new(),
                    stats: None,
                });
            }
        }
    }

    players
}

fn chat_suffix_nick(text: &str, suffix: &str) -> Option<String> {
    let trimmed = text.trim();
    let pos = trimmed.char_indices().rev().find_map(|(i, c)| {
        if c != ' ' {
            return None;
        }
        let after = &trimmed[i + 1..];
        match after.get(..suffix.len()) {
            Some(s) if s.eq_ignore_ascii_case(suffix) => Some(i),
            _ => None,
        }
    })?;
    let nick = trimmed[..pos].trim().to_string();
    if nick.chars().filter(|c| c.is_alphanumeric()).count() >= 2 {
        Some(nick)
    } else {
        None
    }
}

fn is_character_line(characters: &[String], text: &str) -> bool {
    if roster::is_character_name(characters, text) {
        return true;
    }
    let trimmed: String = text
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .to_string();
    if trimmed != text && roster::is_character_name(characters, &trimmed) {
        return true;
    }
    if let Some(pos) = trimmed.rfind(' ') {
        let (head, tail) = trimmed.split_at(pos);
        if tail.trim().len() <= 2 && roster::is_character_name(characters, head) {
            return true;
        }
    }
    false
}

fn detect_globe(img: &RgbaImage, char_line: &OcrLineBox) -> bool {
    let h = char_line.h.max(8.0);
    let x0 = (char_line.x + char_line.w - h * 2.0).max(0.0) as u32;
    let y0 = (char_line.y - h * 1.2).max(0.0) as u32;
    let w = (h * 10.0) as u32;
    let hh = (h * 2.8) as u32;
    if x0 + w > img.width() || y0 + hh > img.height() {
        return false;
    }
    let region_raw =
        image::imageops::grayscale(&image::imageops::crop_imm(img, x0, y0, w, hh).to_image());
    let region = binarize_otsu(&region_raw);
    let sat = RegionSat::new(&region);
    let mut best = (0.0f64, 0u32);
    for (idx, scaled_bin) in scaled_templates().iter().enumerate() {
        let (score, _, _) = sat.ncc_best(&region, scaled_bin);
        if score > best.0 {
            best = (score, 14 + 2 * idx as u32);
        }
    }
    #[cfg(test)]
    println!(
        "globe score p/ {:?}: {:.3} @ {}px",
        char_line.text, best.0, best.1
    );
    best.0 >= GLOBE_NCC_THRESHOLD
}

fn otsu_threshold(img: &GrayImage) -> u8 {
    let mut hist = [0u64; 256];
    for px in img.pixels() {
        hist[px.0[0] as usize] += 1;
    }
    let total = (img.width() * img.height()) as f64;
    let sum_all: f64 = hist
        .iter()
        .enumerate()
        .map(|(i, n)| i as f64 * *n as f64)
        .sum();

    let mut best_t = 127u8;
    let mut best_var = 0.0f64;
    let mut w0 = 0.0f64;
    let mut sum0 = 0.0f64;
    for (t, n) in hist.iter().enumerate() {
        w0 += *n as f64;
        sum0 += t as f64 * *n as f64;
        let w1 = total - w0;
        if w0 == 0.0 || w1 == 0.0 {
            continue;
        }
        let m0 = sum0 / w0;
        let m1 = (sum_all - sum0) / w1;
        let var = w0 * w1 * (m0 - m1) * (m0 - m1);
        if var > best_var {
            best_var = var;
            best_t = t as u8;
        }
    }
    best_t
}

fn binarize_otsu(img: &GrayImage) -> GrayImage {
    let thresh = otsu_threshold(img);
    let mut out = img.clone();
    for px in out.pixels_mut() {
        px.0[0] = if px.0[0] > thresh { 255 } else { 0 };
    }
    out
}

struct RegionSat {
    stride: usize,
    sum: Vec<f64>,
    sum_sq: Vec<f64>,
}

impl RegionSat {
    fn new(img: &GrayImage) -> Self {
        let (w, h) = (img.width() as usize, img.height() as usize);
        let stride = w + 1;
        let mut sum = vec![0.0f64; stride * (h + 1)];
        let mut sum_sq = vec![0.0f64; stride * (h + 1)];
        let raw = img.as_raw();
        for y in 0..h {
            let mut row = 0.0f64;
            let mut row_sq = 0.0f64;
            for x in 0..w {
                let v = f64::from(raw[y * w + x]);
                row += v;
                row_sq += v * v;
                sum[(y + 1) * stride + x + 1] = sum[y * stride + x + 1] + row;
                sum_sq[(y + 1) * stride + x + 1] = sum_sq[y * stride + x + 1] + row_sq;
            }
        }
        RegionSat { stride, sum, sum_sq }
    }

    fn rect(table: &[f64], stride: usize, ox: u32, oy: u32, tw: u32, th: u32) -> f64 {
        let (x0, y0) = (ox as usize, oy as usize);
        let (x1, y1) = (x0 + tw as usize, y0 + th as usize);
        table[y1 * stride + x1] - table[y0 * stride + x1] - table[y1 * stride + x0]
            + table[y0 * stride + x0]
    }

    fn ncc_best(&self, region: &GrayImage, template: &GrayImage) -> (f64, u32, u32) {
        let (rw, rh) = region.dimensions();
        let (tw, th) = template.dimensions();
        if rw < tw || rh < th || tw == 0 || th == 0 {
            return (0.0, 0, 0);
        }

        let n = (tw * th) as f64;
        let t_raw = template.as_raw();
        let t_mean = t_raw.iter().map(|&v| f64::from(v)).sum::<f64>() / n;
        let t_denom = t_raw
            .iter()
            .map(|&v| {
                let d = f64::from(v) - t_mean;
                d * d
            })
            .sum::<f64>()
            .sqrt();
        if t_denom == 0.0 {
            return (0.0, 0, 0);
        }

        let raw = region.as_raw();
        let (rwu, twu, thu) = (rw as usize, tw as usize, th as usize);
        let mut best = (0.0f64, 0u32, 0u32);
        for oy in 0..=(rh - th) {
            for ox in 0..=(rw - tw) {
                let r_sum = Self::rect(&self.sum, self.stride, ox, oy, tw, th);
                let r_mean = r_sum / n;
                let r_var =
                    (Self::rect(&self.sum_sq, self.stride, ox, oy, tw, th) - n * r_mean * r_mean)
                        .max(0.0);
                let mut cross = 0.0f64;
                for y in 0..thu {
                    let r_base = (oy as usize + y) * rwu + ox as usize;
                    let t_base = y * twu;
                    for x in 0..twu {
                        cross += f64::from(raw[r_base + x]) * f64::from(t_raw[t_base + x]);
                    }
                }
                let num = cross - r_sum * t_mean;
                let denom = t_denom * r_var.sqrt();
                if denom > 0.0 {
                    let score = num / denom;
                    if score > best.0 {
                        best = (score, ox, oy);
                    }
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_suffix_nick_unicode_safe() {
        assert_eq!(
            chat_suffix_nick("ẞatman JOINED", "joined").as_deref(),
            Some("ẞatman")
        );
        assert_eq!(
            chat_suffix_nick("İstanbul Joined", "joined").as_deref(),
            Some("İstanbul")
        );
        assert_eq!(
            chat_suffix_nick("🔥Pró Gâmêr🔥 joined", "joined").as_deref(),
            Some("🔥Pró Gâmêr🔥")
        );
        assert_eq!(
            chat_suffix_nick("José ß left", "left").as_deref(),
            Some("José ß")
        );
        assert_eq!(
            chat_suffix_nick("a joined b joined", "joined").as_deref(),
            Some("a joined b")
        );
        assert_eq!(chat_suffix_nick("PLAYER", "joined"), None);
        assert_eq!(chat_suffix_nick("x joined", "joined"), None);
        assert_eq!(chat_suffix_nick("— Joined Match", "joined"), None);
    }
}
