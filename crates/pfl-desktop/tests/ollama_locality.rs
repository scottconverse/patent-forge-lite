//! Real headless actor and loopback doubles. No discovery, installed runtime or window.
use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};
use pfl_desktop::session::{ApplicationSession, Mode, Reply, Request};
use pfl_domain::*;
use pfl_storage::SqliteStore;
use serde_json::{Value, json};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Clone)]
struct Mock {
    metadata: Arc<Mutex<Value>>,
    chats: Arc<AtomicUsize>,
}
fn local() -> Value {
    json!({"details":{"format":"gguf"},"model_info":{"general.architecture":"llama","general.parameter_count":1000}})
}
fn server(metadata: Value) -> (tokio::runtime::Runtime, String, Mock) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let state = Mock {
        metadata: Arc::new(Mutex::new(metadata)),
        chats: Arc::new(AtomicUsize::new(0)),
    };
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let app=Router::new()
        .route("/api/tags",get(||async {Json(json!({"models":[{"name":"ordinary-alias"}]}))}))
        .route("/api/show",post(|State(s):State<Mock>|async move {Json(s.metadata.lock().unwrap().clone())}))
        .route("/api/chat",post(|State(s):State<Mock>|async move {
            s.chats.fetch_add(1,Ordering::SeqCst);
            "{\"message\":{\"content\":\"SYNTHETIC recorded local response\"},\"done\":true,\"done_reason\":\"stop\"}\n"
        }))
        .route("/v1/chat/completions",post(|State(s):State<Mock>|async move {
            s.chats.fetch_add(1,Ordering::SeqCst);
            "data: {\"choices\":[{\"delta\":{\"content\":\"SYNTHETIC local answer\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n"
        })).with_state(state.clone());
    runtime.spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (runtime, base, state)
}
fn until(session: &ApplicationSession, predicate: impl Fn(&Reply) -> bool) -> Reply {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(8) {
        for reply in session.drain() {
            if predicate(&reply) {
                return reply;
            }
            if let Reply::Error(message) = reply {
                panic!("unexpected actor error: {message}");
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("actor deadline");
}
fn session() -> (Arc<SqliteStore>, ApplicationSession, Project) {
    let store = Arc::new(SqliteStore::in_memory().unwrap());
    let mut settings = store.settings().unwrap();
    settings.profile = SetupProfile::Full;
    store.save_settings(&settings).unwrap();
    let session = ApplicationSession::with_replay_provider(
        store.clone(),
        Arc::new(pfl_workflow::ReplayProvider::all_workflows()),
    )
    .unwrap();
    until(&session, |r| matches!(r, Reply::Projects(_)));
    session
        .request(Request::Create(Intake {
            title: "Synthetic locality fixture".into(),
            description: "SYNTHETIC authored test words not an actual invention ".repeat(12),
            ..Default::default()
        }))
        .unwrap();
    let Reply::Opened(project, _) = until(&session, |r| matches!(r, Reply::Opened(..))) else {
        unreachable!()
    };
    (store, session, project)
}
fn start(session: &ApplicationSession, project: &Project, key: &str) {
    session
        .request(Request::Start {
            project: project.id.clone(),
            kind: WorkflowKind::Feasibility,
            idempotency_key: key.into(),
            authorization: Authorization {
                synthetic_data: true,
                local_inference: true,
                ..Default::default()
            },
        })
        .unwrap();
}
fn start_selected(session: &ApplicationSession, project: &Project, key: &str, kind: WorkflowKind) {
    session
        .request(Request::StartSelected {
            project: project.id.clone(),
            kind,
            idempotency_key: key.into(),
            authorization: Authorization {
                synthetic_data: true,
                local_inference: true,
                ..Default::default()
            },
            claims_revision: None,
            specification_revision: None,
        })
        .unwrap();
}
fn stop(session: &ApplicationSession) {
    session.request(Request::Shutdown).unwrap();
    until(session, |r| matches!(r, Reply::Stopped));
}
fn connection(store: &SqliteStore, base: &str) {
    store
        .save_connection(&ApiConnection {
            id: "conn-locality".into(),
            name: "loopback fixture".into(),
            base_url: base.into(),
            model: Some("ordinary-alias".into()),
            key_ref: None,
        })
        .unwrap();
}

#[test]
fn setup_list_is_typed_and_cloud_setup_never_activates_local_mode() {
    let (_runtime, base, mock) = server(json!({"remote_model":"cloud-alias"}));
    let (store, session, project) = session();
    session
        .request(Request::ListLocalModels {
            endpoint: base.clone(),
            request_id: 42,
        })
        .unwrap();
    let Reply::LocalModels {
        endpoint,
        request_id,
        result,
    } = until(&session, |r| matches!(r, Reply::LocalModels { .. }))
    else {
        unreachable!()
    };
    assert_eq!(endpoint, base);
    assert_eq!(request_id, 42);
    let rows = result.unwrap();
    assert_eq!(
        rows[0].locality,
        pfl_workflow::local_discovery::ModelLocality::Cloud
    );
    session
        .request(Request::Configure(Mode::Local {
            endpoint: base,
            model: "ordinary-alias".into(),
        }))
        .unwrap();
    let Reply::Error(message) = until(&session, |r| matches!(r, Reply::Error(_))) else {
        unreachable!()
    };
    assert!(message.contains("locality"));
    start(&session, &project, "no-mode");
    let Reply::Error(message) = until(&session, |r| matches!(r, Reply::Error(_))) else {
        unreachable!()
    };
    assert!(message.contains("Choose recorded replay"));
    assert!(store.history(&project.id).unwrap().is_empty());
    assert_eq!(mock.chats.load(Ordering::SeqCst), 0);
    stop(&session);
}

#[test]
fn changed_metadata_after_successful_setup_blocks_the_start() {
    let (_runtime, base, mock) = server(local());
    let (store, session, project) = session();
    session
        .request(Request::Configure(Mode::Local {
            endpoint: base,
            model: "ordinary-alias".into(),
        }))
        .unwrap();
    until(&session, |r| {
        matches!(r, Reply::Configured(Mode::Local { .. }))
    });
    *mock.metadata.lock().unwrap() = json!({"remote_host":"https://cloud.invalid"});
    start(&session, &project, "changed");
    until(
        &session,
        |r| matches!(r,Reply::Error(message) if message.contains("locality")),
    );
    assert!(store.history(&project.id).unwrap().is_empty());
    assert_eq!(mock.chats.load(Ordering::SeqCst), 0);
    stop(&session);
}

#[test]
fn workflow_stage_and_next_run_connection_routes_cannot_bypass_cloud_rejection() {
    let (_runtime, base, mock) = server(json!({"remote_model":"cloud-alias"}));
    for route in ["workflow-feasibility", "stage-prior-art", "override"] {
        let (store, session, project) = session();
        connection(&store, &base);
        session.request(Request::Configure(Mode::Replay)).unwrap();
        until(&session, |r| matches!(r, Reply::Configured(Mode::Replay)));
        if route == "override" {
            session
                .request(Request::SetOverride {
                    provider: Some("conn-locality".into()),
                })
                .unwrap();
        } else {
            store
                .set_assignment(
                    &project.id,
                    &ModelAssignment {
                        surface: route.into(),
                        rank: 0,
                        provider: "conn-locality".into(),
                        model: Some("ordinary-alias".into()),
                        effort: None,
                    },
                )
                .unwrap();
        }
        start(&session, &project, route);
        until(
            &session,
            |r| matches!(r,Reply::Error(message) if message.contains("locality")),
        );
        assert!(
            store.history(&project.id).unwrap().is_empty(),
            "{route} silently fell back"
        );
        stop(&session);
    }
    assert_eq!(mock.chats.load(Ordering::SeqCst), 0);
}

#[test]
fn a_local_override_records_actual_checkpoints_then_expires_instead_of_sticking() {
    let (_runtime, base, mock) = server(local());
    let (store, session, project) = session();
    connection(&store, &base);
    session.request(Request::Configure(Mode::Replay)).unwrap();
    until(&session, |r| matches!(r, Reply::Configured(Mode::Replay)));
    session
        .request(Request::SetOverride {
            provider: Some("conn-locality".into()),
        })
        .unwrap();
    start(&session, &project, "one-shot");
    let completed = until(
        &session,
        |r| matches!(r,Reply::Poll{snapshot,..} if snapshot.outcome==RunOutcome::Completed),
    );
    let Reply::Poll { snapshot, .. } = completed else {
        unreachable!()
    };
    assert_eq!(snapshot.input.provider.kind, ProviderKind::Local);
    assert!(
        snapshot
            .checkpoints
            .iter()
            .all(|cp| cp.execution_location() == ExecutionLocation::Local)
    );
    assert_eq!(mock.chats.load(Ordering::SeqCst), 6);
    start_selected(
        &session,
        &project,
        "selected-baseline-again",
        WorkflowKind::Feasibility,
    );
    let Reply::Poll { snapshot, .. } = until(
        &session,
        |r| matches!(r,Reply::Poll{snapshot,..} if snapshot.outcome==RunOutcome::Completed),
    ) else {
        unreachable!()
    };
    assert_eq!(snapshot.input.provider.kind, ProviderKind::Replay);
    assert!(
        snapshot
            .checkpoints
            .iter()
            .all(|cp| cp.execution_location() == ExecutionLocation::Replay)
    );
    assert_eq!(mock.chats.load(Ordering::SeqCst), 6);
    session
        .request(Request::SetOverride {
            provider: Some("conn-locality".into()),
        })
        .unwrap();
    start_selected(
        &session,
        &project,
        "selected-one-shot",
        WorkflowKind::Feasibility,
    );
    let Reply::Poll { snapshot, .. } = until(
        &session,
        |r| matches!(r,Reply::Poll{snapshot,..} if snapshot.outcome==RunOutcome::Completed),
    ) else {
        unreachable!()
    };
    assert_eq!(snapshot.input.provider.kind, ProviderKind::Local);
    assert!(
        snapshot
            .checkpoints
            .iter()
            .all(|cp| cp.execution_location() == ExecutionLocation::Local)
    );
    assert_eq!(mock.chats.load(Ordering::SeqCst), 12);
    start(&session, &project, "plain-baseline-again");
    let Reply::Poll { snapshot, .. } = until(
        &session,
        |r| matches!(r,Reply::Poll{snapshot,..} if snapshot.outcome==RunOutcome::Completed),
    ) else {
        unreachable!()
    };
    assert_eq!(snapshot.input.provider.kind, ProviderKind::Replay);
    assert_eq!(mock.chats.load(Ordering::SeqCst), 12);
    stop(&session);
}

#[test]
fn selected_starts_check_each_workflows_stage_and_workflow_assignments_before_inference() {
    let (_runtime, base, mock) = server(json!({"remote_model":"cloud-alias"}));
    for kind in WorkflowKind::ALL {
        for surface in [
            format!("workflow-{}", kind.slug()),
            format!("stage-{}", kind.stages()[0].slug()),
        ] {
            let (store, session, project) = session();
            connection(&store, &base);
            session.request(Request::Configure(Mode::Replay)).unwrap();
            until(&session, |r| matches!(r, Reply::Configured(Mode::Replay)));
            store
                .set_assignment(
                    &project.id,
                    &ModelAssignment {
                        surface,
                        rank: 0,
                        provider: "conn-locality".into(),
                        model: Some("ordinary-alias".into()),
                        effort: None,
                    },
                )
                .unwrap();
            start_selected(&session, &project, "selected-blocked", kind);
            until(
                &session,
                |r| matches!(r,Reply::Error(message) if message.contains("locality")),
            );
            assert!(store.history(&project.id).unwrap().is_empty());
            stop(&session);
        }
    }
    assert_eq!(mock.chats.load(Ordering::SeqCst), 0);
}

#[test]
fn an_unrelated_workflows_cloud_stage_does_not_block_either_feasibility_start_path() {
    let (_runtime, base, mock) = server(json!({"remote_model":"cloud-alias"}));
    let (store, session, project) = session();
    connection(&store, &base);
    session.request(Request::Configure(Mode::Replay)).unwrap();
    until(&session, |r| matches!(r, Reply::Configured(Mode::Replay)));
    store
        .set_assignment(
            &project.id,
            &ModelAssignment {
                surface: format!("stage-{}", WorkflowKind::Claims.stages()[0].slug()),
                rank: 0,
                provider: "conn-locality".into(),
                model: Some("ordinary-alias".into()),
                effort: None,
            },
        )
        .unwrap();
    start(&session, &project, "unrelated-plain");
    let Reply::Poll { snapshot, .. } = until(
        &session,
        |r| matches!(r,Reply::Poll{snapshot,..} if snapshot.outcome==RunOutcome::Completed),
    ) else {
        unreachable!()
    };
    assert_eq!(snapshot.input.provider.kind, ProviderKind::Replay);
    start_selected(
        &session,
        &project,
        "unrelated-selected",
        WorkflowKind::Feasibility,
    );
    let Reply::Poll { snapshot, .. } = until(
        &session,
        |r| matches!(r,Reply::Poll{snapshot,..} if snapshot.outcome==RunOutcome::Completed),
    ) else {
        unreachable!()
    };
    assert_eq!(snapshot.input.provider.kind, ProviderKind::Replay);
    assert!(
        snapshot
            .input
            .provider_plan
            .iter()
            .all(|provider| provider.kind == ProviderKind::Replay)
    );
    assert_eq!(mock.chats.load(Ordering::SeqCst), 0);
    stop(&session);
}

#[test]
fn listing_success_and_failure_both_echo_endpoint_and_refresh_identity() {
    let (_runtime, base, mock) = server(local());
    let (_store, session, _project) = session();
    let expected = [
        (10, base.clone()),
        (11, base),
        (12, "not a URL".into()),
        (13, "not a URL".into()),
    ];
    for (request_id, endpoint) in &expected {
        session
            .request(Request::ListLocalModels {
                endpoint: endpoint.clone(),
                request_id: *request_id,
            })
            .unwrap();
    }
    let start = Instant::now();
    let mut replies = Vec::new();
    while replies.len() < expected.len() && start.elapsed() < Duration::from_secs(8) {
        for reply in session.drain() {
            match reply {
                Reply::LocalModels {
                    endpoint,
                    request_id,
                    result,
                } => replies.push((request_id, endpoint, result)),
                Reply::Error(message) => panic!("listing error lost request identity: {message}"),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(replies.len(), 4);
    for ((id, endpoint, result), (expected_id, expected_endpoint)) in replies.iter().zip(&expected)
    {
        assert_eq!(id, expected_id);
        assert_eq!(endpoint, expected_endpoint);
        assert_eq!(result.is_ok(), *id < 12);
    }
    assert_eq!(mock.chats.load(Ordering::SeqCst), 0);
    stop(&session);
}
