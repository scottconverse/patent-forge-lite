//! The words the window uses for "which model answers", and the mechanics of the
//! discovered-model picker.
//!
//! Nothing here routes, authorises or predicts. It turns recorded facts into labels: a
//! `ProviderSnapshot` kind and model, a discovered model's locality, the operator's pending
//! text, and the checkpoints a run actually wrote. Keeping the wording in one place means the
//! picker, the Setup panel and the run ledger cannot disagree, and it is testable without a
//! window or a provider.

use pfl_domain::{ExecutionLocation, ProviderSnapshot};

/// Rows the Setup picker shows at once. The list itself scrolls, so this is the visible
/// height, not a limit on what can be picked.
pub const PICKER_ROWS: usize = 8;

/// A safety bound on how many rows are drawn at all. Far above any real runtime's inventory,
/// so the count line only mentions it for a pathological listing.
pub const PICKER_RENDER_CAP: usize = 200;

/// Where a discovered model would run, as the runtime reported it.
///
/// Mirrors `pfl_workflow::local_discovery::ModelLocality`; `Unknown` is the window's own
/// state for "no listing reported this name" (for example a model typed by hand), and is
/// never used for a model the runtime described.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locality {
    /// The current checks allow this model on this machine.
    Local,
    /// The runtime tagged this model as cloud.
    Cloud,
    /// The runtime could not confirm where this model runs.
    Unverified,
    /// No listing covered this model.
    Unknown,
}

impl Locality {
    /// The short tag drawn beside a model name.
    pub fn tag(self) -> &'static str {
        match self {
            Locality::Local => "Local · allowed by current checks",
            Locality::Cloud => "Cloud · blocked in Local mode",
            Locality::Unverified => "Unverified · blocked in Local mode",
            Locality::Unknown => "Locality not reported",
        }
    }

    /// The sentence shown where there is room to explain the tag.
    pub fn note(self) -> &'static str {
        match self {
            Locality::Local => {
                "The current checks allow this model on this machine. Each adapter reports its own checks, so this is not a per-model verification and not an end-to-end guarantee."
            }
            Locality::Cloud => {
                "The runtime tagged this model as cloud. Local mode refuses it, so it is not an on-machine choice."
            }
            Locality::Unverified => {
                "The runtime could not confirm where this model runs. Local mode refuses it."
            }
            Locality::Unknown => {
                "No listing reported this model's locality. It is not verified either way."
            }
        }
    }

    /// True when Local mode must not treat this entry as ready.
    pub fn blocked_in_local(self) -> bool {
        matches!(self, Locality::Cloud | Locality::Unverified)
    }

    /// True when picking this entry is offered at all.
    pub fn selectable(self) -> bool {
        !self.blocked_in_local()
    }

    /// A truthful, non-claiming short word for accessibility labels.
    pub fn word(self) -> &'static str {
        match self {
            Locality::Local => "local",
            Locality::Cloud => "cloud",
            Locality::Unverified => "unverified",
            Locality::Unknown => "locality not reported",
        }
    }
}

/// The word for where a recorded provider sent its request. The classification itself comes
/// from `pfl_domain::ExecutionLocation`, so the window cannot invent a different answer than
/// the run record carries.
pub fn location_word(location: ExecutionLocation) -> &'static str {
    match location {
        ExecutionLocation::Local => "Local",
        ExecutionLocation::Cloud => "Cloud",
        ExecutionLocation::Replay => "Replay",
        ExecutionLocation::Unverified => "Not recorded",
    }
}

/// The tag for a provider as a historical record states it. Deliberately "Recorded route":
/// an old record cannot prove what answered. An unrecognised provider kind decodes as Replay,
/// and a run written before provider stamping keeps only its first allowed route, so no
/// locality or "no live inference" claim may be read into these words.
pub fn location_tag(location: ExecutionLocation) -> &'static str {
    match location {
        ExecutionLocation::Local => "Recorded route: Local",
        ExecutionLocation::Cloud => "Recorded route: Cloud / off-device",
        ExecutionLocation::Replay => "Recorded route: Replay",
        ExecutionLocation::Unverified => "Route not recorded",
    }
}

/// The tag for the mode this window is configured to start under, which is a promise about
/// the configured route rather than a record of what answered. Only here may Replay say it
/// runs no live model.
pub fn route_tag(location: ExecutionLocation) -> &'static str {
    match location {
        ExecutionLocation::Local => "Local · on-machine route",
        ExecutionLocation::Cloud => "Cloud / off-device",
        ExecutionLocation::Replay => "Replay · no live model inference",
        ExecutionLocation::Unverified => "No route configured",
    }
}

/// "Local · llama3.2". A blank model is the runtime's own default, not an unknown. Replay
/// carries no model word at all: naming fixtures here would imply no live model answered,
/// which a legacy record that decoded to Replay cannot support.
pub fn provider_identity(location: ExecutionLocation, model: &str) -> String {
    let word = location_word(location);
    let model = model.trim();
    if model.is_empty() {
        match location {
            ExecutionLocation::Replay | ExecutionLocation::Unverified => word.to_string(),
            _ => format!("{word} · runtime default model"),
        }
    } else {
        format!("{word} · {model}")
    }
}

/// One recorded provider's identity, read from the run's own snapshot.
pub fn snapshot_identity(snapshot: &ProviderSnapshot) -> String {
    provider_identity(snapshot.execution_location(), &snapshot.model)
}

/// True when the address is loopback. Display only: a loopback address is not proof that a
/// model runs on this machine, it only says where the request would be sent.
pub fn loopback_endpoint(endpoint: &str) -> bool {
    let mut rest = endpoint.trim().to_ascii_lowercase();
    for prefix in ["http://", "https://"] {
        if let Some(stripped) = rest.strip_prefix(prefix) {
            rest = stripped.to_string();
            break;
        }
    }
    let authority = rest.split('/').next().unwrap_or("");
    let host = if let Some(after) = authority.strip_prefix('[') {
        after.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

/// What the completed stages recorded, without inferring anything about stages that have not
/// written a checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actual {
    /// No completed stage yet.
    NoneRecorded,
    /// Completed stages exist but none recorded a provider (older runs).
    AllUnknown(usize),
    /// Every completed stage recorded the same provider.
    Single(String),
    /// More than one provider answered.
    Mixed(Vec<String>),
    /// Some recorded, some did not.
    PartlyUnknown { known: Vec<String>, unknown: usize },
}

/// `recorded` holds one entry per completed stage: the provider identity, or `None` when the
/// checkpoint predates provider stamping.
pub fn actual_summary(recorded: &[Option<String>]) -> Actual {
    if recorded.is_empty() {
        return Actual::NoneRecorded;
    }
    let mut known: Vec<String> = Vec::new();
    let mut unknown = 0usize;
    for entry in recorded {
        match entry {
            Some(identity) => {
                if !known.iter().any(|seen| seen == identity) {
                    known.push(identity.clone());
                }
            }
            None => unknown += 1,
        }
    }
    let stages = recorded.len();
    if known.is_empty() {
        return Actual::AllUnknown(stages);
    }
    if unknown > 0 {
        return Actual::PartlyUnknown { known, unknown };
    }
    if known.len() == 1 {
        return Actual::Single(known.remove(0));
    }
    Actual::Mixed(known)
}

/// The caveat that belongs beside every actual-answer display.
///
/// A checkpoint records the provider that produced the saved text. It is not a record of every
/// route the run tried, so a local answer alone cannot certify that nothing left the machine.
pub const ANSWERED_CAVEAT: &str = "A recorded answer names the provider that produced that stage's text. It is not a record of every route tried, so it does not prove nothing left this machine.";

/// Shown on every run page, including one still running, because a legacy record's label is
/// weaker than a stamped one.
pub const HISTORY_CAVEAT: &str = "Recorded route is what the run kept, not proof of what answered. Older runs kept only their first allowed route and read an unrecognised provider kind as Replay, so a recorded Replay may have used a live provider.";

/// One line for the run summary. "Answered by" and "recorded" are deliberate: these are
/// receipts for the successful responder, not independently verified locality claims.
pub fn actual_line(actual: &Actual) -> String {
    match actual {
        Actual::NoneRecorded => "Answered by: no completed stage yet.".to_string(),
        Actual::AllUnknown(stages) => format!(
            "Answered by: not recorded for {stages} completed stage(s) (run written before provider stamping)."
        ),
        Actual::Single(identity) => {
            format!("Answered by: {identity} for every completed stage.")
        }
        Actual::Mixed(known) => format!(
            "Answered by: Mixed · {} providers ({}), recorded per stage.",
            known.len(),
            known.join(", ")
        ),
        Actual::PartlyUnknown { known, unknown } => format!(
            "Answered by: {} recorded provider(s); {unknown} completed stage(s) not recorded.",
            known.len()
        ),
    }
}

/// The consent list a run carried, shown as a plan only. It says what the run was allowed to
/// try, never what it tried or used.
pub fn plan_line(plan: &[String]) -> String {
    if plan.is_empty() {
        return "Allowed routes: not recorded for this run.".to_string();
    }
    format!(
        "Allowed routes (plan only): {}. This is the consent list, not a record of what was attempted.",
        plan.join(" → ")
    )
}

/// One discovered model, as the picker needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub locality: Locality,
    /// `Some(true)` loaded now, `Some(false)` on disk only, `None` the runtime did not say.
    pub loaded: Option<bool>,
}

impl Entry {
    pub fn new(name: impl Into<String>, locality: Locality, loaded: Option<bool>) -> Self {
        Self {
            name: name.into(),
            locality,
            loaded,
        }
    }

    /// Secondary text under the name, if the runtime said anything about readiness.
    pub fn readiness(&self) -> Option<&'static str> {
        match self.loaded {
            Some(true) => Some("loaded now"),
            Some(false) => Some("downloaded only"),
            None => None,
        }
    }
}

/// Case-insensitive substring match on the trimmed query. An empty query matches everything.
pub fn matches(name: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty() || name.to_lowercase().contains(&query)
}

/// Entries matching the query, in the order the runtime reported them.
pub fn visible<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    entries
        .iter()
        .filter(|entry| matches(&entry.name, query))
        .collect()
}

/// The rows drawn for a query, up to a safety cap. The list scrolls, so this cap is not the
/// visible height and never hides a row a mouse or the keyboard could reach.
pub fn window<'a>(entries: &'a [Entry], query: &str, cap: usize) -> Vec<&'a Entry> {
    visible(entries, query).into_iter().take(cap).collect()
}

/// The rows to draw for the model field's text, and how many the text matched.
///
/// A trimmed query equal to a listed model's own name means the operator has chosen that
/// model, so the whole list stays visible with the choice highlighted. Anything else narrows
/// the list to substring matches. That is what lets one field serve as both the name and the
/// search, instead of two inputs that can disagree about which model is pending.
pub fn listing<'a>(entries: &'a [Entry], query: &str, cap: usize) -> (Vec<&'a Entry>, usize) {
    let query = query.trim();
    let exact = !query.is_empty() && entries.iter().any(|entry| entry.name.trim() == query);
    if query.is_empty() || exact {
        return (window(entries, "", cap), entries.len());
    }
    let matched = visible(entries, query);
    let count = matched.len();
    (matched.into_iter().take(cap).collect(), count)
}

/// Moves the highlighted row by `delta`, clamped to the ends. `None` when there is nothing
/// to highlight.
pub fn step(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    // The first arrow press with nothing highlighted lands on the first row, whichever
    // direction it points; it never skips a row.
    let Some(base) = current else {
        return Some(0);
    };
    let last = (len - 1) as isize;
    let next = (base as isize + delta).clamp(0, last);
    Some(next as usize)
}

/// Keeps a highlight valid after the list changes (a refresh, or a narrower query). The
/// highlighted position survives when it still exists.
pub fn clamp_highlight(current: Option<usize>, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(current.unwrap_or(0).min(len - 1))
}

/// The list's count line. Says how many matched and whether the cap is hiding any.
pub fn count_line(total: usize, matched: usize, shown: usize) -> String {
    if total == 0 {
        return "No model has been listed yet.".to_string();
    }
    if matched == 0 {
        return format!("No discovered model matches. {total} were listed.");
    }
    let mut line = if matched == total {
        format!("{total} discovered model(s).")
    } else {
        format!("{matched} of {total} discovered model(s) match.")
    };
    if matched > shown {
        line.push_str(&format!(" Showing the first {shown}; type to narrow."));
    }
    line
}

/// A listing request the window is waiting for: the address it asked and the id it used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingListing {
    pub endpoint: String,
    pub request_id: u64,
}

/// Whether a reply answers the request in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyMatch {
    Current,
    Stale,
}

/// A reply is current only when both the echoed endpoint (exactly as sent) and the request id
/// match the single request in flight. Two listings for the same endpoint therefore cannot be
/// taken for each other, and a reply for an address the operator has since edited is never
/// relabelled as describing the new one.
pub fn match_listing(
    pending: Option<&PendingListing>,
    endpoint: &str,
    request_id: u64,
) -> ReplyMatch {
    match pending {
        Some(pending) if pending.request_id == request_id && pending.endpoint == endpoint => {
            ReplyMatch::Current
        }
        _ => ReplyMatch::Stale,
    }
}

/// True when a drawn list belongs to the address the field now holds.
pub fn list_belongs_to(listed: &str, field: &str) -> bool {
    normalise_endpoint(listed) == normalise_endpoint(field)
}

/// The Local baseline the runtime confirmed. Endpoint and model travel together, because the
/// same model name on another address is a different route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppliedLocal<'a> {
    pub endpoint: &'a str,
    pub model: &'a str,
}

/// The mode this window is configured to start under, as the pending line needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Baseline<'a> {
    /// No mode configured yet.
    None,
    Replay,
    Cloud(&'a str),
    Local(AppliedLocal<'a>),
}

/// Whether the field holds the applied Local baseline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    /// No Local baseline exists, so the field cannot match one.
    NoBaseline,
    /// Endpoint and model are the applied baseline.
    Applied,
    /// The field differs from the applied baseline in endpoint or model.
    Unapplied,
}

/// Trimmed and without a trailing slash, with scheme and host folded to lower case. The path
/// and query keep their case, so `/A` and `/a` stay different addresses while retyping the same
/// one is not a change.
pub fn normalise_endpoint(endpoint: &str) -> String {
    let trimmed = endpoint.trim().trim_end_matches('/');
    let (scheme, rest) = match trimmed.split_once("://") {
        Some((scheme, rest)) => (Some(scheme), rest),
        None => (None, trimmed),
    };
    let (authority, tail) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    // Scheme and host are case-insensitive; the path and query are not, so only the authority
    // is folded. `/A` and `/a` stay different addresses.
    let authority = authority.to_ascii_lowercase();
    match scheme {
        Some(scheme) => format!("{}://{authority}{tail}", scheme.to_ascii_lowercase()),
        None => format!("{authority}{tail}"),
    }
}

fn same_route(applied: AppliedLocal, endpoint: &str, model: &str) -> bool {
    normalise_endpoint(applied.endpoint) == normalise_endpoint(endpoint)
        && applied.model.trim() == model.trim()
}

pub fn pending_state(baseline: Baseline, endpoint: &str, model: &str) -> Pending {
    match baseline {
        Baseline::Local(applied) if same_route(applied, endpoint, model) => Pending::Applied,
        Baseline::Local(_) => Pending::Unapplied,
        Baseline::None | Baseline::Replay | Baseline::Cloud(_) => Pending::NoBaseline,
    }
}

/// The pending line drawn under the picker. It compares endpoint and model, names a non-Local
/// baseline instead of pretending none exists, and never says a choice will be used by a run.
pub fn pending_line(baseline: Baseline, endpoint: &str, model: &str) -> String {
    match baseline {
        Baseline::None => {
            "Not applied: no baseline mode is configured. Configure applies the model above as the Local baseline.".to_string()
        }
        Baseline::Replay => {
            "Not applied: the baseline is Replay, which runs no live model. Configure existing local runtime replaces it with the model above.".to_string()
        }
        Baseline::Cloud(cloud_model) => format!(
            "Not applied: the baseline is Cloud · {} off-device. Configure existing local runtime replaces it with the model above.",
            if cloud_model.trim().is_empty() {
                "the provider's default model,".to_string()
            } else {
                format!("{cloud_model},")
            }
        ),
        Baseline::Local(applied) => {
            if same_route(applied, endpoint, model) {
                if applied.model.trim().is_empty() {
                    "Applied: the runtime's default loaded model. Typing a name above makes it pending until Configure.".to_string()
                } else {
                    "Applied: this exact endpoint and model are the Local baseline.".to_string()
                }
            } else if model.trim().is_empty() {
                "Not applied: no model is typed. The applied baseline stays until Configure names one.".to_string()
            } else if normalise_endpoint(applied.endpoint) != normalise_endpoint(endpoint) {
                format!(
                    "Pending: the endpoint differs from the applied baseline ({} → {}). Configure applies endpoint and model together.",
                    applied.endpoint.trim(),
                    endpoint.trim()
                )
            } else {
                "Pending: the model above is not applied. Configure makes it the Local baseline.".to_string()
            }
        }
    }
}

/// The data declaration, in the operator's words.
pub fn data_declaration(real_data: bool, synthetic: bool) -> &'static str {
    if real_data {
        "Real invention data declared (local-only required)"
    } else if synthetic {
        "Synthetic data declared"
    } else {
        "No data declaration"
    }
}

/// The limits a start would run under. Display only; the gate and the actor enforce them.
pub fn limits_line(local_authorized: bool, paid_approved: bool, research: bool) -> String {
    format!(
        "Local inference {} · Paid Cloud {} · PatentsView research {}",
        if local_authorized {
            "authorized"
        } else {
            "not authorized"
        },
        if paid_approved {
            "approved for this run"
        } else {
            "not approved"
        },
        if research { "opted in" } else { "off" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, locality: Locality) -> Entry {
        Entry::new(name, locality, None)
    }

    #[test]
    fn the_four_locality_tags_say_what_is_and_is_not_claimed() {
        assert_eq!(Locality::Local.tag(), "Local · allowed by current checks");
        assert_eq!(Locality::Cloud.tag(), "Cloud · blocked in Local mode");
        assert_eq!(
            Locality::Unverified.tag(),
            "Unverified · blocked in Local mode"
        );
        assert_eq!(Locality::Unknown.tag(), "Locality not reported");
        assert!(!Locality::Local.tag().contains("guarantee"));
        let note = Locality::Local.note();
        assert!(note.contains("not a per-model verification"));
        assert!(note.contains("not an end-to-end guarantee"));
        // A generic adapter reports no per-model metadata, so the words must not imply it.
        assert!(!Locality::Local.tag().contains("metadata"));
        assert!(!note.starts_with("On-machine metadata"));
    }

    #[test]
    fn only_confirmed_local_models_are_offered_and_the_rest_are_blocked() {
        assert!(Locality::Local.selectable());
        assert!(!Locality::Cloud.selectable());
        assert!(!Locality::Unverified.selectable());
        assert!(Locality::Unknown.selectable());
        assert!(Locality::Cloud.blocked_in_local());
        assert!(Locality::Unverified.blocked_in_local());
        assert!(!Locality::Local.blocked_in_local());
        assert!(!Locality::Unknown.blocked_in_local());
    }

    #[test]
    fn recorded_locations_use_the_domain_classification_and_replay_is_not_a_model_route() {
        // The window does not re-derive the family: these come from the domain's own
        // `ProviderSnapshot::execution_location`, so a UI label cannot disagree with the
        // record it describes.
        let local = ProviderSnapshot {
            kind: pfl_domain::ProviderKind::Local,
            model: "llama3.2".into(),
            endpoint: Some("http://127.0.0.1:11434".into()),
        };
        let cli = ProviderSnapshot {
            kind: pfl_domain::ProviderKind::ClaudeCode,
            model: "sonnet".into(),
            endpoint: None,
        };
        let replay = ProviderSnapshot {
            kind: pfl_domain::ProviderKind::Replay,
            model: String::new(),
            endpoint: None,
        };

        assert_eq!(local.execution_location(), ExecutionLocation::Local);
        assert_eq!(snapshot_identity(&local), "Local · llama3.2");
        // A subscription CLI records as Cloud, and the label makes no cost claim.
        assert_eq!(cli.execution_location(), ExecutionLocation::Cloud);
        assert_eq!(snapshot_identity(&cli), "Cloud · sonnet");
        assert_eq!(snapshot_identity(&replay), "Replay");
        assert_eq!(
            location_tag(ExecutionLocation::Replay),
            "Recorded route: Replay"
        );
        assert_eq!(
            location_tag(ExecutionLocation::Unverified),
            "Route not recorded"
        );
        // Only a configured mode may say it runs no live model.
        assert_eq!(
            route_tag(ExecutionLocation::Replay),
            "Replay · no live model inference"
        );
    }

    #[test]
    fn off_device_routes_say_off_device_and_never_claim_private_or_paid() {
        let cloud = location_tag(ExecutionLocation::Cloud);
        assert_eq!(cloud, "Recorded route: Cloud / off-device");
        assert!(!cloud.contains("paid"));
        assert!(!cloud.contains("private"));
        assert_eq!(
            location_tag(ExecutionLocation::Local),
            "Recorded route: Local"
        );
        assert!(!route_tag(ExecutionLocation::Cloud).contains("paid"));
    }

    #[test]
    fn history_never_claims_a_replay_record_ran_no_live_model() {
        // An unrecognised provider kind decodes as Replay, so a recorded Replay proves
        // nothing about whether a live model answered.
        for location in [
            ExecutionLocation::Local,
            ExecutionLocation::Cloud,
            ExecutionLocation::Replay,
            ExecutionLocation::Unverified,
        ] {
            let tag = location_tag(location);
            assert!(!tag.contains("live"), "{tag}");
            assert!(!tag.contains("no request"), "{tag}");
            assert!(!tag.contains("private"), "{tag}");
        }
        assert!(HISTORY_CAVEAT.contains("first allowed route"));
        assert!(HISTORY_CAVEAT.contains("unrecognised provider kind"));
        assert!(HISTORY_CAVEAT.contains("may have used a live provider"));
    }

    #[test]
    fn every_match_is_reachable_including_the_ninth_and_thirtyseventh() {
        let entries: Vec<Entry> = (1..=37)
            .map(|index| entry(&format!("model-{index:02}"), Locality::Local))
            .collect();
        let rows = window(&entries, "", PICKER_RENDER_CAP);
        assert_eq!(rows.len(), 37, "a scrollable list must draw every match");
        assert_eq!(rows[8].name, "model-09");
        assert_eq!(rows[36].name, "model-37");
        // The highlight follows the whole list, not the first visible screenful.
        assert_eq!(clamp_highlight(Some(36), rows.len()), Some(36));
        assert_eq!(step(Some(36), rows.len(), 1), Some(36));
        assert_eq!(step(Some(8), rows.len(), 1), Some(9));
        // The count line names the real total, because every row is drawn and scrollable.
        assert_eq!(count_line(37, 37, rows.len()), "37 discovered model(s).");
    }

    #[test]
    fn identity_names_the_model_and_an_empty_model_is_the_runtimes_default() {
        assert_eq!(
            provider_identity(ExecutionLocation::Local, "llama3.2"),
            "Local · llama3.2"
        );
        assert_eq!(
            provider_identity(ExecutionLocation::Local, "  "),
            "Local · runtime default model"
        );
        assert_eq!(provider_identity(ExecutionLocation::Replay, ""), "Replay");
        assert_eq!(
            provider_identity(ExecutionLocation::Cloud, "claude-x"),
            "Cloud · claude-x"
        );
        assert_eq!(
            provider_identity(ExecutionLocation::Unverified, ""),
            "Not recorded"
        );
    }

    #[test]
    fn loopback_detection_handles_scheme_port_and_brackets() {
        assert!(loopback_endpoint("http://127.0.0.1:11434"));
        assert!(loopback_endpoint("http://localhost:1234/v1"));
        assert!(loopback_endpoint("http://[::1]:8080"));
        assert!(loopback_endpoint("  https://127.0.0.1/v1  "));
        assert!(!loopback_endpoint("https://api.example.com"));
        assert!(!loopback_endpoint("http://10.0.0.2:11434"));
        assert!(!loopback_endpoint(""));
    }

    #[test]
    fn a_single_recorded_provider_reads_as_one_answer_and_never_as_a_prediction() {
        let recorded = vec![
            Some("Local · llama3.2".to_string()),
            Some("Local · llama3.2".to_string()),
        ];
        let line = actual_line(&actual_summary(&recorded));
        assert_eq!(
            line,
            "Answered by: Local · llama3.2 for every completed stage."
        );
        assert!(!line.contains("will"));
        assert!(ANSWERED_CAVEAT.contains("not a record of every route tried"));
        assert!(ANSWERED_CAVEAT.contains("does not prove nothing left this machine"));
        assert!(!ANSWERED_CAVEAT.contains("private"));
    }

    #[test]
    fn two_recorded_providers_read_as_mixed_instead_of_picking_one() {
        let recorded = vec![
            Some("Local · llama3.2".to_string()),
            Some("Cloud · claude-x".to_string()),
        ];
        match actual_summary(&recorded) {
            Actual::Mixed(known) => {
                assert_eq!(known.len(), 2);
                assert!(
                    actual_line(&Actual::Mixed(known))
                        .starts_with("Answered by: Mixed · 2 providers")
                );
            }
            other => panic!("expected Mixed, got {other:?}"),
        }
    }

    #[test]
    fn unrecorded_and_partly_recorded_runs_say_so_rather_than_inferring() {
        assert_eq!(actual_summary(&[]), Actual::NoneRecorded);
        assert_eq!(actual_summary(&[None, None]), Actual::AllUnknown(2));
        assert_eq!(
            actual_summary(&[Some("Local · a".to_string()), None]),
            Actual::PartlyUnknown {
                known: vec!["Local · a".to_string()],
                unknown: 1
            }
        );
        let line = actual_line(&actual_summary(&[None, None]));
        assert!(line.contains("not recorded for 2 completed stage(s)"));
        let partial = actual_line(&actual_summary(&[Some("Local · a".to_string()), None]));
        assert!(partial.contains("1 completed stage(s) not recorded"));
        assert!(partial.starts_with("Answered by:"));
        assert!(!partial.to_lowercase().contains("certified"));
    }

    #[test]
    fn the_allowed_plan_is_named_as_a_plan_only() {
        let plan = vec![
            "Local · llama3.2".to_string(),
            "Cloud · claude-x".to_string(),
        ];
        let line = plan_line(&plan);
        assert!(line.starts_with("Allowed routes (plan only):"));
        assert!(line.contains("Local · llama3.2 → Cloud · claude-x"));
        assert!(line.contains("not a record of what was attempted"));
        assert!(!line.contains("used"));
        assert_eq!(plan_line(&[]), "Allowed routes: not recorded for this run.");
    }

    #[test]
    fn search_is_case_insensitive_substring_and_empty_shows_everything() {
        let entries = vec![
            entry("qwen3.5:4b", Locality::Local),
            entry("Qwen3:8B", Locality::Local),
            entry("gpt-oss:120b-cloud", Locality::Cloud),
        ];
        assert_eq!(visible(&entries, "").len(), 3);
        assert_eq!(visible(&entries, "  ").len(), 3);
        assert_eq!(visible(&entries, "QWEN").len(), 2);
        assert_eq!(visible(&entries, "120b").len(), 1);
        assert!(visible(&entries, "gemma").is_empty());
        assert!(matches("gpt-oss:120b-cloud", "CLOUD"));
        assert!(!matches("qwen", "qwenz"));
    }

    #[test]
    fn one_field_is_both_the_model_name_and_the_search() {
        let entries: Vec<Entry> = (1..=37)
            .map(|index| entry(&format!("model-{index:02}"), Locality::Local))
            .collect();
        // A full listed name means "chosen": every row stays visible, so the chosen row is in
        // the list for the highlight to land on.
        let (rows, matched) = listing(&entries, " model-09 ", PICKER_RENDER_CAP);
        assert_eq!(matched, 37);
        assert_eq!(rows.len(), 37);
        assert_eq!(rows[8].name, "model-09");
        // Any other text narrows the list and reports how many of the total matched.
        let (rows, matched) = listing(&entries, "model-3", PICKER_RENDER_CAP);
        assert_eq!(matched, 8);
        assert_eq!(rows.len(), 8);
        // Empty text lists everything; a name the runtime never listed matches nothing.
        assert_eq!(listing(&entries, "   ", PICKER_RENDER_CAP).0.len(), 37);
        assert_eq!(listing(&entries, "unlisted-model", PICKER_RENDER_CAP).1, 0);
        // The render cap only bites on an excessive listing, and the count line says so.
        let (rows, matched) = listing(&entries, "", 8);
        assert_eq!(rows.len(), 8);
        assert_eq!(matched, 37);
        assert!(count_line(37, matched, rows.len()).contains("Showing the first 8"));
    }

    #[test]
    fn only_the_pending_request_is_accepted_even_on_the_same_endpoint() {
        let pending = PendingListing {
            endpoint: "http://127.0.0.1:11434".into(),
            request_id: 7,
        };
        assert_eq!(
            match_listing(Some(&pending), "http://127.0.0.1:11434", 7),
            ReplyMatch::Current
        );
        // A second request to the same address supersedes the first: same endpoint, older id.
        assert_eq!(
            match_listing(Some(&pending), "http://127.0.0.1:11434", 6),
            ReplyMatch::Stale
        );
        // Another address never matches, even with the same id.
        assert_eq!(
            match_listing(Some(&pending), "http://127.0.0.1:11435", 7),
            ReplyMatch::Stale
        );
        // Nothing in flight: every reply is stale, whatever it reports.
        assert_eq!(
            match_listing(None, "http://127.0.0.1:11434", 7),
            ReplyMatch::Stale
        );
        // The echoed endpoint is compared exactly as sent.
        assert_eq!(
            match_listing(Some(&pending), " http://127.0.0.1:11434", 7),
            ReplyMatch::Stale
        );
    }

    #[test]
    fn a_list_is_only_current_for_the_address_in_the_field() {
        assert!(list_belongs_to(
            "http://127.0.0.1:11434",
            "HTTP://127.0.0.1:11434/"
        ));
        assert!(!list_belongs_to(
            "http://127.0.0.1:11434",
            "http://127.0.0.1:11435"
        ));
        assert!(!list_belongs_to("http://127.0.0.1:11434", ""));
        // Path case is significant for identity, exactly as for the applied comparison.
        assert!(!list_belongs_to(
            "http://127.0.0.1:11434/A",
            "http://127.0.0.1:11434/a"
        ));
        // Scheme and host case are not.
        assert!(list_belongs_to(
            "HTTP://LOCALHOST:11434/v1",
            "http://localhost:11434/v1"
        ));
    }

    #[test]
    fn the_window_is_capped_and_the_count_line_admits_what_is_hidden() {
        let names: Vec<String> = (0..37).map(|n| format!("model-{n:02}")).collect();
        let entries: Vec<Entry> = names
            .iter()
            .map(|name| entry(name, Locality::Local))
            .collect();
        assert_eq!(window(&entries, "", PICKER_ROWS).len(), 8);
        assert_eq!(
            count_line(37, 37, 8),
            "37 discovered model(s). Showing the first 8; type to narrow."
        );
        assert_eq!(count_line(37, 3, 8), "3 of 37 discovered model(s) match.");
        assert_eq!(
            count_line(37, 0, 8),
            "No discovered model matches. 37 were listed."
        );
        assert_eq!(count_line(0, 0, 8), "No model has been listed yet.");
    }

    #[test]
    fn arrow_keys_move_and_clamp_rather_than_wrap() {
        assert_eq!(step(None, 3, 1), Some(0));
        assert_eq!(step(Some(0), 3, 1), Some(1));
        assert_eq!(step(Some(2), 3, 1), Some(2));
        assert_eq!(step(Some(0), 3, -1), Some(0));
        assert_eq!(step(Some(1), 3, -1), Some(0));
        assert_eq!(step(Some(0), 0, 1), None);
        assert_eq!(step(None, 1, 1), Some(0));
    }

    #[test]
    fn a_refresh_keeps_the_highlight_inside_the_new_list() {
        assert_eq!(clamp_highlight(Some(5), 3), Some(2));
        assert_eq!(clamp_highlight(Some(1), 3), Some(1));
        assert_eq!(clamp_highlight(None, 3), Some(0));
        assert_eq!(clamp_highlight(Some(0), 0), None);
    }

    const EP: &str = "http://127.0.0.1:11434";

    fn applied_local<'a>(endpoint: &'a str, model: &'a str) -> Baseline<'a> {
        Baseline::Local(AppliedLocal { endpoint, model })
    }

    #[test]
    fn pending_and_applied_are_distinguished_in_words() {
        assert_eq!(
            pending_state(Baseline::None, EP, "llama3.2"),
            Pending::NoBaseline
        );
        assert_eq!(
            pending_state(applied_local(EP, "llama3.2"), EP, "llama3.2"),
            Pending::Applied
        );
        assert_eq!(
            pending_state(applied_local(EP, "llama3.2"), EP, " llama3.2 "),
            Pending::Applied
        );
        assert_eq!(
            pending_state(applied_local(EP, "llama3.2"), EP, "qwen"),
            Pending::Unapplied
        );
        assert_eq!(
            pending_state(applied_local(EP, "llama3.2"), EP, ""),
            Pending::Unapplied
        );
        assert!(
            pending_line(applied_local(EP, "llama3.2"), EP, "llama3.2").starts_with("Applied:")
        );
        assert!(pending_line(applied_local(EP, "llama3.2"), EP, "qwen").starts_with("Pending:"));
        assert!(pending_line(applied_local(EP, "llama3.2"), EP, "").contains("no model is typed"));
        assert!(pending_line(Baseline::None, EP, "").starts_with("Not applied:"));
        assert!(!pending_line(applied_local(EP, "a"), EP, "b").contains("will answer"));
    }

    #[test]
    fn the_same_model_on_another_endpoint_is_not_applied() {
        // The operator changed only the address: same model name, different route. Saying
        // "Applied" here would misstate what a start would request.
        let baseline = applied_local(EP, "llama3.2");
        assert_eq!(
            pending_state(baseline, "http://127.0.0.1:11435", "llama3.2"),
            Pending::Unapplied
        );
        let line = pending_line(baseline, "http://127.0.0.1:11435", "llama3.2");
        assert!(line.starts_with("Pending:"));
        assert!(line.contains("endpoint differs"));
        assert!(!line.starts_with("Applied"));
        // Retyping the same address, in another case or with a trailing slash, is not a change.
        assert_eq!(
            pending_state(baseline, "HTTP://127.0.0.1:11434/", "llama3.2"),
            Pending::Applied
        );
        // A path that differs only in case is a different address, not the same route.
        assert_eq!(
            pending_state(
                applied_local("http://127.0.0.1:11434/A", "llama3.2"),
                "http://127.0.0.1:11434/a",
                "llama3.2"
            ),
            Pending::Unapplied
        );
    }

    #[test]
    fn a_replay_or_cloud_baseline_is_named_instead_of_claimed_absent() {
        let replay = pending_line(Baseline::Replay, EP, "llama3.2");
        assert!(!replay.contains("no baseline mode is configured"));
        assert!(replay.contains("Replay"));
        assert!(replay.contains("no live model"));
        let cloud = pending_line(Baseline::Cloud("claude-x"), EP, "llama3.2");
        assert!(!cloud.contains("no baseline mode is configured"));
        assert!(cloud.contains("Cloud · claude-x"));
        assert!(cloud.contains("off-device"));
    }

    #[test]
    fn typing_a_name_after_an_applied_runtime_default_turns_pending() {
        let baseline = applied_local(EP, "");
        assert_eq!(pending_state(baseline, EP, ""), Pending::Applied);
        assert!(pending_line(baseline, EP, "").starts_with("Applied: the runtime's default"));
        // One keystroke must visibly leave the applied state.
        assert_eq!(pending_state(baseline, EP, "l"), Pending::Unapplied);
        let typed = pending_line(baseline, EP, "llama3.2");
        assert!(typed.starts_with("Pending:"));
        assert!(!typed.contains("Applied:"));
    }

    #[test]
    fn limits_name_every_switch_without_promising_any_route() {
        assert_eq!(
            data_declaration(true, false),
            "Real invention data declared (local-only required)"
        );
        assert_eq!(data_declaration(false, true), "Synthetic data declared");
        assert_eq!(data_declaration(false, false), "No data declaration");
        let line = limits_line(true, false, true);
        assert_eq!(
            line,
            "Local inference authorized · Paid Cloud not approved · PatentsView research opted in"
        );
        let none = limits_line(false, false, false);
        assert!(none.contains("Local inference not authorized"));
        assert!(none.contains("Paid Cloud not approved"));
        assert!(none.contains("PatentsView research off"));
    }
}
