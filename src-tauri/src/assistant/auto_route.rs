use super::{
    ActionId, ActionPlan, ActionStep, AssistantRequest, AssistantResponse, BilingualRules,
    IntentError, IntentProvider, Language, MAX_QUERY_BYTES, PlannedAction, Policy, StepStatus,
    calculation, chat, conversational_clause, native::NativeTarget, normalize, workflow,
};

enum Route<'a> {
    Chat,
    Calculate(Result<calculation::Receipt, calculation::Error>),
    Read(ActionPlan),
    Navigate(ActionPlan),
    Alternative(PlannedAction, PlannedAction),
    Analyze(ActionPlan),
    Mixed {
        question: &'a str,
        command: &'a str,
        plan: ActionPlan,
    },
    Review,
}

fn parsed_plan(query: &str, language: Language) -> Result<ActionPlan, IntentError> {
    if query.len() > MAX_QUERY_BYTES || query.contains(['"', '“', '”', '`', '‘', '’', '\''])
    {
        return Err(IntentError::Unknown);
    }
    let actions = BilingualRules.parse(query)?;
    if actions.is_empty() || actions.iter().any(|action| action.target.is_some()) {
        return Err(IntentError::Unsafe);
    }
    Ok(ActionPlan { language, actions })
}

pub(super) fn read_plan(query: &str, language: Language) -> Result<ActionPlan, IntentError> {
    let plan = parsed_plan(query, language)?;
    if plan.actions.iter().any(|action| {
        !matches!(
            action.id.definition(language).policy,
            Policy::Read | Policy::WindowsRead
        )
    }) {
        return Err(IntentError::Unsafe);
    }
    Ok(plan)
}

fn read_after_excluded_launch(query: &str, language: Language) -> Option<ActionPlan> {
    if query.len() > MAX_QUERY_BYTES {
        return None;
    }
    let (exclusion, request) = query.split_once(['.', ';', '\n'])?;
    let exclusion = exclusion
        .to_lowercase()
        .replace('’', "'")
        .replace("don't", "do not");
    if !exclusion
        .chars()
        .all(|character| character.is_alphanumeric() || character.is_whitespace())
    {
        return None;
    }
    let exclusion = normalize(&exclusion);
    let exclusion = conversational_clause(&exclusion);
    let excluded_launch = ["do not ", "never ", "dung ", "khong duoc "]
        .into_iter()
        .find_map(|prefix| exclusion.strip_prefix(prefix))?;
    let recognized_app = matches!(
        NativeTarget::parse(excluded_launch),
        Some(NativeTarget::App(_))
    );
    let excluded_terminal = ["open ", "launch ", "start ", "mo ", "khoi chay "]
        .into_iter()
        .find_map(|prefix| excluded_launch.strip_prefix(prefix))
        .map(|target| super::strip_one_prefix(target, &["the "]))
        .is_some_and(|target| {
            matches!(
                target,
                "powershell" | "command prompt" | "terminal" | "windows terminal"
            )
        });
    if !recognized_app && !excluded_terminal {
        return None;
    }
    let request = request.trim();
    let boundary = request.find(char::is_whitespace)?;
    if !matches!(
        normalize(&request[..boundary]).as_str(),
        "just" | "only" | "chi"
    ) {
        return None;
    }
    let plan = read_plan(request[boundary..].trim_start(), language).ok()?;
    plan.actions
        .iter()
        .all(|step| {
            matches!(
                step.id,
                ActionId::Cpu | ActionId::Memory | ActionId::Battery | ActionId::Capacity
            )
        })
        .then_some(plan)
}

fn storage_handoff(query: &str, language: Language) -> Option<ActionPlan> {
    let plan = parsed_plan(query, language).ok()?;
    let (last, previous) = plan.actions.split_last()?;
    // Device health can provide context for a storage reading before the folder is picked.
    let has_storage_context = previous
        .iter()
        .any(|step| matches!(step.id, ActionId::Capacity | ActionId::ApplicationStorage));
    (matches!(
        last.id,
        ActionId::Scan | ActionId::Largest | ActionId::Duplicates
    ) && previous.iter().all(|step| {
        matches!(step.id, ActionId::Capacity | ActionId::ApplicationStorage)
            || (has_storage_context && step.id == ActionId::Health)
    }))
    .then_some(plan)
}

fn workbook_handoff(query: &str, language: Language) -> Option<ActionPlan> {
    if query.len() > MAX_QUERY_BYTES
        || query.contains([
            '"', '“', '”', '\'', '`', '‘', '’', ':', '/', '\\', '<', '>', '=',
        ])
        || matches!(BilingualRules.parse(query), Err(IntentError::Unsafe))
    {
        return None;
    }
    let text = normalize(query);
    let (reading, output) = [
        "|",
        " and then ",
        " then ",
        " and ",
        " sau do ",
        " roi ",
        " va ",
    ]
    .into_iter()
    .find_map(|separator| text.rsplit_once(separator))?;
    let output = output.trim();
    let output = ["and then ", "then ", "sau do ", "roi "]
        .into_iter()
        .find_map(|prefix| output.strip_prefix(prefix))
        .unwrap_or(output);
    let format = [
        "xuat ",
        "luu thanh ",
        "tao ",
        "export to ",
        "export as ",
        "export ",
        "save as ",
        "create ",
    ]
    .into_iter()
    .find_map(|prefix| output.strip_prefix(prefix))?;
    if !matches!(
        format,
        "xlsx" | "bang xlsx" | "bang tinh xlsx" | "excel" | "an excel workbook" | "an xlsx file"
    ) {
        return None;
    }
    let plan = read_plan(reading.trim(), language).ok()?;
    matches!(
        plan.actions.as_slice(),
        [super::PlannedAction {
            id: ActionId::ApplicationStorage,
            target: None
        }]
    )
    .then_some(plan)
}

fn route(query: &str, language: Language) -> Route<'_> {
    if let Some(plan) = read_after_excluded_launch(query, language) {
        return Route::Read(plan);
    }
    if let Some((preferred, alternative)) = navigation_alternative(query, language) {
        return Route::Alternative(preferred, alternative);
    }
    if let Some(calculation) = calculation::interpret(query) {
        return Route::Calculate(calculation);
    }
    if let Some(plan) = storage_handoff(query, language).or_else(|| {
        cfg!(windows)
            .then(|| workbook_handoff(query, language))
            .flatten()
    }) {
        return Route::Read(plan);
    }
    if query.len() <= MAX_QUERY_BYTES
        && !query.contains(['"', '“', '”', '`', '‘', '’', '\''])
        && let Ok(actions) = BilingualRules.parse(query)
        && actions.iter().any(|action| action.target.is_some())
    {
        return Route::Navigate(ActionPlan { language, actions });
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
        Err(IntentError::Unknown)
            if chat::requests_device_action(query)
                || ["mo ", "open ", "launch ", "khoi dong "]
                    .iter()
                    .any(|prefix| clause.starts_with(prefix)) =>
        {
            Route::Review
        }
        Err(IntentError::Unknown) => Route::Chat,
    }
}

fn navigation_alternative(
    query: &str,
    language: Language,
) -> Option<(PlannedAction, PlannedAction)> {
    if !cfg!(windows)
        || query.len() > MAX_QUERY_BYTES
        || !query.chars().all(|character| {
            character.is_alphanumeric()
                || character.is_whitespace()
                || matches!(character, ',' | ';' | '.')
        })
    {
        return None;
    }
    let folded = normalize(&query.replace([',', ';'], " "));
    let (preferred, alternative) = [
        " otherwise ",
        " if unavailable ",
        " neu khong co ",
        " neu khong thi ",
    ]
    .into_iter()
    .find_map(|separator| folded.split_once(separator))?;
    let navigation = |clause: &str| {
        let actions = BilingualRules.parse(clause).ok()?;
        let [step] = actions.as_slice() else {
            return None;
        };
        (step.id.definition(language).policy == Policy::ConfirmNavigation && step.target.is_some())
            .then_some(*step)
    };
    let preferred = navigation(preferred)?;
    let alternative = navigation(alternative)?;
    (preferred.target != alternative.target).then_some((preferred, alternative))
}

pub(crate) fn respond(
    request: AssistantRequest,
    propose_scope: impl FnOnce(&AssistantRequest, Language) -> Option<AssistantResponse>,
    converse: impl FnOnce(AssistantRequest, bool) -> AssistantResponse,
    mut read: impl FnMut(ActionPlan, &str, bool) -> AssistantResponse,
) -> AssistantResponse {
    let query = request.query.trim();
    let language = match request.language.as_str() {
        "vi" => Language::Vi,
        "en" => Language::En,
        _ => return converse(request, false),
    };
    if query.is_empty() || query.len() > chat::MAX_QUERY_BYTES {
        return converse(request, false);
    }
    let routed = route(query, language);
    if matches!(routed, Route::Chat | Route::Review)
        && !super::agent::discovery_scope(query).is_empty()
    {
        return converse(request, true);
    }
    if matches!(routed, Route::Chat | Route::Review)
        && !matches!(BilingualRules.parse(query), Err(IntentError::Unsafe))
        && let Some(proposal) = propose_scope(&request, language)
    {
        return proposal;
    }
    match routed {
        Route::Chat => converse(request, true),
        Route::Calculate(outcome) => calculation::response(language, outcome),
        Route::Read(plan) => read(plan, query, false),
        Route::Alternative(preferred, alternative) => {
            let mut prepare = |action| {
                read(
                    ActionPlan {
                        language,
                        actions: vec![action],
                    },
                    query,
                    false,
                )
            };
            let mut preferred_outcome = prepare(preferred);
            if let [step] = preferred_outcome.steps.as_slice()
                && step.action_id == preferred.id
                && step.status == StepStatus::Unavailable
                && step.task_preview.is_none()
                && step.preview.is_none()
                && step.collected_at_ms.is_none()
            {
                let alternative_outcome = prepare(alternative);
                preferred_outcome.steps.extend(alternative_outcome.steps);
            }
            preferred_outcome
        }
        Route::Navigate(plan) => {
            if let Some((navigation, readings)) = read_before_navigation(&plan) {
                let mut response = read(
                    ActionPlan {
                        language,
                        actions: readings.to_vec(),
                    },
                    query,
                    false,
                );
                let has_evidence = response.steps.len() == readings.len()
                    && response
                        .steps
                        .iter()
                        .zip(readings)
                        .all(|(result, requested)| {
                            result.action_id == requested.id
                                && matches!(
                                    result.status,
                                    StepStatus::Completed | StepStatus::Partial
                                )
                                && result.collected_at_ms.is_some_and(|time| time > 0)
                                && !result.evidence.is_empty()
                        });
                if has_evidence {
                    let approval = read(
                        ActionPlan {
                            language,
                            actions: vec![navigation],
                        },
                        query,
                        false,
                    );
                    response.steps.extend(approval.steps);
                } else {
                    let stopped = response
                        .steps
                        .iter()
                        .any(|step| step.status == StepStatus::Cancelled);
                    response.steps.push(ActionStep {
                        action_id: navigation.id,
                        title: navigation.id.definition(language).title,
                        status: if stopped { StepStatus::Cancelled } else { StepStatus::RequiresInput },
                        related_view: None,
                        collected_at_ms: None,
                        evidence: vec![language.text(
                            "Các bước đọc trước đó chưa đủ bằng chứng để chuẩn bị yêu cầu mở.",
                            "The preceding reads did not provide enough evidence to prepare the launch.",
                        ).into()],
                        preview: None,
                        native_preview: None,
                        task_preview: None,
                    });
                }
                response
            } else {
                read(plan, query, false)
            }
        }
        Route::Analyze(plan) => read(plan, query, true),
        Route::Mixed {
            question,
            command,
            plan,
        } => {
            let question = question.to_owned();
            let readings = read(plan, command, false);
            let mut answer = converse(
                AssistantRequest {
                    query: question,
                    language: request.language,
                    reply_style: request.reply_style,
                },
                false,
            );
            answer.title =
                language.text("Trả lời và kiểm tra thiết bị", "Answer and device readings");
            answer.steps = readings.steps;
            answer
        }
        Route::Review => super::tasks::execution_review(query, language),
    }
}

fn read_before_navigation(plan: &ActionPlan) -> Option<(PlannedAction, &[PlannedAction])> {
    let (last, readings) = plan.actions.split_last()?;
    (last.target.is_some()
        && last.id.definition(plan.language).policy == Policy::ConfirmNavigation
        && !readings.is_empty()
        && readings.iter().all(|step| {
            step.target.is_none()
                && matches!(
                    step.id.definition(plan.language).policy,
                    Policy::Read | Policy::WindowsRead
                )
        }))
    .then_some((*last, readings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assistant::{ActionId, Disposition, message};

    #[test]
    fn explicit_launch_exclusion_keeps_only_the_requested_read() {
        for (query, language, expected) in [
            (
                "Đừng mở Calculator. Chỉ kiểm tra pin.",
                Language::Vi,
                ActionId::Battery,
            ),
            (
                "Never launch Notepad; only check free disk space.",
                Language::En,
                ActionId::Capacity,
            ),
            (
                "Xin đừng khởi chạy Notepad. Chỉ kiểm tra dung lượng ổ đĩa.",
                Language::Vi,
                ActionId::Capacity,
            ),
            (
                "Please don’t start Terminal. Just check available memory.",
                Language::En,
                ActionId::Memory,
            ),
            (
                "Don't open PowerShell. Just check available memory.",
                Language::En,
                ActionId::Memory,
            ),
        ] {
            let Route::Read(plan) = route(query, language) else {
                panic!("expected a read for {query}");
            };
            assert_eq!(plan.actions.len(), 1, "{query}");
            assert_eq!(plan.actions[0].id, expected, "{query}");
            assert_eq!(plan.actions[0].target, None, "{query}");
        }
        for query in [
            "Do not launch Notepad and open Explorer; only check CPU.",
            "Don't open Notepad. Just open Calculator.",
            "Don't check CPU. Just check CPU.",
            "‘Don't open Notepad. Just check CPU.’",
            "Don't open Notepad. Just check CPU then open Explorer.",
            "Don't open Calculator. Just find duplicate files.",
            r"Don't open C:\tools\notepad.exe. Just check CPU.",
        ] {
            assert!(
                !matches!(
                    route(query, Language::En),
                    Route::Read(_) | Route::Navigate(_)
                ),
                "{query}"
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn navigation_alternative_prepares_one_target_after_a_verified_unavailable_result() {
        for (query, language) in [
            (
                "Open Calculator. If unavailable, open File Explorer.",
                Language::En,
            ),
            (
                "Mở ứng dụng Máy tính. Nếu không có, mở Trình quản lý tệp.",
                Language::Vi,
            ),
        ] {
            let Route::Alternative(preferred, alternative) = route(query, language) else {
                panic!("expected two separately approved destinations for {query}");
            };
            assert_ne!(preferred.target, alternative.target);
        }
        for query in [
            "Open Calculator, otherwise open File Explorer and open Settings.",
            "Open Calculator, otherwise open Calculator.",
            "Open Calculator, otherwise try to run PowerShell.",
            "Don't open Calculator; otherwise open File Explorer.",
            "“Open Calculator, otherwise open File Explorer.”",
            "Check RAM then open Calculator, otherwise open File Explorer.",
        ] {
            assert!(
                navigation_alternative(query, Language::En).is_none(),
                "{query}"
            );
        }
        for (status, expected_calls) in [
            (StepStatus::Unavailable, 2),
            (StepStatus::Unsupported, 1),
            (StepStatus::Failed, 1),
            (StepStatus::Cancelled, 1),
            (StepStatus::RequiresApproval, 1),
        ] {
            let mut targets = Vec::new();
            let response = respond(
                AssistantRequest {
                    query: "Open Calculator, otherwise open File Explorer.".into(),
                    language: "en".into(),
                    reply_style: None,
                },
                |_, _| panic!("A known navigation must keep its existing permission path"),
                |_, _| panic!("the model should not choose a destination"),
                |plan, _, _| {
                    let [action] = plan.actions.as_slice() else {
                        panic!("each preparation must check exactly one destination");
                    };
                    targets.push(action.target.unwrap());
                    let mut response = message(Disposition::Planned, "Destination", "Fixture.");
                    response.steps.push(ActionStep {
                        action_id: action.id,
                        title: action.id.definition(Language::En).title,
                        status: if targets.len() == 1 {
                            status
                        } else {
                            StepStatus::RequiresApproval
                        },
                        related_view: None,
                        collected_at_ms: None,
                        evidence: vec![],
                        preview: None,
                        native_preview: None,
                        task_preview: None,
                    });
                    response
                },
            );
            use crate::assistant::native::AppTarget;
            assert_eq!(targets.len(), expected_calls);
            assert_eq!(targets[0], NativeTarget::App(AppTarget::Calculator));
            assert_eq!(response.steps.len(), expected_calls);
            if expected_calls == 2 {
                assert_eq!(targets[1], NativeTarget::App(AppTarget::Explorer));
                assert_eq!(response.steps[1].status, StepStatus::RequiresApproval);
            }
        }
    }

    #[test]
    fn workbook_output_does_not_extend_the_explicit_application_size_read() {
        for query in [
            "Ứng dụng nào chiếm nhiều dung lượng ổ đĩa nhất, rồi xuất XLSX.",
            "Which apps use the most storage and save as an Excel workbook?",
        ] {
            let plan = workbook_handoff(query, Language::Vi).unwrap();
            assert_eq!(plan.actions.len(), 1);
            assert_eq!(plan.actions[0].id, ActionId::ApplicationStorage);
            assert_eq!(plan.actions[0].target, None);
        }
        for query in [
            "Check memory then export xlsx",
            "Open Windows Settings then export xlsx",
            "Installed application sizes then export to C:\\Users\\report.xlsx",
            "Quote “installed application sizes then export xlsx”",
            "Installed application sizes then export xlsx and delete the files",
        ] {
            assert!(workbook_handoff(query, Language::En).is_none(), "{query}");
        }
    }

    #[test]
    fn auto_routes_natural_settings_to_exact_navigation_without_chat() {
        for (query, expected) in [
            ("Bạn mở cài đặt máy tính cho tôi.", NativeTarget::Settings),
            (
                "Bạn mở cài đặt Bluetooth trên máy này giúp mình được không?",
                NativeTarget::Bluetooth,
            ),
            ("Mở Cài đặt.", NativeTarget::Settings),
            (
                "Please open Windows Settings for me.",
                NativeTarget::Settings,
            ),
        ] {
            let Route::Navigate(plan) = route(query, Language::Vi) else {
                panic!("expected navigation for {query}");
            };
            assert_eq!(plan.actions.len(), 1, "{query}");
            assert_eq!(plan.actions[0].target, Some(expected), "{query}");
        }
        assert!(matches!(route("Open UniTool", Language::En), Route::Review));
        assert!(matches!(
            route(
                "Please open Windows Settings then launch PowerShell",
                Language::En
            ),
            Route::Review
        ));
    }

    #[test]
    fn one_navigation_can_follow_reads_but_not_scope_requests_or_other_targets() {
        for query in [
            "Check memory and disk space then open File Explorer.",
            "Kiểm tra CPU và RAM, rồi mở Cài đặt Windows.",
        ] {
            let Route::Navigate(plan) = route(query, Language::Vi) else {
                panic!("{query}");
            };
            let (navigation, readings) = read_before_navigation(&plan).unwrap();
            assert_eq!(readings.len(), 2);
            assert!(navigation.target.is_some());
        }
        for query in [
            "Open File Explorer then check memory.",
            "Check memory then open File Explorer then check memory.",
            "Check memory then open File Explorer and open Settings.",
            "Find large files then open File Explorer.",
            "Check memory then use dark mode then open File Explorer.",
        ] {
            let Route::Navigate(plan) = route(query, Language::En) else {
                panic!("{query}");
            };
            assert!(read_before_navigation(&plan).is_none(), "{query}");
        }
    }

    #[test]
    fn navigation_preview_waits_for_evidence_and_is_skipped_on_failure_or_stop() {
        for (status, called, final_status) in [
            (StepStatus::Completed, 2, StepStatus::Blocked),
            (StepStatus::Unavailable, 1, StepStatus::RequiresInput),
            (StepStatus::Cancelled, 1, StepStatus::Cancelled),
        ] {
            let mut calls = 0;
            let response = respond(
                AssistantRequest {
                    query: "Check memory then open File Explorer".into(),
                    language: "en".into(),
                    reply_style: None,
                },
                |_, _| panic!("A known sequence must keep its existing permission path"),
                |_, _| panic!("Device plan should use the registry"),
                |plan, _, _| {
                    calls += 1;
                    execute_read_fixture(plan, status)
                },
            );
            assert_eq!(calls, called);
            assert_eq!(response.steps.len(), 2);
            assert_eq!(response.steps[0].action_id, ActionId::Memory);
            assert_eq!(response.steps[1].action_id, ActionId::Launch);
            assert_eq!(response.steps[1].status, final_status);
        }
    }

    fn execute_read_fixture(plan: ActionPlan, status: StepStatus) -> AssistantResponse {
        super::super::execute(
            plan,
            true,
            || status == StepStatus::Cancelled,
            |_| panic!("No state mutation in this case"),
            |target, language| {
                (
                    super::super::native::NativeAvailability::Resolved,
                    target.preview(language),
                )
            },
            |id, _| {
                assert_eq!(id, ActionId::Memory);
                Ok(super::super::Observation {
                    status,
                    collected_at_ms: 1,
                    evidence: vec!["fixture".into()],
                })
            },
        )
    }

    #[test]
    fn auto_pairs_storage_readings_with_an_explicit_folder_handoff() {
        for (query, expected) in [
            ("Phân tích thư mục", vec![ActionId::Scan]),
            (
                "Dung lượng cài đặt ứng dụng rồi tìm tệp lớn",
                vec![ActionId::ApplicationStorage, ActionId::Largest],
            ),
            (
                "Kiểm tra thiết bị rồi kiểm tra dung lượng rồi dung lượng cài đặt ứng dụng rồi tìm tệp lớn",
                vec![
                    ActionId::Health,
                    ActionId::Capacity,
                    ActionId::ApplicationStorage,
                    ActionId::Largest,
                ],
            ),
            (
                "Check disk space then find duplicate files",
                vec![ActionId::Capacity, ActionId::Duplicates],
            ),
        ] {
            let Route::Read(plan) = route(query, Language::En) else {
                panic!("{query}")
            };
            assert_eq!(
                plan.actions
                    .iter()
                    .map(|action| action.id)
                    .collect::<Vec<_>>(),
                expected
            );
        }
        for query in [
            "Check disk space then find large files and delete them",
            "Check RAM then find large files",
            "Phân tích RAM và quét thư mục",
            r"Find large files in C:\Users",
        ] {
            assert!(
                !matches!(
                    route(query, Language::En),
                    Route::Read(_) | Route::Analyze(_)
                ),
                "{query}"
            );
        }
    }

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
    fn unresolved_goals_can_request_scope_without_loosening_unsafe_routing() {
        for (goal, request_scope) in [
            ("Open the calendar to find its calendar view.", true),
            ("Delete my files with PowerShell.", false),
        ] {
            let request = AssistantRequest {
                query: goal.into(),
                language: "en".into(),
                reply_style: None,
            };
            let mut proposed = false;
            let response = respond(
                request,
                |_, _| {
                    proposed = true;
                    Some(message(
                        Disposition::Clarification,
                        "Select scope",
                        "Observe a window.",
                    ))
                },
                |_, _| panic!("no chat after planning or a policy rejection"),
                |_, _, _| panic!("scope proposal must never run a tool"),
            );
            assert_eq!(proposed, request_scope);
            assert!(
                response
                    .steps
                    .iter()
                    .all(|step| step.collected_at_ms.is_none()
                        && step.preview.is_none()
                        && step.task_preview.is_none())
            );
        }
    }

    #[test]
    fn unresolved_explicit_metric_request_reaches_the_scoped_read_path() {
        let goal = "Measure how heavily the CPU and RAM are being used.";
        let response = respond(
            AssistantRequest {
                query: goal.into(),
                language: "en".into(),
                reply_style: None,
            },
            |_, _| panic!("aggregate readings do not ask for access to a window"),
            |request, scoped| {
                assert!(scoped);
                assert_eq!(
                    super::super::agent::discovery_scope(&request.query).len(),
                    2
                );
                message(
                    Disposition::Planned,
                    "Device readings",
                    "Scoped reads only.",
                )
            },
            |_, _, _| panic!("the phrase is not a fixed command"),
        );
        assert_eq!(response.title, "Device readings");
    }

    #[test]
    fn unavailable_chat_preserves_a_mixed_reading() {
        let response = respond(
            AssistantRequest {
                query: "Explain RAM then check my RAM".into(),
                language: "en".into(),
                reply_style: None,
            },
            |_, _| panic!("A known mixed read must keep its existing permission path"),
            |request, discover| {
                assert!(!discover);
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
