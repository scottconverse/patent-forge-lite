//! Synthetic loopback fixtures only. Never contacts an installed runtime.
use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};
use pfl_workflow::{providers::OpenAiCompatibleProvider, *};
use serde_json::{Value, json};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use tokio::net::TcpListener;

#[derive(Clone)]
struct Mock {
    show: Arc<Mutex<Value>>,
    chats: Arc<AtomicUsize>,
}

async fn server(show: Value) -> (String, Mock) {
    let state = Mock {
        show: Arc::new(Mutex::new(show)),
        chats: Arc::new(AtomicUsize::new(0)),
    };
    let app = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":"ordinary-alias"}]})) }))
        .route("/api/v0/models", get(|| async {Json(json!({"data":[{"id":"ordinary-alias","state":"loaded"}]}))}))
        .route("/v1/models", get(|| async {Json(json!({"data":[{"id":"ordinary-alias","owned_by":"ollama"}]}))}))
        .route("/api/show", post(|State(s): State<Mock>, Json(body): Json<Value>| async move {
            assert_eq!(body.as_object().unwrap().len(), 1, "metadata request carries no invention/prompt");
            assert!(body["model"].is_string());
            Json(s.show.lock().unwrap().clone())
        }))
        .route("/api/chat", post(|State(s): State<Mock>| async move {
            s.chats.fetch_add(1, Ordering::SeqCst);
            "{\"message\":{\"content\":\"SYNTHETIC answer\"},\"done\":true,\"done_reason\":\"stop\"}\n"
        }))
        .route("/v1/chat/completions", post(|State(s): State<Mock>| async move {
            s.chats.fetch_add(1, Ordering::SeqCst);
            "data: {\"choices\":[{\"delta\":{\"content\":\"SYNTHETIC answer\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n"
        }))
        .with_state(state.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (base, state)
}

fn local_metadata() -> Value {
    json!({"details":{"format":"gguf","family":"llama"},
           "model_info":{"general.architecture":"llama","general.parameter_count":1000}})
}

fn request(provider: &dyn Provider) -> ProviderRequest {
    ProviderRequest {
        run_id: RunId::new(),
        attempt_id: AttemptId::new(),
        stage: Stage::TechnicalRestatement,
        input: RunInput {
            kind: WorkflowKind::Feasibility,
            intake: Intake::default(),
            provider: provider.snapshot(),
            prompts: prompts::snapshot(WorkflowKind::Feasibility),
            authorization: Authorization {
                synthetic_data: true,
                local_inference: true,
                ..Default::default()
            },
            upstream: Upstream::default(),
            regeneration: None,
            provider_plan: vec![],
        },
        system_prompt: "SYNTHETIC test only".into(),
        user_prompt: "SYNTHETIC test only".into(),
        prior_outputs: vec![],
        effort: None,
    }
}

async fn generate(provider: &dyn Provider) -> Result<ProviderResponse> {
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    provider
        .generate(request(provider), CancellationToken::new(), tx)
        .await
}

#[tokio::test]
async fn remote_metadata_alias_never_generates_through_either_ollama_transport() {
    let (base, state) = server(json!({"remote_host":"https://cloud.invalid?key=DO-NOT-LOG",
                                    "remote_model":"private-cloud-model"}))
    .await;
    for provider in [
        Box::new(OllamaProvider::new(&base, "ordinary-alias").unwrap()) as Box<dyn Provider>,
        Box::new(OpenAiCompatibleProvider::new(&base, "ordinary-alias", None).unwrap()),
    ] {
        let result = generate(provider.as_ref()).await;
        assert!(
            result.is_err(),
            "remote metadata alias was accepted as local"
        );
        assert!(!result.unwrap_err().to_string().contains("DO-NOT-LOG"));
    }
    assert_eq!(state.chats.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn local_gguf_works_and_metadata_changes_are_rechecked_before_next_prompt() {
    let (base, state) = server(local_metadata()).await;
    for openai in [false, true] {
        *state.show.lock().unwrap() = local_metadata();
        let provider: Box<dyn Provider> = if openai {
            Box::new(
                OpenAiCompatibleProvider::new(format!("{base}/v1"), "ordinary-alias", None)
                    .unwrap(),
            )
        } else {
            Box::new(OllamaProvider::new(&base, "ordinary-alias").unwrap())
        };
        provider
            .check_ready(CancellationToken::new())
            .await
            .unwrap();
        assert_eq!(
            generate(provider.as_ref()).await.unwrap().text,
            "SYNTHETIC answer"
        );
        let before = state.chats.load(Ordering::SeqCst);
        state.show.lock().unwrap()["remote_model"] = json!("new-cloud-target");
        assert!(matches!(
            generate(provider.as_ref()).await,
            Err(Error::Locality(_))
        ));
        assert_eq!(
            state.chats.load(Ordering::SeqCst),
            before,
            "no stale locality cache"
        );
    }
}

#[tokio::test]
async fn missing_or_ambiguous_metadata_and_cloud_markers_never_generate() {
    let (base, state) = server(Value::Null).await;
    for value in [
        json!({}),
        Value::Null,
        json!({"error":"timeout malformed 401 unavailable 503"}),
        json!({"details":{"format":"gguf"}}),
        {
            let mut v = local_metadata();
            v["remote_host"] = Value::Null;
            v
        },
        {
            let mut v = local_metadata();
            v["remote_model"] = json!(false);
            v
        },
        {
            let mut v = local_metadata();
            v["remote_host"] = json!([]);
            v
        },
        {
            let mut v = local_metadata();
            v["remote_host"] = json!(" ");
            v
        },
        {
            let mut v = local_metadata();
            v["remote_model"] = json!("remote-target");
            v
        },
    ] {
        *state.show.lock().unwrap() = value;
        for provider in [
            Box::new(OllamaProvider::new(&base, "typed-alias").unwrap()) as Box<dyn Provider>,
            Box::new(OpenAiCompatibleProvider::new(&base, "typed-alias", None).unwrap()),
        ] {
            assert!(matches!(
                generate(provider.as_ref()).await,
                Err(Error::Locality(_))
            ));
        }
    }
    *state.show.lock().unwrap() = local_metadata();
    for model in [
        "deepseek-v4.1-flash:1017-cloud",
        "model:cloud",
        "MODEL:CLOUD",
    ] {
        let provider = OllamaProvider::new(&base, model).unwrap();
        assert!(matches!(generate(&provider).await, Err(Error::Locality(_))));
    }
    assert_eq!(state.chats.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn locality_errors_do_not_advance_the_ladder_even_with_fallback_words() {
    let (base, state) = server(json!({"error":"timeout malformed 401 unavailable 503"})).await;
    let fallback = Arc::new(ReplayProvider::all_workflows());
    let ladder = ladder::LadderProvider::new(vec![
        Arc::new(OllamaProvider::new(base, "ordinary-alias").unwrap()),
        fallback.clone(),
    ]);
    assert!(matches!(generate(&ladder).await, Err(Error::Locality(_))));
    assert_eq!(state.chats.load(Ordering::SeqCst), 0);
    assert_eq!(fallback.request_count(), 0);
    for cause in ["timeout", "malformed", "401", "unavailable", "503"] {
        assert!(!ladder::classify(&Error::Locality(cause.into())).advances());
    }
}

#[tokio::test]
async fn typed_discovery_shows_cloud_unverified_and_local_without_inference() {
    use local_discovery::{LocalKind, ModelLocality};
    let (base, state) = server(local_metadata()).await;
    for (metadata, expected) in [
        (local_metadata(), ModelLocality::Local),
        (json!({"remote_model":"cloud-alias"}), ModelLocality::Cloud),
        (json!({}), ModelLocality::Unverified),
    ] {
        *state.show.lock().unwrap() = metadata;
        for kind in [LocalKind::Ollama, LocalKind::LmStudio, LocalKind::LlamaCpp] {
            let rows = local_discovery::probe(&base, kind).await.unwrap();
            assert_eq!(
                rows[0].locality, expected,
                "declared discovery kind cannot bypass metadata"
            );
        }
        let views = providers::list_local_model_views(&base).await.unwrap();
        assert_eq!(views[0].locality, expected);
    }
    assert_eq!(state.chats.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn the_service_refuses_real_data_before_creating_a_run_for_cloud_aliases() {
    let (base, state) = server(json!({"remote_model":"cloud-alias"})).await;
    let store = Arc::new(pfl_storage::SqliteStore::in_memory().unwrap());
    let service = WorkflowService::new(
        store.clone(),
        Arc::new(OllamaProvider::new(base, "ordinary-alias").unwrap()),
        tokio::runtime::Handle::current(),
    );
    let mut settings = service.settings().await.unwrap();
    settings.profile = SetupProfile::Full;
    service.save_settings(settings).await.unwrap();
    let project = service
        .create_project(Intake {
            title: "Synthetic consent-path fixture".into(),
            description: "SYNTHETIC authored test words only ".repeat(20),
            ..Default::default()
        })
        .await
        .unwrap();
    let result = service
        .start_project(
            project.id.clone(),
            "blocked".into(),
            Authorization {
                real_data: true,
                local_inference: true,
                ..Default::default()
            },
        )
        .await;
    assert!(matches!(result, Err(Error::Locality(_))));
    assert!(service.history(project.id).await.unwrap().is_empty());
    assert_eq!(state.chats.load(Ordering::SeqCst), 0);
    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn metadata_redirects_are_not_followed_and_no_inference_is_sent() {
    let calls = Arc::new(AtomicUsize::new(0));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let target = format!("http://{}", listener.local_addr().unwrap());
    let hits = calls.clone();
    tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new().fallback(move || {
                let hits = hits.clone();
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    "unexpected"
                }
            }),
        )
        .await
        .unwrap();
    });
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new().route(
        "/api/show",
        post(move || {
            let target = target.clone();
            async move { axum::response::Redirect::temporary(&target) }
        }),
    );
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let provider = OllamaProvider::new(base, "ordinary-alias").unwrap();
    assert!(matches!(generate(&provider).await, Err(Error::Locality(_))));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn bad_status_malformed_and_timeout_metadata_are_hard_refusals_on_both_transports() {
    use axum::{http::StatusCode, response::IntoResponse};
    use std::time::Duration;
    for (status, delay) in [
        (StatusCode::NOT_FOUND, 0),
        (StatusCode::UNAUTHORIZED, 0),
        (StatusCode::INTERNAL_SERVER_ERROR, 0),
        (StatusCode::OK, 0),
        (StatusCode::OK, 3000),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let chats = Arc::new(AtomicUsize::new(0));
        let hits = chats.clone();
        let app = Router::new()
            .route("/api/tags", get(|| async { Json(json!({"models":[]})) }))
            .route(
                "/api/show",
                post(move || async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    (status, "<html>timeout malformed 401 503 DO-NOT-LOG</html>").into_response()
                }),
            )
            .fallback(move || {
                let hits = hits.clone();
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    "inference must not reach here"
                }
            });
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        for openai in [false, true] {
            let first: Arc<dyn Provider> = if openai {
                Arc::new(OpenAiCompatibleProvider::new(&base, "alias", None).unwrap())
            } else {
                Arc::new(OllamaProvider::new(&base, "alias").unwrap())
            };
            let fallback = Arc::new(ReplayProvider::all_workflows());
            let ladder = ladder::LadderProvider::new(vec![first, fallback.clone()]);
            let error = generate(&ladder).await.unwrap_err();
            assert!(matches!(error, Error::Locality(_)), "{error}");
            assert!(!error.to_string().contains("DO-NOT-LOG"));
            assert_eq!(fallback.request_count(), 0);
        }
        assert_eq!(chats.load(Ordering::SeqCst), 0);
    }
}

#[tokio::test]
async fn thirty_seven_slow_models_have_a_single_bounded_discovery_budget() {
    use std::time::{Duration, Instant};
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let calls = Arc::new(AtomicUsize::new(0));
    let hits = calls.clone();
    let app=Router::new()
        .route("/api/tags",get(||async {Json(json!({"models":(0..37).map(|i|json!({"name":format!("alias-{i}")})).collect::<Vec<_>>()}))}))
        .route("/api/ps",get(||async {Json(json!({"models":[]}))}))
        .route("/api/show",post(move || {let hits=hits.clone();async move {
            hits.fetch_add(1,Ordering::SeqCst);
            tokio::time::sleep(Duration::from_secs(3)).await;
            Json(local_metadata())
        }}));
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let start = Instant::now();
    let models = local_discovery::probe(&base, local_discovery::LocalKind::Ollama)
        .await
        .unwrap();
    eprintln!(
        "37 slow models: {} ms, {} metadata requests",
        start.elapsed().as_millis(),
        calls.load(Ordering::SeqCst)
    );
    assert!(
        start.elapsed() < Duration::from_secs(6),
        "not 37 sequential metadata timeouts"
    );
    assert_eq!(models.len(), 37);
    assert!(
        models
            .iter()
            .all(|m| m.locality == local_discovery::ModelLocality::Unverified)
    );
    assert!(calls.load(Ordering::SeqCst) <= 12);
}

#[tokio::test]
async fn direct_openai_loopback_calls_need_local_authorization_before_any_inference() {
    let (base, state) = server(local_metadata()).await;
    let provider = OpenAiCompatibleProvider::new(base, "ordinary-alias", None).unwrap();
    let mut request = request(&provider);
    request.input.authorization.local_inference = false;
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    assert!(matches!(
        provider
            .generate(request, CancellationToken::new(), tx)
            .await,
        Err(Error::Invalid(_))
    ));
    assert_eq!(state.chats.load(Ordering::SeqCst), 0);
}
