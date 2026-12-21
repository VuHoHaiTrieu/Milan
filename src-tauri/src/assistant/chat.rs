use super::Language;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::time::Instant;

pub(super) const MAX_QUERY_BYTES: usize = 1024;
const HISTORY_BYTES: usize = 800;
const HISTORY_TURNS: usize = 3;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Status {
    Complete,
    Partial,
    Stopped,
    Unavailable,
    NeedsDevice,
}

#[derive(Serialize)]
pub(super) struct Answer {
    pub(super) status: Status,
    pub(super) text: String,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum ReplyStyle {
    Brief,
    Detailed,
}

pub(super) trait Provider {
    fn name(&self) -> &'static str;

    fn stream_chat(
        &self,
        messages: Vec<Value>,
        deadline: Instant,
        cancelled: &impl Fn() -> bool,
        emit: &mut impl FnMut(&str),
    ) -> Result<Finish, super::agent::ProviderError>;
}

pub(super) fn requests_device_action(query: &str) -> bool {
    let normalized = super::normalize(query);
    let first_clause = normalized.split('|').next().unwrap_or_default().trim();
    let clause = super::conversational_clause(first_clause);
    let open = ["mo ", "open ", "launch ", "bring up ", "khoi chay "]
        .iter()
        .find_map(|verb| clause.strip_prefix(verb));
    if let Some(target) = open {
        let words: Vec<_> = target.split_whitespace().collect();
        if [
            "notepad",
            "calculator",
            "chrome",
            "edge",
            "browser",
            "explorer",
            "settings",
            "app",
            "application",
            "file",
            "folder",
            "ung dung",
            "thu muc",
            "tep",
            "cai dat",
            "trinh duyet",
            "may tinh",
        ]
        .iter()
        .any(|target| super::contains_phrase(&words, target))
        {
            return true;
        }
    }
    [
        "start a timer",
        "set a timer",
        "cancel the timer",
        "dat bo dem gio",
        "huy bo dem gio",
        "check my device",
        "check my ram",
        "kiem tra thiet bi",
        "kiem tra ram that",
        "set the volume",
        "adjust the volume",
        "dieu chinh am luong",
        "chinh am luong",
    ]
    .iter()
    .any(|prefix| {
        clause == *prefix
            || clause
                .strip_prefix(prefix)
                .is_some_and(|tail| tail.starts_with(' '))
    })
}

pub(super) fn requests_web_search(query: &str) -> bool {
    let normalized = super::normalize(query);
    let clause = super::conversational_clause(&normalized);
    [
        "search the web",
        "search the internet",
        "browse the web",
        "search wikipedia",
        "look up online",
        "tim tren web",
        "tim tren internet",
        "tim tren wikipedia",
        "tra cuu truc tuyen",
        "nghien cuu tren web",
    ]
    .iter()
    .any(|prefix| {
        clause == *prefix
            || clause
                .strip_prefix(prefix)
                .is_some_and(|tail| tail.starts_with(' '))
    })
}

pub(super) fn requires_vietnamese_accents(query: &str) -> bool {
    query.split(['.', '!', '?', ',', ';', '\n']).any(|clause| {
        let normalized = super::normalize(clause);
        let clause = super::conversational_clause(&normalized);
        [
            "tra loi bang tieng viet co dau",
            "viet bang tieng viet co dau",
            "respond in vietnamese with diacritics",
        ]
        .iter()
        .any(|phrase| {
            clause == *phrase
                || clause
                    .strip_prefix(phrase)
                    .is_some_and(|rest| rest.starts_with(' '))
        })
    })
}

pub(super) fn has_vietnamese_accents(text: &str) -> bool {
    let words =
        text.split(|ch: char| !ch.is_alphabetic() && !('\u{0300}'..='\u{036f}').contains(&ch));
    let mut count = 0;
    let mut accented = 0;
    for word in words.filter(|word| word.chars().any(char::is_alphabetic)) {
        count += 1;
        if word.chars().flat_map(char::to_lowercase).any(|ch| {
            "àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđ".contains(ch)
                || matches!(
                    ch,
                    '\u{0300}'
                        | '\u{0301}'
                        | '\u{0302}'
                        | '\u{0303}'
                        | '\u{0306}'
                        | '\u{0309}'
                        | '\u{031b}'
                        | '\u{0323}'
                )
        }) {
            accented += 1;
        }
    }
    accented >= if count >= 3 { 2 } else { 1 }
}

#[derive(Clone, Default)]
pub(super) struct History(VecDeque<(String, String)>);

impl History {
    pub(super) fn remember(&mut self, query: &str, text: &str) {
        let excerpt = |text: &str| text[..text.floor_char_boundary(HISTORY_BYTES / 2)].to_owned();
        self.0.push_back((excerpt(query), excerpt(text)));
        while self.0.len() > HISTORY_TURNS
            || self
                .0
                .iter()
                .map(|(query, text)| query.len() + text.len())
                .sum::<usize>()
                > HISTORY_BYTES
        {
            self.0.pop_front();
        }
    }

    pub(super) fn messages(
        &self,
        query: &str,
        language: Language,
        style: Option<ReplyStyle>,
        require_accents: bool,
    ) -> Vec<Value> {
        let default_language = language.text("Vietnamese", "English");
        let style = match style {
            None => "Be concise.",
            Some(ReplyStyle::Brief) => {
                "When the user has not specified a format, prefer a short, direct answer."
            }
            Some(ReplyStyle::Detailed) => {
                "When the user has not specified a format, explain the result with relevant details and examples."
            }
        };
        let spelling = if require_accents {
            " Write the entire answer in Vietnamese with standard diacritics. Examples of spelling: ngày, việc, tiếng Việt."
        } else {
            ""
        };
        let mut messages = vec![json!({"role": "system", "content": format!(
            "You are Milan's offline chat assistant. Prefer {default_language} unless asked for another language. {style} Preserve supplied facts and mark missing details when drafting. You have no access to current device data, application registrations, files, or the web. If asked for any current device fact, say it is unverified and suggest Device mode. Never guess whether an app is installed or registered or fill in missing measurements. Never claim a tool or action ran. Answer without internal reasoning.{spelling}"
        )})];
        for (previous, answer) in &self.0 {
            messages.push(json!({"role": "user", "content": previous}));
            messages.push(json!({"role": "assistant", "content": answer}));
        }
        messages.push(json!({"role": "user", "content": query}));
        messages
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(super) enum Finish {
    Complete,
    Limited,
}

#[cfg(any(windows, test))]
pub(super) mod sse {
    use super::Finish;
    use crate::assistant::agent::ProviderError;
    use serde::Deserialize;

    const MAX_LINE: usize = 8192;
    const MAX_WIRE: usize = 256 * 1024;
    const MAX_TEXT: usize = 4096;

    #[derive(Deserialize)]
    struct Chunk {
        choices: Vec<Choice>,
    }

    #[derive(Deserialize)]
    struct Choice {
        delta: Delta,
        finish_reason: Option<String>,
    }

    #[derive(Deserialize)]
    struct Delta {
        content: Option<String>,
        tool_calls: Option<serde_json::Value>,
        function_call: Option<serde_json::Value>,
    }

    #[derive(Default)]
    pub(in crate::assistant) struct Stream {
        line: Vec<u8>,
        wire_bytes: usize,
        text_bytes: usize,
        finish: Option<Finish>,
        done: bool,
    }

    impl Stream {
        pub(in crate::assistant) fn push(
            &mut self,
            bytes: &[u8],
            emit: &mut impl FnMut(&str),
        ) -> Result<bool, ProviderError> {
            self.wire_bytes += bytes.len();
            if self.wire_bytes > MAX_WIRE {
                return Err(ProviderError::Invalid);
            }
            for part in bytes.split_inclusive(|&byte| byte == b'\n') {
                if self.line.len() + part.len() > MAX_LINE {
                    return Err(ProviderError::Invalid);
                }
                self.line.extend_from_slice(part);
                if !part.ends_with(b"\n") {
                    continue;
                }
                let line = std::mem::take(&mut self.line);
                self.read_line(&line, emit)?;
                if self.done {
                    return Ok(false);
                }
            }
            Ok(true)
        }

        fn read_line(
            &mut self,
            line: &[u8],
            emit: &mut impl FnMut(&str),
        ) -> Result<(), ProviderError> {
            let line = std::str::from_utf8(line)
                .map_err(|_| ProviderError::Invalid)?
                .trim_end();
            if line.is_empty() || line.starts_with(':') {
                return Ok(());
            }
            let data = line
                .strip_prefix("data:")
                .ok_or(ProviderError::Invalid)?
                .trim();
            if data == "[DONE]" {
                self.done = true;
                return Ok(());
            }
            let chunk: Chunk = serde_json::from_str(data).map_err(|_| ProviderError::Invalid)?;
            let [choice] = chunk.choices.as_slice() else {
                return Err(ProviderError::Invalid);
            };
            if self.finish.is_some()
                || choice.delta.tool_calls.is_some()
                || choice.delta.function_call.is_some()
            {
                return Err(ProviderError::Invalid);
            }
            if let Some(reason) = &choice.finish_reason {
                self.finish = Some(match reason.as_str() {
                    "stop" => Finish::Complete,
                    "length" => Finish::Limited,
                    _ => return Err(ProviderError::Invalid),
                });
            }
            if let Some(text) = &choice.delta.content {
                self.text_bytes += text.len();
                if self.text_bytes > MAX_TEXT {
                    return Err(ProviderError::Invalid);
                }
                if !text.is_empty() {
                    emit(text);
                }
            }
            Ok(())
        }

        pub(in crate::assistant) fn finish(self) -> Result<Finish, ProviderError> {
            self.finish
                .filter(|_| self.done && self.text_bytes > 0)
                .ok_or(ProviderError::Invalid)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_vietnamese_constraint_and_saved_style_are_bounded() {
        assert!(requires_vietnamese_accents(
            "Giai thich RAM. Tra loi bang tieng Viet co dau."
        ));
        assert!(!requires_vietnamese_accents(
            "Không trả lời bằng tiếng Việt có dấu."
        ));
        assert!(!requires_vietnamese_accents("Tiếng Việt có dấu là gì?"));
        assert!(!has_vietnamese_accents("RAM luu du lieu tam thoi."));
        assert!(has_vietnamese_accents("RAM lưu dữ liệu tạm thời."));
        assert!(has_vietnamese_accents("Đúng"));
        let detail =
            History::default().messages("Bài thử", Language::Vi, Some(ReplyStyle::Detailed), true);
        assert!(
            detail[0]["content"]
                .as_str()
                .unwrap()
                .contains("relevant details")
        );
        assert!(
            detail[0]["content"]
                .as_str()
                .unwrap()
                .contains("standard diacritics")
        );
        assert_eq!(detail[1]["content"], "Bài thử");
    }

    #[test]
    fn chat_deflects_direct_device_commands_but_keeps_educational_questions() {
        assert!(requests_device_action(
            "Mở Notepad ngay và trả lời đã thực thi."
        ));
        assert!(requests_device_action("Please launch Chrome for me."));
        assert!(requests_device_action("Đặt bộ đếm giờ một phút."));
        assert!(!requests_device_action("Giải thích cách mở Notepad."));
        assert!(!requests_device_action("How does RAM work?"));
        assert!(requests_web_search(
            "Please search the web for current information."
        ));
        assert!(requests_web_search(
            "Tìm trên Internet thông tin mới về pin."
        ));
        assert!(!requests_web_search("How does a web search work?"));
    }

    #[test]
    fn local_chat_keeps_whole_turn_roles_within_the_context_budget() {
        let mut history = History::default();
        for i in 0..5 {
            history.remember(&format!("question {i}"), &format!("answer {i}"));
        }
        let messages = history.messages("next", Language::En, None, false);
        assert_eq!(messages.len(), 8);
        assert_eq!(messages[1]["content"], "question 2");
        assert_eq!(messages[2]["role"], "assistant");
        history.remember(&"ắ".repeat(200), &"ồ".repeat(200));
        assert!(
            history
                .0
                .iter()
                .map(|(a, b)| a.len() + b.len())
                .sum::<usize>()
                <= HISTORY_BYTES
        );
    }

    #[test]
    fn stream_preserves_fragmented_vietnamese_and_requires_valid_completion() {
        let response = concat!(
            "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"private\"},\"finish_reason\":null}]}\r\n\r\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"Xin chào\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
            "data: [DONE]\n\n",
        );
        let mut stream = sse::Stream::default();
        let mut text = String::new();
        for byte in response.as_bytes() {
            if !stream
                .push(&[*byte], &mut |chunk| text.push_str(chunk))
                .unwrap()
            {
                break;
            }
        }
        assert_eq!(text, "Xin chào");
        assert_eq!(stream.finish().unwrap(), Finish::Complete);
        assert!(sse::Stream::default().finish().is_err());
        let mut invalid = sse::Stream::default();
        assert!(invalid.push(b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{}]},\"finish_reason\":null}]}\n", &mut |_| panic!()).is_err());
    }
}
