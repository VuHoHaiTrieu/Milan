use super::Language;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::VecDeque;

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
}

#[derive(Serialize)]
pub(super) struct Answer {
    pub(super) status: Status,
    pub(super) text: String,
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

    pub(super) fn messages(&self, query: &str, language: Language) -> Vec<Value> {
        let default_language = language.text("Vietnamese", "English");
        let mut messages = vec![json!({"role": "system", "content": format!(
            "You are Milan's offline chat assistant. Prefer {default_language} unless asked for another language. Be concise. You have no tools or live information in Chat. Never claim you checked a device, accessed files, searched the web or performed an action. Suggest switching to Device mode for device requests. Answer with the result, without internal reasoning."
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
    fn local_chat_keeps_whole_turn_roles_within_the_context_budget() {
        let mut history = History::default();
        for i in 0..5 {
            history.remember(&format!("question {i}"), &format!("answer {i}"));
        }
        let messages = history.messages("next", Language::En);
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
