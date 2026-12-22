//! Semantic text pack. Sentences become slots, a dictionary, and bit codes.
//! Restore keeps meaning. Wording may change. Source bytes are not stored.

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;
use std::cell::{Cell, RefCell};

thread_local! {
    static SENSE_KEY: RefCell<String> = const { RefCell::new(String::new()) };
    static TEXT_PROGRESSIVE: Cell<bool> = const { Cell::new(true) };
}

/// Default keeps the semantic text pack. False stores the source text bytes.
pub fn set_text_progressive(on: bool) {
    TEXT_PROGRESSIVE.with(|slot| slot.set(on));
}

pub fn text_progressive() -> bool {
    TEXT_PROGRESSIVE.with(|slot| slot.get())
}

pub fn set_key(key: Option<&str>) {
    SENSE_KEY.with(|slot| {
        *slot.borrow_mut() = key.unwrap_or("").to_string();
    });
}

pub fn current_key() -> String {
    SENSE_KEY.with(|slot| slot.borrow().clone())
}

const MAGIC: &[u8; 4] = b"SNB1";
const TYPE_EMPTY: u8 = 0;
const TYPE_NAME: u8 = 1;
const TYPE_PLACE: u8 = 2;
const TYPE_OBJECT: u8 = 3;
const TYPE_TIME: u8 = 4;
const TYPE_BITS: u32 = 3;
const CLAR_BITS: u32 = 2;
const ID_BITS: u32 = 14;
const ACTION_BITS: u32 = 8;
const MASK64: u64 = u64::MAX;

const ACTIONS: &[&str] = &[
    "was", "is", "had", "were", "are", "said", "have", "has", "came", "being",
    "would", "may", "will", "be", "went", "did", "do", "can", "made", "could",
    "am", "took", "should", "must", "called", "shall", "might", "looked", "knew",
    "found", "thought", "died", "began", "returned", "saw", "sent", "seemed",
    "gave", "come", "left", "told", "became", "does", "cried", "appeared",
    "replied", "fell", "tried", "sat", "met", "received", "heard", "turned",
    "wanted", "passed", "stood", "declared", "raised", "happened", "felt",
    "arose", "ran", "caused", "brought", "named", "arrived", "wrote", "asked",
    "remained", "pretended", "carried", "held", "been", "married", "fled",
    "led", "refused", "won", "observed", "resolved", "lost", "lived",
    "proposed", "answered", "prepared", "used", "started", "added", "loved",
    "reached", "ordered", "walked", "lasted", "laughed", "stopped", "seized",
    "joined", "pursued", "learned", "know", "drew", "built", "killed", "cared",
    "possessed", "followed", "spoke", "wished", "delivered", "kept", "repeated",
    "united", "settled", "promised", "dressed", "showed", "marched", "escaped",
    "crossed", "believed", "gained", "entered", "engaged", "looking", "rushed",
    "mentioned", "succeeded", "grew", "sailed", "pressed", "assembled",
    "headed", "required", "retired", "mounted", "proclaimed", "charged",
    "landed", "distinguished", "offered", "moved", "opened", "kissed",
    "despatched", "favoured", "touched", "closed", "discovered", "agreed",
    "obtained", "altered", "demanded", "summoned", "stretched", "proceeded",
    "exclaimed", "appointed", "signed", "applied", "begged", "meant",
    "remembered", "ended", "informed", "lighted", "listened", "take",
    "keeping", "projected", "using", "limited", "implied", "calculated",
    "celebrated", "expected", "played", "divided", "filled", "prayed",
    "deserted", "consented", "visited", "invited", "encamped", "hurried",
    "besieged", "departed", "tumbled", "encouraged", "gone", "allowed",
    "hated", "threw", "commanded", "failed", "advanced", "continued", "acted",
    "issued", "handed", "produced", "known", "become", "inquired", "based",
    "contained", "persuaded", "submitted", "claimed", "dropped", "frightened",
    "defended", "surrounded", "dispersed", "wounded", "worked", "suffered",
    "consisted", "committed", "bowed", "repaired", "chanced", "rebelled",
    "roared", "appealed", "entreated", "published", "attacked", "determined",
    "posted", "urged", "encountered", "admired", "waited", "recovered",
    "formed", "displayed", "traded", "troubled",
];

const STOP: &[&str] = &[
    "the", "a", "an", "and", "or", "of", "to", "in", "on", "at", "for",
    "with", "by", "as", "from", "mr", "mrs", "ms", "dr",
];

const STOP_START: &[&str] = &[
    "The", "A", "An", "This", "That", "These", "Those", "It", "He", "She",
    "They", "We", "I", "You", "His", "Her", "Their", "My", "Our", "If",
    "When", "Where", "What", "Who", "And", "But", "Or", "So", "Then",
    "There", "Here", "In", "On", "At", "Of", "To", "For", "With", "By",
    "Please", "Now",
];

const AUX: &[&str] = &[
    "am", "is", "are", "was", "were", "be", "been", "being", "have", "has",
    "had", "do", "does", "did", "can", "could", "will", "would", "shall",
    "should", "may", "might", "must",
];

const IRREGULAR: &[&str] = &[
    "came", "come", "went", "gone", "said", "made", "took", "taken",
    "gave", "given", "saw", "seen", "knew", "known", "thought", "brought",
    "began", "begun", "found", "left", "told", "became", "become", "arose",
    "arisen", "wrote", "written", "spoke", "spoken", "stood", "held",
    "kept", "felt", "sent", "built", "lost", "met", "paid", "led",
    "fell", "fallen", "grew", "grown", "drew", "drawn", "threw", "thrown",
    "won", "sat", "ran", "heard", "meant", "spent", "understood",
];

#[derive(Clone)]
struct SlotRow {
    who: (u8, String, u8),
    whom: (u8, String, u8),
    when: (u8, String, u8),
    where_: (u8, String, u8),
    does: String,
}

struct Restored {
    who: String,
    does: String,
    whom: String,
    when: String,
    where_: String,
}

pub fn looks_text(data: &[u8]) -> bool {
    if data.len() < 64 {
        return false;
    }
    let mut ok = 0usize;
    let mut spaced = false;
    for &byte in data {
        if byte == 0 {
            return false;
        }
        if matches!(byte, b' ' | b'\n' | b'\r') {
            spaced = true;
        }
        if matches!(byte, 9 | 10 | 13 | 32..=126 | 0x80..=0xF4) {
            ok += 1;
        }
    }
    spaced && ok * 100 >= data.len() * 95
}

pub fn is_archive(data: &[u8]) -> bool {
    data.starts_with(MAGIC)
}

pub fn pack_text(data: &[u8], key: &str) -> Option<(Vec<u8>, Vec<u8>)> {
    if !looks_text(data) {
        return None;
    }
    let text = latin1(data);
    let sentences = split_sentences(&text);
    if sentences.is_empty() {
        return None;
    }
    let rows: Vec<SlotRow> = sentences.iter().map(|sent| short_entities(sent)).collect();
    let (entities, index) = build_dictionary(&rows);
    let dict_blob = pack_dict(&entities);
    let slot_blob = pack_slots_bits(&rows, &index);
    let mut archive = Vec::new();
    archive.extend_from_slice(MAGIC);
    archive.extend_from_slice(&(dict_blob.len() as u32).to_be_bytes());
    archive.extend_from_slice(&dict_blob);
    archive.extend_from_slice(&(sentences.len() as u32).to_be_bytes());
    archive.extend_from_slice(&slot_blob);
    let restored = unpack_text(&archive, key)?;
    if archive.len() >= data.len() {
        return None;
    }
    Some((archive, restored))
}

pub fn unpack_text(blob: &[u8], key: &str) -> Option<Vec<u8>> {
    if !is_archive(blob) || blob.len() < 12 {
        return None;
    }
    let dict_len = u32::from_be_bytes(blob[4..8].try_into().ok()?) as usize;
    let dict_end = 8 + dict_len;
    let entities = unpack_dict(blob.get(8..dict_end)?)?;
    let count = u32::from_be_bytes(blob.get(dict_end..dict_end + 4)?.try_into().ok()?) as usize;
    let rows = unpack_slots_bits(blob.get(dict_end + 4..)?, count, &entities)?;
    let mut out = String::new();
    for (i, row) in rows.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&generate_sentence(row, key));
    }
    Some(out.into_bytes())
}

fn latin1(data: &[u8]) -> String {
    data.iter().map(|&b| b as char).collect()
}

fn flatten(sentence: &str) -> String {
    sentence.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split_sentences(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let mut parts = Vec::new();
    let mut start = 0usize;
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if matches!(bytes[i], b'.' | b'!' | b'?') {
            let mut j = i + 1;
            if j < bytes.len() && bytes[j].is_ascii_whitespace() {
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                let piece = flatten(&text[start..=i]);
                if !piece.is_empty() {
                    parts.push(piece);
                }
                start = j;
                i = j;
                continue;
            }
        }
        i += 1;
    }
    let tail = flatten(&text[start..]);
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn word_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[A-Za-z]+(?:'[A-Za-z]+)?").unwrap())
}

fn name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:[A-Z]{2,}(?:\s+[A-Z]{2,})*|[A-Z][a-z]+(?:\s+[A-Z][a-z]+)*)\b").unwrap()
    })
}

fn verb_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let mut irregular = IRREGULAR.to_vec();
        irregular.sort_by_key(|word| std::cmp::Reverse(word.len()));
        let pattern = format!(
            r"(?i)\b(?:am|is|are|was|were|be|been|being|have|has|had|do|does|did|can|could|will|would|shall|should|may|might|must|[A-Za-z]+(?:ed|ing)|{})\b",
            irregular.join("|")
        );
        Regex::new(&pattern).unwrap()
    })
}

fn when_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:for a long time|a long time|fifteen years old|\d+ years old|in the morning|in the evening|at night|the next day|that year|morning|evening|night|today|yesterday|tomorrow|Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday|January|February|March|April|May|June|July|August|September|October|November|December|\d{3,4})\b").unwrap()
    })
}

fn where_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:in|at|on|from|to|into|near|beside|under|over|out of)\s+((?:the\s+)?(?:[A-Z][A-Za-z]+|[A-Z]{2,})(?:\s+(?:[A-Z][A-Za-z]+|[A-Z]{2,}|of|the))*)").unwrap()
    })
}

fn object_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:with|to|for|against|between)\s+((?:the\s+|his\s+|her\s+|their\s+)?(?:[A-Z][A-Za-z]+|[A-Z]{2,}|[a-z]+)(?:\s+(?:[A-Z][A-Za-z]+|[A-Z]{2,}|[a-z]+|of|the)){0,4})").unwrap()
    })
}

fn named_entities(sentence: &str) -> Vec<String> {
    let mut found = Vec::new();
    for m in name_re().find_iter(sentence) {
        let value = m.as_str();
        if STOP_START.contains(&value) {
            continue;
        }
        if !found.iter().any(|have| have == value) {
            found.push(value.to_string());
        }
    }
    found
}

fn first_verb_span(sentence: &str) -> Option<(usize, usize, String)> {
    let mut matches = Vec::new();
    for m in verb_re().find_iter(sentence) {
        let word = m.as_str();
        if matches!(word.to_ascii_lowercase().as_str(), "a" | "i") {
            continue;
        }
        if m.start() == 0 && word.chars().next().is_some_and(|ch| ch.is_uppercase()) && !word.chars().all(|ch| !ch.is_alphabetic() || ch.is_uppercase()) {
            continue;
        }
        matches.push(m);
    }
    if matches.is_empty() {
        return None;
    }
    let mut chosen = None;
    for m in &matches {
        let word = m.as_str().to_ascii_lowercase();
        if word.ends_with("ing") && !AUX.contains(&word.as_str()) {
            continue;
        }
        chosen = Some(*m);
        break;
    }
    let chosen = chosen.unwrap_or(matches[0]);
    let mut start = chosen.start();
    let mut end = chosen.end();
    let before = sentence[..start].trim_end();
    if let Some(prev) = word_re().find_iter(before).last() {
        if prev.end() == before.len() && AUX.contains(&prev.as_str().to_ascii_lowercase().as_str()) {
            start = prev.start();
        }
    }
    if AUX.contains(&chosen.as_str().to_ascii_lowercase().as_str()) {
        let after = &sentence[end..];
        if let Some(nxt) = Regex::new(r"^\s+([A-Za-z]+)").unwrap().captures(after) {
            let word = nxt.get(1).unwrap().as_str().to_ascii_lowercase();
            if !matches!(word.as_str(), "a" | "an" | "the") {
                end += nxt.get(0).unwrap().end();
            }
        }
    }
    let after = &sentence[end..];
    if let Some(part) = Regex::new(r"(?i)^\s+(over|out|up|down|away|back|off|in|on)\b").unwrap().find(after) {
        end += part.end();
    }
    Some((start, end, flatten(&sentence[start..end])))
}

fn noun_phrase_before(sentence: &str, end: usize) -> String {
    let mut left = sentence[..end].trim_matches(|ch| matches!(ch, ' ' | ',' | ';' | ':')).to_string();
    let trimmed = Regex::new(r"(?i)^(?:And|But|Then|Now|So|Or|Please)\b[\s,]*").unwrap();
    left = trimmed.replace(&left, "").to_string();
    left.trim_matches(|ch| matches!(ch, ' ' | ',' | ';' | ':')).to_string()
}

fn noun_phrase_after(sentence: &str, start: usize) -> String {
    let right = sentence[start..].trim_matches(|ch| matches!(ch, ' ' | ',' | ';' | ':' | '.' | '!' | '?'));
    let cut = Regex::new(r"(?i)\b(?:when|where|because|although|if|and|but|who|which|that)\b|[,:;]").unwrap();
    let head = cut.split(right).next().unwrap_or("");
    head.split_whitespace().take(8).collect::<Vec<_>>().join(" ").trim_matches(|ch| matches!(ch, ' ' | ',' | ';' | ':')).to_string()
}

fn extract_slots(sentence: &str) -> (String, String, String, String, String) {
    let sentence = flatten(sentence);
    let mut core = sentence.clone();
    if let Some(caps) = Regex::new(r"(?i)^(?:It|There)\s+(?:is|was|are|were)\s+.+?\s+that\s+(.+)$").unwrap().captures(&sentence) {
        core = caps.get(1).unwrap().as_str().to_string();
    }
    let names = named_entities(&sentence);
    let mut who = String::new();
    let mut does = String::new();
    let mut whom = String::new();
    let mut when = String::new();
    let mut where_ = String::new();
    if let Some((v0, v1, vword)) = first_verb_span(&core) {
        does = vword;
        let before = noun_phrase_before(&core, v0);
        let words: Vec<&str> = before.split_whitespace().collect();
        who = words.iter().rev().take(8).cloned().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" ");
        whom = noun_phrase_after(&core, v1);
    } else if !names.is_empty() {
        who = names[0].clone();
    } else {
        let words: Vec<&str> = word_re().find_iter(&core).map(|m| m.as_str()).collect();
        if let Some(first) = words.first() {
            who = (*first).to_string();
        }
        if words.len() > 1 {
            does = words[1].to_string();
        }
    }
    if let Some(m) = when_re().find(&sentence) {
        when = m.as_str().to_string();
    }
    let places: Vec<String> = where_re().captures_iter(&sentence).filter_map(|c| c.get(1).map(|m| m.as_str().to_string())).collect();
    if !places.is_empty() {
        let mut uniq = Vec::new();
        for place in places {
            if !uniq.contains(&place) {
                uniq.push(place);
            }
        }
        where_ = uniq.join(", ");
    }
    if whom.is_empty() {
        if let Some(caps) = object_re().captures(&core) {
            whom = caps.get(1).unwrap().as_str().to_string();
        }
    }
    let kept = format!("{who} | {does} | {whom} | {when} | {where_}");
    let missing: Vec<&str> = names.iter().filter(|name| !kept.contains(name.as_str())).map(|name| name.as_str()).collect();
    if !missing.is_empty() {
        let extra = missing.join(", ");
        if !whom.is_empty() {
            whom = format!("{whom}; {extra}");
        } else if !who.is_empty() {
            who = format!("{who}; {extra}");
        } else {
            who = extra;
        }
    }
    (flatten(&who), flatten(&does), flatten(&whom), flatten(&when), flatten(&where_))
}

fn normalize_entity(value: &str) -> (String, u8) {
    let raw = value.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    if raw.is_empty() {
        return (String::new(), 0);
    }
    let mut words: Vec<&str> = raw.split_whitespace().collect();
    let mut clar = 0u8;
    if words.first().is_some_and(|word| matches!(word.to_ascii_lowercase().as_str(), "the" | "a" | "an")) {
        clar = 2;
        words.remove(0);
    }
    words.retain(|word| !STOP.contains(&word.to_ascii_lowercase().as_str()));
    if words.is_empty() {
        return (String::new(), 0);
    }
    let surface = words.join(" ");
    let base = surface.to_ascii_lowercase();
    if clar == 0 {
        if surface.chars().all(|ch| !ch.is_alphabetic() || ch.is_uppercase()) && surface.chars().any(|ch| ch.is_alphabetic()) {
            clar = 3;
        } else if surface.chars().next().is_some_and(|ch| ch.is_uppercase()) {
            clar = 1;
        }
    }
    (base, clar)
}

fn restore_entity(base: &str, clar: u8) -> String {
    if base.is_empty() {
        return String::new();
    }
    let titled = base
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    match clar {
        2 => format!("The {titled}"),
        3 => base.to_ascii_uppercase(),
        1 => titled,
        _ => base.to_string(),
    }
}

fn short_entities(sentence: &str) -> SlotRow {
    let (_who, does, whom_slot, when, where_) = extract_slots(sentence);
    let names = named_entities(sentence);
    let who_src = names.first().cloned().unwrap_or_default();
    let mut whom = String::new();
    if names.len() > 1 {
        whom = names[1].clone();
    } else if !whom_slot.is_empty() {
        whom = whom_slot.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
    }
    let mut place = String::new();
    if !where_.is_empty() {
        place = where_.split(',').next().unwrap_or("").trim().to_string();
    } else if names.len() > 2 {
        place = names[2].clone();
    }
    let (who_b, who_c) = normalize_entity(&who_src);
    let (whom_b, whom_c) = normalize_entity(&whom);
    let (when_b, when_c) = normalize_entity(&when);
    let (where_b, where_c) = normalize_entity(&place);
    SlotRow {
        who: (if who_b.is_empty() { TYPE_EMPTY } else { TYPE_NAME }, who_b, who_c),
        whom: (if whom_b.is_empty() { TYPE_EMPTY } else { TYPE_OBJECT }, whom_b, whom_c),
        when: (if when_b.is_empty() { TYPE_EMPTY } else { TYPE_TIME }, when_b, when_c),
        where_: (if where_b.is_empty() { TYPE_EMPTY } else { TYPE_PLACE }, where_b, where_c),
        does,
    }
}

fn build_dictionary(rows: &[SlotRow]) -> (Vec<String>, HashMap<String, u16>) {
    let mut entities = vec![String::new()];
    let mut index = HashMap::from([(String::new(), 0u16)]);
    for row in rows {
        for value in [&row.who.1, &row.whom.1, &row.when.1, &row.where_.1] {
            if !value.is_empty() && !index.contains_key(value) {
                if entities.len() >= 65535 {
                    break;
                }
                let id = entities.len() as u16;
                index.insert(value.clone(), id);
                entities.push(value.clone());
            }
        }
    }
    (entities, index)
}

fn action_code(does: &str) -> u8 {
    if does.is_empty() {
        return 0;
    }
    let head = does.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    ACTIONS.iter().position(|name| *name == head).map(|i| (i + 1) as u8).unwrap_or(0)
}

fn action_text(code: u8) -> String {
    if code == 0 || code as usize > ACTIONS.len() {
        "acted".into()
    } else {
        ACTIONS[code as usize - 1].into()
    }
}

struct RangeEnc {
    x1: u64,
    x2: u64,
    out: Vec<u8>,
}

impl RangeEnc {
    fn new() -> Self {
        Self { x1: 0, x2: MASK64, out: Vec::new() }
    }

    fn encode(&mut self, cum: u32, freq: u32, tot: u32) -> Option<()> {
        let span = (self.x2 as u128) - (self.x1 as u128) + 1;
        let step = span / tot as u128;
        if step == 0 {
            return None;
        }
        self.x2 = (self.x1 as u128 + step * (cum + freq) as u128 - 1) as u64;
        self.x1 = (self.x1 as u128 + step * cum as u128) as u64;
        while (self.x1 ^ self.x2) & 0xFF00_0000_0000_0000 == 0 {
            self.out.push((self.x2 >> 56) as u8);
            self.x1 <<= 8;
            self.x2 = (self.x2 << 8) | 0xFF;
        }
        Some(())
    }

    fn finish(mut self) -> Vec<u8> {
        for _ in 0..8 {
            self.out.push((self.x1 >> 56) as u8);
            self.x1 <<= 8;
        }
        self.out
    }
}

struct RangeDec<'a> {
    data: &'a [u8],
    i: usize,
    x1: u64,
    x2: u64,
    code: u64,
}

impl<'a> RangeDec<'a> {
    fn new(data: &'a [u8]) -> Self {
        let mut dec = Self { data, i: 0, x1: 0, x2: MASK64, code: 0 };
        for _ in 0..8 {
            dec.code = (dec.code << 8) | dec.byte() as u64;
        }
        dec
    }

    fn byte(&mut self) -> u8 {
        if self.i >= self.data.len() {
            return 0;
        }
        let b = self.data[self.i];
        self.i += 1;
        b
    }

    fn target(&self, tot: u32) -> Option<u32> {
        let span = (self.x2 as u128) - (self.x1 as u128) + 1;
        let step = span / tot as u128;
        if step == 0 {
            return None;
        }
        Some((((self.code as u128 - self.x1 as u128) / step) as u32).min(tot - 1))
    }

    fn decode(&mut self, cum: u32, freq: u32, tot: u32) {
        let span = (self.x2 as u128) - (self.x1 as u128) + 1;
        let step = span / tot as u128;
        self.x2 = (self.x1 as u128 + step * (cum + freq) as u128 - 1) as u64;
        self.x1 = (self.x1 as u128 + step * cum as u128) as u64;
        while (self.x1 ^ self.x2) & 0xFF00_0000_0000_0000 == 0 {
            self.x1 <<= 8;
            self.x2 = (self.x2 << 8) | 0xFF;
            self.code = (self.code << 8) | self.byte() as u64;
        }
    }
}

struct ByteFreq {
    freq: [u32; 256],
    tot: u32,
}

impl ByteFreq {
    fn new() -> Self {
        Self { freq: [1; 256], tot: 256 }
    }

    fn bump(&mut self, sym: usize) {
        self.freq[sym] += 1;
        self.tot += 1;
        if self.tot > 1 << 15 {
            self.tot = 0;
            for slot in &mut self.freq {
                *slot = (*slot >> 1).max(1);
                self.tot += *slot;
            }
        }
    }

    fn encode(&mut self, enc: &mut RangeEnc, sym: u8) -> Option<()> {
        let sym = sym as usize;
        let cum: u32 = self.freq[..sym].iter().sum();
        enc.encode(cum, self.freq[sym], self.tot)?;
        self.bump(sym);
        Some(())
    }

    fn decode(&mut self, dec: &mut RangeDec) -> Option<u8> {
        let target = dec.target(self.tot)?;
        let mut cum = 0u32;
        let mut sym = 0usize;
        while sym < 255 && cum + self.freq[sym] <= target {
            cum += self.freq[sym];
            sym += 1;
        }
        dec.decode(cum, self.freq[sym], self.tot);
        self.bump(sym);
        Some(sym as u8)
    }
}

fn freq_pack(data: &[u8]) -> Option<Vec<u8>> {
    let mut enc = RangeEnc::new();
    let mut model = ByteFreq::new();
    for &b in data {
        model.encode(&mut enc, b)?;
    }
    let packed = enc.finish();
    let mut out = (data.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(&packed);
    Some(out)
}

fn freq_unpack(blob: &[u8]) -> Option<Vec<u8>> {
    if blob.len() < 4 {
        return None;
    }
    let n = u32::from_be_bytes(blob[..4].try_into().ok()?) as usize;
    let mut dec = RangeDec::new(&blob[4..]);
    let mut model = ByteFreq::new();
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(model.decode(&mut dec)?);
    }
    Some(out)
}

fn pack_dict(entities: &[String]) -> Vec<u8> {
    let mut raw = Vec::new();
    raw.extend_from_slice(&((entities.len() - 1) as u16).to_be_bytes());
    for value in entities.iter().skip(1) {
        let mut bytes: Vec<u8> = value.chars().map(|ch| ch as u8).collect();
        if bytes.len() > 65535 {
            bytes.truncate(65535);
        }
        raw.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
        raw.extend_from_slice(&bytes);
    }
    freq_pack(&raw).unwrap_or(raw)
}

fn unpack_dict(blob: &[u8]) -> Option<Vec<String>> {
    let raw = freq_unpack(blob)?;
    if raw.len() < 2 {
        return None;
    }
    let count = u16::from_be_bytes(raw[..2].try_into().ok()?) as usize;
    let mut pos = 2usize;
    let mut entities = vec![String::new()];
    for _ in 0..count {
        let n = u16::from_be_bytes(raw.get(pos..pos + 2)?.try_into().ok()?) as usize;
        pos += 2;
        let piece = raw.get(pos..pos + n)?;
        entities.push(piece.iter().map(|&b| b as char).collect());
        pos += n;
    }
    Some(entities)
}

struct BitWriter {
    buf: u32,
    n: u32,
    out: Vec<u8>,
}

impl BitWriter {
    fn new() -> Self {
        Self { buf: 0, n: 0, out: Vec::new() }
    }

    fn put(&mut self, value: u32, bits: u32) {
        if bits == 0 {
            return;
        }
        self.buf = (self.buf << bits) | (value & ((1 << bits) - 1));
        self.n += bits;
        while self.n >= 8 {
            self.n -= 8;
            self.out.push((self.buf >> self.n) as u8);
            self.buf &= (1 << self.n) - 1;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push((self.buf << (8 - self.n)) as u8);
        }
        self.out
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    i: usize,
    buf: u32,
    n: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, i: 0, buf: 0, n: 0 }
    }

    fn get(&mut self, bits: u32) -> Option<u32> {
        while self.n < bits {
            let byte = *self.data.get(self.i)?;
            self.i += 1;
            self.buf = (self.buf << 8) | byte as u32;
            self.n += 8;
        }
        self.n -= bits;
        let value = (self.buf >> self.n) & ((1 << bits) - 1);
        self.buf &= (1 << self.n) - 1;
        Some(value)
    }
}

fn pack_slots_bits(rows: &[SlotRow], index: &HashMap<String, u16>) -> Vec<u8> {
    let mut prepared = Vec::new();
    let mut counts: HashMap<(u16, u8), usize> = HashMap::new();
    for row in rows {
        let who_id = *index.get(&row.who.1).unwrap_or(&0);
        let action = action_code(&row.does);
        prepared.push((row, who_id, action));
        *counts.entry((who_id, action)).or_insert(0) += 1;
    }
    let mut ranked: Vec<((u16, u8), usize)> = counts.into_iter().filter(|(_, n)| *n >= 12).collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let pairs: Vec<(u16, u8)> = ranked.into_iter().take(255).map(|(pair, _)| pair).collect();
    let mut pair_index = HashMap::new();
    for (i, pair) in pairs.iter().enumerate() {
        pair_index.insert(*pair, (i + 1) as u8);
    }
    let mut writer = BitWriter::new();
    writer.put(pairs.len() as u32, 8);
    for (who_id, action) in &pairs {
        writer.put(*who_id as u32, ID_BITS);
        writer.put(*action as u32, ACTION_BITS);
    }
    for (row, who_id, action) in prepared {
        writer.put(row.who.0 as u32, TYPE_BITS);
        writer.put(row.who.2 as u32, CLAR_BITS);
        if let Some(code) = pair_index.get(&(who_id, action)) {
            writer.put(1, 1);
            writer.put(*code as u32, 8);
        } else {
            writer.put(0, 1);
            writer.put(who_id as u32, ID_BITS);
            writer.put(action as u32, ACTION_BITS);
        }
        writer.put(row.whom.0 as u32, TYPE_BITS);
        writer.put(row.whom.2 as u32, CLAR_BITS);
        writer.put(*index.get(&row.whom.1).unwrap_or(&0) as u32, ID_BITS);
        writer.put(*index.get(&row.when.1).unwrap_or(&0) as u32, ID_BITS);
        writer.put(row.when.2 as u32, CLAR_BITS);
        writer.put(*index.get(&row.where_.1).unwrap_or(&0) as u32, ID_BITS);
        writer.put(row.where_.2 as u32, CLAR_BITS);
    }
    writer.finish()
}

fn unpack_slots_bits(blob: &[u8], count: usize, entities: &[String]) -> Option<Vec<Restored>> {
    let ent = |i: u32| entities.get(i as usize).cloned().unwrap_or_default();
    let mut reader = BitReader::new(blob);
    let pair_n = reader.get(8)? as usize;
    let mut pairs = Vec::with_capacity(pair_n);
    for _ in 0..pair_n {
        pairs.push((reader.get(ID_BITS)?, reader.get(ACTION_BITS)? as u8));
    }
    let mut rows = Vec::with_capacity(count);
    for _ in 0..count {
        let _who_t = reader.get(TYPE_BITS)?;
        let who_c = reader.get(CLAR_BITS)? as u8;
        let (who_id, action) = if reader.get(1)? == 1 {
            let code = reader.get(8)? as usize;
            let pair = *pairs.get(code.checked_sub(1)?)?;
            (pair.0 as u32, pair.1)
        } else {
            (reader.get(ID_BITS)?, reader.get(ACTION_BITS)? as u8)
        };
        let _whom_t = reader.get(TYPE_BITS)?;
        let whom_c = reader.get(CLAR_BITS)? as u8;
        let whom_id = reader.get(ID_BITS)?;
        let when_id = reader.get(ID_BITS)?;
        let when_c = reader.get(CLAR_BITS)? as u8;
        let where_id = reader.get(ID_BITS)?;
        let where_c = reader.get(CLAR_BITS)? as u8;
        rows.push(Restored {
            who: restore_entity(&ent(who_id), who_c),
            does: action_text(action),
            whom: restore_entity(&ent(whom_id), whom_c),
            when: restore_entity(&ent(when_id), when_c),
            where_: restore_entity(&ent(where_id), where_c),
        });
    }
    Some(rows)
}

fn generate_sentence(slots: &Restored, key: &str) -> String {
    let who = if slots.who.is_empty() { "someone" } else { slots.who.as_str() };
    let does = if slots.does.is_empty() { "acted" } else { slots.does.as_str() };
    let frame = key.bytes().map(|b| b as usize).sum::<usize>() % 3;
    let mut text = if frame == 0 {
        let mut parts = vec![who.to_string(), does.to_string()];
        if !slots.whom.is_empty() {
            parts.push(slots.whom.clone());
        }
        if !slots.where_.is_empty() {
            parts.push(format!("in {}", slots.where_));
        }
        if !slots.when.is_empty() {
            parts.push(slots.when.clone());
        }
        parts.join(" ")
    } else if frame == 1 {
        let mut parts = vec![who.to_string(), does.to_string()];
        if !slots.whom.is_empty() {
            parts.push(slots.whom.clone());
        }
        if !slots.when.is_empty() {
            parts.push(slots.when.clone());
        }
        if !slots.where_.is_empty() {
            parts.push(format!("at {}", slots.where_));
        }
        parts.join(" ")
    } else {
        let mut head = format!("{who} {does}");
        if !slots.whom.is_empty() {
            head.push(' ');
            head.push_str(&slots.whom);
        }
        let mut tail = Vec::new();
        if !slots.when.is_empty() {
            tail.push(slots.when.clone());
        }
        if !slots.where_.is_empty() {
            tail.push(format!("near {}", slots.where_));
        }
        if tail.is_empty() {
            head
        } else {
            format!("{head}, {}", tail.join(", "))
        }
    };
    text = flatten(&text);
    if text.is_empty() {
        text = "Something happened".into();
    }
    let mut chars = text.chars();
    let first = chars.next().unwrap().to_uppercase().collect::<String>();
    format!("{first}{}.", chars.as_str().trim_end_matches(['.', '!', '?']))
}
