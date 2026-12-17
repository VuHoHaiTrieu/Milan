use super::{
    ActionPlan, AssistantRequest, AssistantResponse, BilingualRules, Disposition, IntentError,
    IntentProvider, Language, MAX_QUERY_BYTES, Policy, calculation, chat, message, normalize,
    workflow,
};

enum Route<'a> {
    Chat,
    Calculate(Result<calculation::Receipt, calculation::Error>),
    Read(ActionPlan),
    Analyze(ActionPlan),
    Mixed {
        question: &'a str,
        command: &'a str,
        plan: ActionPlan,
    },
    Review,
}

pub(super) fn read_plan(query: &str, language: Language) -> Result<ActionPlan, IntentError> {
    if query.len() > MAX_QUERY_BYTES || query.contains(['"', '“', '”', '`', '‘', '’', '\''])
    {
        return Err(IntentError::Unknown);
    }
    let actions = BilingualRules.parse(query)?;
    if actions.is_empty()
        || actions.iter().any(|action| {
            action.target.is_some()
                || !matches!(
                    action.id.definition(language).policy,
                    Policy::Read | Policy::WindowsRead
                )
        })
    {
        return Err(IntentError::Unsafe);
    }
    Ok(ActionPlan { language, actions })
}

fn route(query: &str, language: Language) -> Route<'_> {
    if let Some(calculation) = calculation::interpret(query) {
        return Route::Calculate(calculation);
    }
    if let Some(plan) = workflow::plan(query, language) {
        return match plan {
            Ok(plan) => Route::Analyze(plan),
            Err(()) => Route::Review,
        };
    }
    let normalized = normalize(query);
    let clause = super::conversational_clause(&normalized);
    let explanation = ["giai thich ", "explain "]
        .iter()
        .any(|prefix| clause.starts_with(prefix));
    if explanation && !query.contains(['"', '“', '”', '`', '‘', '’', '\'']) {
        for (index, _) in query.match_indices(char::is_whitespace) {
            let tail = query[index..].trim_start();
            let Some(separator) = tail.split_whitespace().next() else {
                break;
            };
            if !matches!(normalize(separator).as_str(), "roi" | "then") {
                continue;
            }
            let question = query[..index].trim();
            let command = tail[separator.len()..].trim();
            return match read_plan(command, language) {
                Ok(plan) => Route::Mixed {
                    question,
                    command,
                    plan,
                },
                Err(IntentError::Unsafe) => Route::Review,
                Err(IntentError::Unknown) if chat::requests_device_action(command) => Route::Review,
                Err(IntentError::Unknown) => Route::Chat,
            };
        }
    }
    let explanatory_question = explanation
        || ["what is ", "what are ", "how does ", "the nao la "]
            .iter()
            .any(|prefix| clause.starts_with(prefix));
    match read_plan(query, language) {
        Ok(plan) => Route::Read(plan),
        Err(IntentError::Unsafe) if explanatory_question => Route::Chat,
        Err(IntentError::Unsafe) => Route::Review,
        Err(IntentError::Unknown) => Route::Chat,
    }
}

pub(crate) fn respond(
    request: AssistantRequest,
    converse: impl FnOnce(AssistantRequest) -> AssistantResponse,
    read: impl FnOnce(ActionPlan, &str, bool) -> AssistantResponse,
) -> AssistantResponse {
    let query = request.query.trim();
    let language = match request.language.as_str() {
        "vi" => Language::Vi,
        "en" => Language::En,
        _ => return converse(request),
    };
    if query.is_empty() || query.len() > chat::MAX_QUERY_BYTES {
        return converse(request);
    }
    match route(query, language) {
        Route::Chat => converse(request),
        Route::Calculate(outcome) => {
            let title = language.text("Kết quả tính toán", "Calculation result");
            match outcome {
                Ok(receipt) => {
                    let mut response = message(Disposition::Planned, title, "");
                    response.calculation = Some(Box::new(receipt));
                    response
                }
                Err(error) => message(Disposition::Clarification, title, match error {
                    calculation::Error::ZeroDivisor => language.text("Không thể chia cho 0.", "Division by zero is undefined."),
                    calculation::Error::Limit => language.text("Phép tính vượt giới hạn của máy tính. Hãy dùng số hoặc biểu thức ngắn hơn.", "This calculation exceeds the calculator's limits. Use smaller numbers or a shorter expression."),
                    calculation::Error::Invalid => language.text("Hãy nhập biểu thức như 8 × 6 − 13 hoặc đổi giữa hai đơn vị cùng loại.", "Enter an expression such as 8 × 6 − 13 or convert between units of the same type."),
                }),
            }
        }
        Route::Read(plan) => read(plan, query, false),
        Route::Analyze(plan) => read(plan, query, true),
        Route::Mixed {
            question,
            command,
            plan,
        } => {
            let question = question.to_owned();
            let readings = read(plan, command, false);
            let mut answer = converse(AssistantRequest {
                query: question,
                language: request.language,
                reply_style: request.reply_style,
            });
            answer.title =
                language.text("Trả lời và kiểm tra thiết bị", "Answer and device readings");
            answer.steps = readings.steps;
            answer
        }
        Route::Review => message(
            Disposition::Clarification,
            language.text(
                "Cần kiểm tra yêu cầu thao tác",
                "Action request needs review",
            ),
            language.text(
                "Hãy chuyển sang chế độ Thiết bị để Milan kiểm tra yêu cầu này.",
                "Switch to Device mode so Milan can review this request.",
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assistant::ActionId;

    #[test]
    fn auto_routes_only_complete_read_plans() {
        for query in ["Kiểm tra RAM máy tôi", "Check my RAM"] {
            let Route::Read(plan) = route(query, Language::Vi) else {
                panic!("{query}")
            };
            assert_eq!(plan.actions[0].id, ActionId::Memory);
        }
        for (query, question) in [
            (
                "Giải thích RAM là gì rồi kiểm tra RAM máy tôi",
                "Giải thích RAM là gì",
            ),
            (
                "Explain what RAM does, then check my RAM",
                "Explain what RAM does,",
            ),
        ] {
            let Route::Mixed {
                question: text,
                plan,
                ..
            } = route(query, Language::Vi)
            else {
                panic!("{query}")
            };
            assert_eq!(text, question);
            assert_eq!(plan.actions[0].id, ActionId::Memory);
        }
    }

    #[test]
    fn auto_never_partially_runs_a_mixed_command_plan() {
        for query in [
            "Check RAM and delete files",
            "Explain RAM then open Notepad",
            "Kiểm tra RAM rồi đổi sang tiếng Anh",
            "Explain RAM then check RAM and open Calculator",
        ] {
            assert!(matches!(route(query, Language::En), Route::Review));
        }
        for query in [
            "Explain what a shell does",
            "Explain why ‘then check my RAM’ is imperative",
            "Write a story then check my RAM",
        ] {
            assert!(matches!(route(query, Language::En), Route::Chat));
        }
    }

    #[test]
    fn unavailable_chat_preserves_a_mixed_reading() {
        let response = respond(
            AssistantRequest {
                query: "Explain RAM then check my RAM".into(),
                language: "en".into(),
                reply_style: None,
            },
            |request| {
                assert_eq!(request.query, "Explain RAM");
                let mut answer = message(Disposition::Planned, "Chat", "");
                answer.chat = Some(Box::new(chat::Answer {
                    status: chat::Status::Unavailable,
                    text: String::new(),
                }));
                answer
            },
            |plan, query, summarize| {
                assert!(!summarize);
                assert_eq!(query, "check my RAM");
                super::super::execute(
                    plan,
                    true,
                    || false,
                    |_| panic!(),
                    |_, _| panic!(),
                    |id, _| {
                        assert_eq!(id, ActionId::Memory);
                        Ok(super::super::Observation {
                            status: super::super::StepStatus::Completed,
                            collected_at_ms: 1,
                            evidence: vec!["fixture".into()],
                        })
                    },
                )
            },
        );
        assert!(matches!(
            response.chat.unwrap().status,
            chat::Status::Unavailable
        ));
        assert_eq!(response.steps.len(), 1);
        assert_eq!(response.steps[0].collected_at_ms, Some(1));
    }
}
