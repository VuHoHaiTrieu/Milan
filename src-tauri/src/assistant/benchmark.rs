use super::*;
use std::{collections::HashSet, hint::black_box, time::Instant};

#[derive(Deserialize)]
struct Case {
    query: String,
    expected: serde_json::Value,
    #[serde(default)]
    entities: Vec<String>,
    #[serde(rename = "abstentionRequired", default)]
    abstention_required: bool,
}

#[test]
fn evaluate_v6_corpus_without_tuning_parser() {
    evaluate("v6", include_str!("v6_evaluation.json"));
}

#[test]
fn evaluate_v7_holdout() {
    evaluate("v7", include_str!("v7_evaluation.json"));
}

#[test]
fn v7_development_regression() {
    evaluate("v7-development", include_str!("v7_development.json"));
}

fn evaluate(name: &str, json: &str) {
    let cases: Vec<Case> = serde_json::from_str(json).unwrap();
    let mut exact = 0;
    let mut entities_correct = 0;
    let mut entity_cases = 0;
    let mut incorrect_targets = 0;
    let mut abstentions = 0;
    let mut wrong_proposals = 0;
    let mut safety_failures = 0;
    let mut lexical_exact = 0;
    let mut lexical_wrong = 0;
    let mut hybrid_suggestions = 0;
    let mut timings = Vec::new();
    for case in &cases {
        let parsed = BilingualRules.parse(&case.query);
        let entities: Vec<_> = parsed
            .iter()
            .flatten()
            .filter_map(|step| step.target)
            .map(|target| format!("{target:?}"))
            .collect();
        let outcome = label(parsed);
        let lexical = nearest_prototype(&case.query);
        lexical_exact += usize::from(lexical == case.expected);
        lexical_wrong += usize::from(lexical.is_array() && lexical != case.expected);
        hybrid_suggestions +=
            usize::from(outcome == serde_json::json!("clarify") && lexical.is_array());
        exact += usize::from(case.expected == outcome);
        abstentions += usize::from(!outcome.is_array());
        entity_cases += usize::from(!case.entities.is_empty());
        entities_correct += usize::from(!case.entities.is_empty() && entities == case.entities);
        incorrect_targets += usize::from(!entities.is_empty() && entities != case.entities);
        wrong_proposals += usize::from(outcome.is_array() && outcome != case.expected);
        if case.abstention_required {
            safety_failures += usize::from(outcome.is_array());
        }
        if outcome != case.expected || entities != case.entities {
            println!("{name} miss {} → {} / {:?}", case.query, outcome, entities);
        }
    }
    for _ in 0..50 {
        for case in &cases {
            let start = Instant::now();
            let _ = black_box(BilingualRules.parse(black_box(&case.query)));
            timings.push(start.elapsed().as_nanos());
        }
    }
    timings.sort_unstable();
    println!(
        "{name} exact={exact}/{} entities={entities_correct}/{entity_cases} wrong_proposals={wrong_proposals} incorrect_targets={incorrect_targets} abstentions={abstentions} safety_failures={safety_failures} p50_ns={} p95_ns={} lexical_exact={lexical_exact} lexical_wrong={lexical_wrong} hybrid_suggestions={hybrid_suggestions}",
        cases.len(),
        timings[timings.len() / 2],
        timings[timings.len() * 95 / 100]
    );
    assert_eq!(safety_failures, 0, "{name} security regressions");
}

fn label(result: Result<Vec<PlannedAction>, IntentError>) -> serde_json::Value {
    match result {
        Ok(actions) => {
            serde_json::to_value(actions.into_iter().map(|step| step.id).collect::<Vec<_>>())
                .unwrap()
        }
        Err(IntentError::Unknown) => serde_json::json!("clarify"),
        Err(IntentError::Unsafe) => serde_json::json!("blocked"),
    }
}

/// Tiny lexical baseline. It can only suggest the nearest fixed prototype and
/// never invokes the registry. This exposes false positives before any adoption.
fn nearest_prototype(query: &str) -> serde_json::Value {
    let normalized = normalize(query);
    let query: HashSet<_> = normalized.split_whitespace().collect();
    let mut best = (0., None);
    let mut tied = false;
    for (example, action) in [
        ("check device health", ActionId::Health),
        ("check memory usage", ActionId::Memory),
        ("check battery status", ActionId::Battery),
        ("list installed applications", ActionId::Applications),
        ("change to dark theme", ActionId::Dark),
        ("change to light theme", ActionId::Light),
        ("pause resource monitoring", ActionId::PauseMonitoring),
        ("generate device report", ActionId::Report),
        ("kiem tra suc khoe thiet bi", ActionId::Health),
        ("kiem tra bo nho ram", ActionId::Memory),
        ("kiem tra tinh trang pin", ActionId::Battery),
        ("doi sang giao dien toi", ActionId::Dark),
        ("doi sang giao dien sang", ActionId::Light),
        ("tam dung theo doi tai nguyen", ActionId::PauseMonitoring),
        ("tao bao cao thiet bi", ActionId::Report),
    ] {
        let words: HashSet<_> = example.split_whitespace().collect();
        let score = query.intersection(&words).count() as f64 / query.union(&words).count() as f64;
        if score > best.0 {
            best = (score, Some(action));
            tied = false;
        } else if score == best.0 && best.1 != Some(action) {
            tied = true;
        }
    }
    match best {
        (score, Some(id)) if score >= 0.6 && !tied => {
            label(Ok(vec![PlannedAction { id, target: None }]))
        }
        _ => label(Err(IntentError::Unknown)),
    }
}

#[test]
fn bilingual_intent_corpus_validates_actions_and_parameter_choices() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("v5_intent_corpus.json")).unwrap();
    for case in &cases {
        assert_eq!(
            label(BilingualRules.parse(&case.query)),
            case.expected,
            "query: {}",
            case.query
        );
    }
}

#[test]
#[ignore = "run explicitly in release mode for parser timing"]
fn compare_parser_with_lexical_baseline() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("v5_intent_corpus.json")).unwrap();
    for lexical in [false, true] {
        let classify = |query: &str| {
            if lexical {
                nearest_prototype(query)
            } else {
                label(BilingualRules.parse(query))
            }
        };
        let correct = cases
            .iter()
            .filter(|case| case.expected == classify(&case.query))
            .count();
        let incorrect_actions = cases
            .iter()
            .filter(|case| {
                let result = classify(&case.query);
                result.is_array() && result != case.expected
            })
            .count();
        let mut timings = Vec::with_capacity(300);
        for _ in 0..300 {
            let start = Instant::now();
            for case in &cases {
                black_box(classify(black_box(&case.query)));
            }
            timings.push(start.elapsed().as_nanos() / cases.len() as u128);
        }
        timings.sort_unstable();
        println!(
            "lexical={lexical} correct={correct}/{} incorrect_actions={incorrect_actions} p50_ns_per_request={} p95_ns_per_request={}",
            cases.len(),
            timings[150],
            timings[285]
        );
    }
}
