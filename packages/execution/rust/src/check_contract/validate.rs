//! Parsing and structural validation for check contracts, eval suites, and verdicts.
//! Produces named refusal codes (`check-kind-unknown`, `check-field-missing`, `check-id-duplicate`,
//! `suite-k-invalid`) without interpolating any untrusted field into shell strings.

use super::types::{
    AssertionSpec, CaseContractRef, CheckContract, CheckContractError, CheckDef, CheckKind,
    CheckParams, CheckVerdict, CommandRun, EvalCase, EvalSuite, FailurePolicy, JsonPathSpec,
    OnExhausted, OnMissingEvidence, RubricDimension, Severity, StateAdapter, SuiteKind,
    VerdictStatus,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub fn parse_check_contract(
    origin: &str,
    text: &str,
    require_id: bool,
) -> Result<CheckContract, CheckContractError> {
    let value: Value = serde_json::from_str(text).map_err(|e| CheckContractError::Parse {
        origin: origin.to_owned(),
        message: e.to_string(),
    })?;
    validate_check_contract_value(origin, &value, require_id)
}

pub fn parse_eval_suite(origin: &str, text: &str) -> Result<EvalSuite, CheckContractError> {
    let value: Value = serde_json::from_str(text).map_err(|e| CheckContractError::Parse {
        origin: origin.to_owned(),
        message: e.to_string(),
    })?;
    validate_eval_suite_value(origin, &value)
}

pub fn validate_check_contract_value(
    origin: &str,
    value: &Value,
    require_id: bool,
) -> Result<CheckContract, CheckContractError> {
    let obj = expect_object(value, origin, "$")?;
    let id = if require_id {
        Some(require_non_empty_string(obj, "id", origin, "id")?)
    } else {
        optional_non_empty_string(obj, "id", origin, "id")?
    };

    let checks_val = require_field(obj, "checks", origin, "checks")?;
    let checks_arr = checks_val.as_array().ok_or_else(|| missing(origin, "checks", "expected array"))?;
    if checks_arr.is_empty() {
        return Err(missing(origin, "checks", "must contain at least one check"));
    }

    let mut checks = Vec::with_capacity(checks_arr.len());
    let mut seen_ids = BTreeSet::new();
    for (idx, item) in checks_arr.iter().enumerate() {
        let prefix = format!("checks[{idx}]");
        let check = validate_check(item, origin, &prefix)?;
        if !seen_ids.insert(check.id.clone()) {
            return Err(CheckContractError::CheckIdDuplicate {
                origin: origin.to_owned(),
                scope: "check",
                id: check.id,
            });
        }
        checks.push(check);
    }

    let policy_val = require_field(obj, "policy", origin, "policy")?;
    let policy = validate_policy(policy_val, origin, "policy")?;

    Ok(CheckContract { id, checks, policy })
}

pub fn validate_eval_suite_value(
    origin: &str,
    value: &Value,
) -> Result<EvalSuite, CheckContractError> {
    let obj = expect_object(value, origin, "$")?;
    let id = require_non_empty_string(obj, "id", origin, "id")?;

    let kind_raw = require_non_empty_string(obj, "kind", origin, "kind")?;
    let kind = SuiteKind::parse(&kind_raw).ok_or_else(|| CheckContractError::CheckKindUnknown {
        origin: origin.to_owned(),
        what: "suite",
        path: "kind".to_owned(),
        kind: kind_raw,
    })?;

    let subjects_val = require_field(obj, "subjects", origin, "subjects")?;
    let subjects_arr = subjects_val
        .as_array()
        .ok_or_else(|| missing(origin, "subjects", "expected array"))?;
    let mut subjects = Vec::with_capacity(subjects_arr.len());
    for (idx, item) in subjects_arr.iter().enumerate() {
        let path = format!("subjects[{idx}]");
        let glob = expect_non_empty_string(item, origin, &path)?;
        ensure_repo_relative(&glob, origin, &path)?;
        subjects.push(glob);
    }

    let k_val = require_field(obj, "k", origin, "k")?;
    let k_u64 = k_val.as_u64().ok_or_else(|| CheckContractError::SuiteKInvalid {
        origin: origin.to_owned(),
        field: "k",
        detail: format!("expected positive integer, got {k_val}"),
    })?;
    let k = u32::try_from(k_u64)
        .ok()
        .filter(|&v| v >= 1)
        .ok_or_else(|| CheckContractError::SuiteKInvalid {
            origin: origin.to_owned(),
            field: "k",
            detail: format!("k must be >= 1 and fit in u32, got {k_u64}"),
        })?;

    let pass_k_val = require_field(obj, "passK", origin, "passK")?;
    let pass_k = pass_k_val
        .as_f64()
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
        .ok_or_else(|| CheckContractError::SuiteKInvalid {
            origin: origin.to_owned(),
            field: "passK",
            detail: format!("passK must be a finite number in 0..=1, got {pass_k_val}"),
        })?;

    let cases_val = require_field(obj, "cases", origin, "cases")?;
    let cases_arr = cases_val
        .as_array()
        .ok_or_else(|| missing(origin, "cases", "expected array"))?;
    if cases_arr.is_empty() {
        return Err(missing(origin, "cases", "must contain at least one case"));
    }

    let mut cases = Vec::with_capacity(cases_arr.len());
    let mut seen_case_ids = BTreeSet::new();
    for (idx, item) in cases_arr.iter().enumerate() {
        let prefix = format!("cases[{idx}]");
        let case = validate_case(item, origin, &prefix)?;
        if !seen_case_ids.insert(case.id.clone()) {
            return Err(CheckContractError::CheckIdDuplicate {
                origin: origin.to_owned(),
                scope: "case",
                id: case.id,
            });
        }
        cases.push(case);
    }

    Ok(EvalSuite {
        id,
        kind,
        subjects,
        k,
        pass_k,
        cases,
    })
}

pub fn validate_verdict_value(
    origin: &str,
    value: &Value,
) -> Result<CheckVerdict, CheckContractError> {
    let obj = expect_object(value, origin, "$")?;
    let verdict_raw = require_non_empty_string(obj, "verdict", origin, "verdict")?;
    let verdict = VerdictStatus::parse(&verdict_raw)
        .ok_or_else(|| missing(origin, "verdict", &format!("unknown verdict '{verdict_raw}'")))?;
    let expected = require_field(obj, "expected", origin, "expected")?.clone();
    if expected.is_null() {
        return Err(missing(origin, "expected", "must not be null"));
    }
    let observed = require_field(obj, "observed", origin, "observed")?.clone();
    let evidence = require_field(obj, "evidence", origin, "evidence")?.clone();
    let severity_raw = require_non_empty_string(obj, "severity", origin, "severity")?;
    let severity = Severity::parse(&severity_raw)
        .ok_or_else(|| missing(origin, "severity", &format!("unknown severity '{severity_raw}'")))?;
    let hint_val = require_field(obj, "hint", origin, "hint")?;
    let hint = match hint_val {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        _ => return Err(missing(origin, "hint", "expected string or null")),
    };
    let reason = optional_non_empty_string(obj, "reason", origin, "reason")?;
    if verdict == VerdictStatus::NotApplicable && reason.is_none() {
        return Err(missing(
            origin,
            "reason",
            "reason is required when verdict is not-applicable",
        ));
    }
    Ok(CheckVerdict {
        verdict,
        expected,
        observed,
        evidence,
        severity,
        hint,
        reason,
    })
}

fn validate_case(
    value: &Value,
    origin: &str,
    prefix: &str,
) -> Result<EvalCase, CheckContractError> {
    let obj = expect_object(value, origin, prefix)?;
    let id = require_non_empty_string(obj, "id", origin, &format!("{prefix}.id"))?;
    let prompt = require_non_empty_string(obj, "prompt", origin, &format!("{prefix}.prompt"))?;
    let fixture = optional_non_empty_string(obj, "fixture", origin, &format!("{prefix}.fixture"))?;
    if let Some(ref f) = fixture {
        ensure_repo_relative(f, origin, &format!("{prefix}.fixture"))?;
    }
    let should_trigger = optional_bool(obj, "shouldTrigger", origin, &format!("{prefix}.shouldTrigger"))?;
    let hard_gate = require_bool(obj, "hardGate", origin, &format!("{prefix}.hardGate"))?;

    let contract_path = format!("{prefix}.contract");
    let contract_val = require_field(obj, "contract", origin, &contract_path)?;
    let contract = match contract_val {
        Value::String(s) => {
            if s.trim().is_empty() {
                return Err(missing(origin, &contract_path, "contract id must not be blank"));
            }
            CaseContractRef::Id(s.clone())
        }
        Value::Object(_) => {
            CaseContractRef::Inline(validate_check_contract_value(origin, contract_val, false)?)
        }
        _ => {
            return Err(missing(
                origin,
                &contract_path,
                "expected check contract id string or inline contract object",
            ))
        }
    };

    const KNOWN: &[&str] = &[
        "id",
        "prompt",
        "fixture",
        "shouldTrigger",
        "contract",
        "hardGate",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }

    Ok(EvalCase {
        id,
        prompt,
        fixture,
        should_trigger,
        contract,
        hard_gate,
        extra,
    })
}

fn validate_policy(
    value: &Value,
    origin: &str,
    prefix: &str,
) -> Result<FailurePolicy, CheckContractError> {
    let obj = expect_object(value, origin, prefix)?;
    let rounds_path = format!("{prefix}.repairRounds");
    let rounds_val = require_field(obj, "repairRounds", origin, &rounds_path)?;
    let rounds_u64 = rounds_val
        .as_u64()
        .ok_or_else(|| missing(origin, &rounds_path, "expected non-negative integer"))?;
    let repair_rounds = u32::try_from(rounds_u64)
        .map_err(|_| missing(origin, &rounds_path, "repairRounds exceeds u32"))?;

    let exhausted_path = format!("{prefix}.onExhausted");
    let exhausted_raw = require_non_empty_string(obj, "onExhausted", origin, &exhausted_path)?;
    let on_exhausted = OnExhausted::parse(&exhausted_raw).ok_or_else(|| {
        missing(
            origin,
            &exhausted_path,
            &format!("expected 'escalate' or 'fail', got '{exhausted_raw}'"),
        )
    })?;

    let missing_ev_path = format!("{prefix}.onMissingEvidence");
    let missing_ev_raw =
        require_non_empty_string(obj, "onMissingEvidence", origin, &missing_ev_path)?;
    let on_missing_evidence = OnMissingEvidence::parse(&missing_ev_raw).ok_or_else(|| {
        missing(
            origin,
            &missing_ev_path,
            &format!("expected 'inconclusive', got '{missing_ev_raw}'"),
        )
    })?;

    Ok(FailurePolicy {
        repair_rounds,
        on_exhausted,
        on_missing_evidence,
    })
}

fn validate_check(
    value: &Value,
    origin: &str,
    prefix: &str,
) -> Result<CheckDef, CheckContractError> {
    let obj = expect_object(value, origin, prefix)?;
    let id = require_non_empty_string(obj, "id", origin, &format!("{prefix}.id"))?;
    let kind_path = format!("{prefix}.kind");
    let kind_raw = require_non_empty_string(obj, "kind", origin, &kind_path)?;
    let kind = CheckKind::parse(&kind_raw).ok_or_else(|| CheckContractError::CheckKindUnknown {
        origin: origin.to_owned(),
        what: "check",
        path: kind_path,
        kind: kind_raw,
    })?;
    let required = require_bool(obj, "required", origin, &format!("{prefix}.required"))?;
    let severity_path = format!("{prefix}.severity");
    let severity_raw = require_non_empty_string(obj, "severity", origin, &severity_path)?;
    let severity = Severity::parse(&severity_raw).ok_or_else(|| {
        missing(
            origin,
            &severity_path,
            &format!("expected low|medium|high|critical, got '{severity_raw}'"),
        )
    })?;
    let hard_gate = require_bool(obj, "hardGate", origin, &format!("{prefix}.hardGate"))?;
    let params_path = format!("{prefix}.params");
    let params_val = require_field(obj, "params", origin, &params_path)?;
    let params = validate_params(kind, params_val, origin, &params_path)?;

    Ok(CheckDef {
        id,
        kind,
        params,
        required,
        severity,
        hard_gate,
    })
}

fn validate_params(
    kind: CheckKind,
    value: &Value,
    origin: &str,
    prefix: &str,
) -> Result<CheckParams, CheckContractError> {
    let obj = expect_object(value, origin, prefix)?;
    match kind {
        CheckKind::Command => {
            let run = validate_command_run(
                require_field(obj, "run", origin, &format!("{prefix}.run"))?,
                origin,
                &format!("{prefix}.run"),
            )?;
            let timeout_ms = require_positive_u64(
                obj,
                "timeoutMs",
                origin,
                &format!("{prefix}.timeoutMs"),
            )?;
            let verdict_json = optional_bool(
                obj,
                "verdictJson",
                origin,
                &format!("{prefix}.verdictJson"),
            )?
            .unwrap_or(false);
            Ok(CheckParams::Command {
                run,
                timeout_ms,
                verdict_json,
            })
        }
        CheckKind::Assert => {
            let artifact = require_non_empty_string(
                obj,
                "artifact",
                origin,
                &format!("{prefix}.artifact"),
            )?;
            let target = validate_assertion_spec(obj, origin, prefix)?;
            Ok(CheckParams::Assert { artifact, target })
        }
        CheckKind::Trace => {
            let has_any = obj.contains_key("mustCall")
                || obj.contains_key("mustNotCall")
                || obj.contains_key("writesWithin");
            if !has_any {
                return Err(missing(
                    origin,
                    prefix,
                    "trace params require at least one of mustCall, mustNotCall, writesWithin",
                ));
            }
            let must_call = optional_string_list(obj, "mustCall", origin, prefix)?;
            let must_not_call = optional_string_list(obj, "mustNotCall", origin, prefix)?;
            let writes_within = optional_string_list(obj, "writesWithin", origin, prefix)?;
            Ok(CheckParams::Trace {
                must_call,
                must_not_call,
                writes_within,
            })
        }
        CheckKind::State => {
            let adapter_path = format!("{prefix}.adapter");
            let adapter_val = require_field(obj, "adapter", origin, &adapter_path)?;
            let adapter = match adapter_val {
                Value::String(_) | Value::Array(_) => {
                    StateAdapter::Command(validate_command_run(adapter_val, origin, &adapter_path)?)
                }
                Value::Object(map) => {
                    let run = validate_command_run(
                        require_field(map, "run", origin, &format!("{adapter_path}.run"))?,
                        origin,
                        &format!("{adapter_path}.run"),
                    )?;
                    let timeout_ms = optional_positive_u64(
                        map,
                        "timeoutMs",
                        origin,
                        &format!("{adapter_path}.timeoutMs"),
                    )?;
                    StateAdapter::Detailed { run, timeout_ms }
                }
                _ => return Err(missing(origin, &adapter_path, "expected command or adapter object")),
            };
            let timeout_ms = optional_positive_u64(
                obj,
                "timeoutMs",
                origin,
                &format!("{prefix}.timeoutMs"),
            )?;
            let assertion_path = format!("{prefix}.assertion");
            let assertion_val = require_field(obj, "assertion", origin, &assertion_path)?;
            let assertion_obj = expect_object(assertion_val, origin, &assertion_path)?;
            let assertion = validate_assertion_spec(assertion_obj, origin, &assertion_path)?;
            Ok(CheckParams::State {
                adapter,
                timeout_ms,
                assertion,
            })
        }
        CheckKind::Judge => {
            let rubric_path = format!("{prefix}.rubric");
            let rubric_val = require_field(obj, "rubric", origin, &rubric_path)?;
            let rubric_arr = rubric_val
                .as_array()
                .ok_or_else(|| missing(origin, &rubric_path, "expected array"))?;
            if rubric_arr.is_empty() {
                return Err(missing(origin, &rubric_path, "must contain at least one dimension"));
            }
            let mut rubric = Vec::with_capacity(rubric_arr.len());
            for (idx, item) in rubric_arr.iter().enumerate() {
                let item_path = format!("{rubric_path}[{idx}]");
                match item {
                    Value::String(s) if !s.trim().is_empty() => {
                        rubric.push(RubricDimension::Name(s.clone()))
                    }
                    Value::Object(map) if !map.is_empty() => {
                        rubric.push(RubricDimension::Structured(map.clone()))
                    }
                    _ => {
                        return Err(missing(
                            origin,
                            &item_path,
                            "rubric dimension must be a non-empty string or non-empty object",
                        ))
                    }
                }
            }
            let allow_unknown_path = format!("{prefix}.allowUnknown");
            let allow_unknown = require_bool(obj, "allowUnknown", origin, &allow_unknown_path)?;
            if !allow_unknown {
                return Err(missing(
                    origin,
                    &allow_unknown_path,
                    "judge checks require allowUnknown: true",
                ));
            }
            Ok(CheckParams::Judge {
                rubric,
                allow_unknown,
            })
        }
        CheckKind::Human => {
            let question = require_non_empty_string(
                obj,
                "question",
                origin,
                &format!("{prefix}.question"),
            )?;
            Ok(CheckParams::Human { question })
        }
    }
}

fn validate_assertion_spec(
    obj: &Map<String, Value>,
    origin: &str,
    prefix: &str,
) -> Result<AssertionSpec, CheckContractError> {
    let has_schema = obj.get("schema").is_some_and(|v| !v.is_null());
    let has_regex = obj.get("regex").is_some_and(|v| !v.is_null());
    let has_json_path = obj.get("jsonPath").is_some_and(|v| !v.is_null());
    let count = usize::from(has_schema) + usize::from(has_regex) + usize::from(has_json_path);
    if count == 0 {
        return Err(missing(
            origin,
            prefix,
            "expected exactly one of schema, regex, jsonPath",
        ));
    }
    if count > 1 {
        return Err(missing(
            origin,
            prefix,
            "schema, regex, and jsonPath are mutually exclusive",
        ));
    }
    if let Some(schema) = obj.get("schema").filter(|v| !v.is_null()) {
        let valid = match schema {
            Value::Object(_) => true,
            Value::String(s) => !s.trim().is_empty(),
            _ => false,
        };
        if !valid {
            return Err(missing(
                origin,
                &format!("{prefix}.schema"),
                "schema must be an object or non-empty string",
            ));
        }
        return Ok(AssertionSpec::Schema(schema.clone()));
    }
    if let Some(regex_val) = obj.get("regex").filter(|v| !v.is_null()) {
        let regex = expect_non_empty_string(regex_val, origin, &format!("{prefix}.regex"))?;
        return Ok(AssertionSpec::Regex(regex));
    }
    let jp_path = format!("{prefix}.jsonPath");
    let jp_val = obj.get("jsonPath").expect("checked count == 1");
    let jp = match jp_val {
        Value::String(_) => JsonPathSpec::Path(expect_non_empty_string(jp_val, origin, &jp_path)?),
        Value::Object(map) => {
            let path = require_non_empty_string(map, "path", origin, &format!("{jp_path}.path"))?;
            let equals = map.get("equals").cloned();
            let exists = optional_bool(map, "exists", origin, &format!("{jp_path}.exists"))?;
            let matches = optional_non_empty_string(map, "matches", origin, &format!("{jp_path}.matches"))?;
            JsonPathSpec::Query {
                path,
                equals,
                exists,
                matches,
            }
        }
        _ => return Err(missing(origin, &jp_path, "expected string or object with path")),
    };
    Ok(AssertionSpec::JsonPath(jp))
}

fn validate_command_run(
    value: &Value,
    origin: &str,
    path: &str,
) -> Result<CommandRun, CheckContractError> {
    match value {
        Value::String(s) => {
            if s.trim().is_empty() {
                return Err(missing(origin, path, "command must not be blank"));
            }
            Ok(CommandRun::Shell(s.clone()))
        }
        Value::Array(items) => {
            if items.is_empty() {
                return Err(missing(origin, path, "command argv must not be empty"));
            }
            let mut argv = Vec::with_capacity(items.len());
            for (idx, item) in items.iter().enumerate() {
                argv.push(expect_non_empty_string(item, origin, &format!("{path}[{idx}]"))?);
            }
            Ok(CommandRun::Argv(argv))
        }
        _ => Err(missing(origin, path, "expected command string or argv array")),
    }
}

fn ensure_repo_relative(raw: &str, origin: &str, path: &str) -> Result<(), CheckContractError> {
    if raw.starts_with('/') || Path::new(raw).is_absolute() {
        return Err(missing(
            origin,
            path,
            &format!("path must be repo-relative, got '{raw}'"),
        ));
    }
    if raw.split('/').any(|seg| seg == "..") {
        return Err(missing(
            origin,
            path,
            &format!("path must not contain '..', got '{raw}'"),
        ));
    }
    Ok(())
}

fn missing(origin: &str, path: &str, detail: &str) -> CheckContractError {
    CheckContractError::CheckFieldMissing {
        origin: origin.to_owned(),
        path: path.to_owned(),
        detail: detail.to_owned(),
    }
}

fn expect_object<'a>(
    value: &'a Value,
    origin: &str,
    path: &str,
) -> Result<&'a Map<String, Value>, CheckContractError> {
    value
        .as_object()
        .ok_or_else(|| missing(origin, path, "expected JSON object"))
}

fn require_field<'a>(
    obj: &'a Map<String, Value>,
    key: &str,
    origin: &str,
    path: &str,
) -> Result<&'a Value, CheckContractError> {
    obj.get(key)
        .ok_or_else(|| missing(origin, path, "required field is missing"))
}

fn expect_non_empty_string(
    value: &Value,
    origin: &str,
    path: &str,
) -> Result<String, CheckContractError> {
    match value.as_str() {
        Some(s) if !s.trim().is_empty() => Ok(s.to_owned()),
        Some(_) => Err(missing(origin, path, "must be a non-empty string")),
        None => Err(missing(origin, path, "expected string")),
    }
}

fn require_non_empty_string(
    obj: &Map<String, Value>,
    key: &str,
    origin: &str,
    path: &str,
) -> Result<String, CheckContractError> {
    let val = require_field(obj, key, origin, path)?;
    expect_non_empty_string(val, origin, path)
}

fn optional_non_empty_string(
    obj: &Map<String, Value>,
    key: &str,
    origin: &str,
    path: &str,
) -> Result<Option<String>, CheckContractError> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(val) => expect_non_empty_string(val, origin, path).map(Some),
    }
}

fn require_bool(
    obj: &Map<String, Value>,
    key: &str,
    origin: &str,
    path: &str,
) -> Result<bool, CheckContractError> {
    let val = require_field(obj, key, origin, path)?;
    val.as_bool()
        .ok_or_else(|| missing(origin, path, "expected boolean"))
}

fn optional_bool(
    obj: &Map<String, Value>,
    key: &str,
    origin: &str,
    path: &str,
) -> Result<Option<bool>, CheckContractError> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(missing(origin, path, "expected boolean")),
    }
}

fn require_positive_u64(
    obj: &Map<String, Value>,
    key: &str,
    origin: &str,
    path: &str,
) -> Result<u64, CheckContractError> {
    let val = require_field(obj, key, origin, path)?;
    val.as_u64()
        .filter(|&v| v >= 1)
        .ok_or_else(|| missing(origin, path, "expected positive integer"))
}

fn optional_positive_u64(
    obj: &Map<String, Value>,
    key: &str,
    origin: &str,
    path: &str,
) -> Result<Option<u64>, CheckContractError> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(val) => val
            .as_u64()
            .filter(|&v| v >= 1)
            .map(Some)
            .ok_or_else(|| missing(origin, path, "expected positive integer")),
    }
}

fn optional_string_list(
    obj: &Map<String, Value>,
    key: &str,
    origin: &str,
    prefix: &str,
) -> Result<Vec<String>, CheckContractError> {
    let path = format!("{prefix}.{key}");
    match obj.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(idx, item)| expect_non_empty_string(item, origin, &format!("{path}[{idx}]")))
            .collect(),
        Some(_) => Err(missing(origin, &path, "expected array of strings")),
    }
}
