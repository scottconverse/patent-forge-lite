//! Recorded attribution is per response, and every possible route needs consent.
use async_trait::async_trait;
use pfl_workflow::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

struct Fake {
    kind: ProviderKind,
    model: &'static str,
    fail: bool,
    calls: AtomicUsize,
}
#[async_trait]
impl Provider for Fake {
    fn snapshot(&self) -> ProviderSnapshot {
        ProviderSnapshot {
            kind: self.kind,
            model: self.model.into(),
            endpoint: None,
        }
    }
    async fn generate(
        &self,
        request: ProviderRequest,
        _: CancellationToken,
        _: tokio::sync::mpsc::UnboundedSender<String>,
    ) -> Result<ProviderResponse> {
        assert_eq!(
            request.input.provider,
            self.snapshot(),
            "fallback must receive its own identity"
        );
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail {
            Err(Error::Provider("model server HTTP 503".into()))
        } else {
            Ok(ProviderResponse {
                text: format!("SYNTHETIC output from {}", self.model),
                usage: Usage::default(),
            })
        }
    }
}
fn fake(kind: ProviderKind, model: &'static str, fail: bool) -> Arc<Fake> {
    Arc::new(Fake {
        kind,
        model,
        fail,
        calls: AtomicUsize::new(0),
    })
}
async fn project(service: &WorkflowService) -> Project {
    service
        .create_project(Intake {
            title: "Synthetic routing fixture".into(),
            description: "SYNTHETIC words authored only for routing regression tests ".repeat(12),
            ..Default::default()
        })
        .await
        .unwrap()
}
async fn finish(service: &WorkflowService, id: RunId) -> RunSnapshot {
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            let run = service.run(id.clone()).await.unwrap();
            if run.outcome.is_terminal() {
                return run;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn fallback_records_actual_answer_not_first_rung_and_retains_complete_consent_plan() {
    let first = fake(ProviderKind::ClaudeCode, "first-off-machine", true);
    let second = fake(ProviderKind::Codex, "actual-off-machine", false);
    let ladder = Arc::new(ladder::LadderProvider::new(vec![
        first.clone(),
        second.clone(),
    ]));
    let service = WorkflowService::new(
        Arc::new(pfl_storage::SqliteStore::in_memory().unwrap()),
        ladder,
        tokio::runtime::Handle::current(),
    );
    let project = project(&service).await;
    let started = service
        .start_project(
            project.id,
            "fallback".into(),
            Authorization {
                synthetic_data: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(started.input.provider, first.snapshot());
    assert_eq!(
        started.input.provider_plan,
        vec![first.snapshot(), second.snapshot()]
    );
    let run = finish(&service, started.id).await;
    assert_eq!(run.outcome, RunOutcome::Completed);
    assert!(
        run.checkpoints
            .iter()
            .all(|cp| cp.provider.as_ref() == Some(&second.snapshot()))
    );
    assert!(
        run.checkpoints
            .iter()
            .all(|cp| cp.execution_location() == ExecutionLocation::Cloud)
    );
    assert_eq!(first.calls.load(Ordering::SeqCst), 6);
    assert_eq!(second.calls.load(Ordering::SeqCst), 6);
    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn real_data_is_refused_before_any_rung_if_any_fallback_is_off_machine() {
    let local = fake(ProviderKind::Local, "local-first", true);
    let cloud = fake(ProviderKind::ClaudeCode, "off-machine-fallback", false);
    let service = WorkflowService::new(
        Arc::new(pfl_storage::SqliteStore::in_memory().unwrap()),
        Arc::new(ladder::LadderProvider::new(vec![
            local.clone(),
            cloud.clone(),
        ])),
        tokio::runtime::Handle::current(),
    );
    let project = project(&service).await;
    let result = service
        .start_project(
            project.id.clone(),
            "must-not-start".into(),
            Authorization {
                real_data: true,
                local_inference: true,
                ..Default::default()
            },
        )
        .await;
    assert!(matches!(result, Err(Error::Invalid(_))));
    assert!(service.history(project.id).await.unwrap().is_empty());
    assert_eq!(local.calls.load(Ordering::SeqCst), 0);
    assert_eq!(cloud.calls.load(Ordering::SeqCst), 0);
    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn stage_attribution_survives_serialization_and_missing_historical_provider_is_unverified() {
    let replay = fake(ProviderKind::Replay, "recorded", false);
    let cloud = fake(ProviderKind::GeminiCli, "assigned-stage", false);
    let resolve_replay = replay.clone();
    let resolve_cloud = cloud.clone();
    let mut service = WorkflowService::new_with_stage_provider(
        Arc::new(pfl_storage::SqliteStore::in_memory().unwrap()),
        replay.clone(),
        tokio::runtime::Handle::current(),
        Arc::new(move |stage| {
            if stage == Stage::PriorArt {
                resolve_cloud.clone()
            } else {
                resolve_replay.clone()
            }
        }),
    );
    Arc::get_mut(&mut service)
        .unwrap()
        .set_provider_plan(vec![replay.snapshot(), cloud.snapshot()]);
    let project = project(&service).await;
    let run = service
        .start_project(
            project.id,
            "stage".into(),
            Authorization {
                synthetic_data: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let completed = finish(&service, run.id).await;
    assert_eq!(completed.outcome, RunOutcome::Completed);
    let wire = serde_json::to_string(&completed).unwrap();
    let restored: RunSnapshot = serde_json::from_str(&wire).unwrap();
    for mut checkpoint in restored.checkpoints {
        assert_eq!(
            checkpoint.execution_location(),
            if checkpoint.stage == Stage::PriorArt {
                ExecutionLocation::Cloud
            } else {
                ExecutionLocation::Replay
            }
        );
        checkpoint.provider = None;
        assert_eq!(
            checkpoint.execution_location(),
            ExecutionLocation::Unverified
        );
    }
    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_metered_fallback_needs_consent_even_when_the_local_first_rung_would_succeed() {
    let local = fake(ProviderKind::Local, "local-first", false);
    let paid = fake(ProviderKind::OpenAi, "paid-fallback", false);
    let service = WorkflowService::new(
        Arc::new(pfl_storage::SqliteStore::in_memory().unwrap()),
        Arc::new(ladder::LadderProvider::new(vec![
            local.clone(),
            paid.clone(),
        ])),
        tokio::runtime::Handle::current(),
    );
    let project = project(&service).await;
    let result = service
        .start_project(
            project.id.clone(),
            "paid-must-not-start".into(),
            Authorization {
                synthetic_data: true,
                local_inference: true,
                ..Default::default()
            },
        )
        .await;
    assert!(matches!(result, Err(Error::Invalid(_))));
    assert!(service.history(project.id).await.unwrap().is_empty());
    assert_eq!(local.calls.load(Ordering::SeqCst), 0);
    assert_eq!(paid.calls.load(Ordering::SeqCst), 0);
    service.shutdown().await.unwrap();
}

#[test]
fn unknown_historical_kind_keeps_legacy_decoding_but_is_not_execution_proof() {
    let snapshot: ProviderSnapshot =
        serde_json::from_str(r#"{"kind":"future_cloud","model":"historical","endpoint":null}"#)
            .unwrap();
    assert_eq!(
        snapshot.kind,
        ProviderKind::Replay,
        "retain backward compatibility without migration"
    );
    // This is a decoded recorded classification, NOT evidence that no live inference occurred.
    assert_eq!(snapshot.execution_location(), ExecutionLocation::Replay);
}
