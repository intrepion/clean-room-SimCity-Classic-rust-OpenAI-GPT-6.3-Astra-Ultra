use ebbstreet_server::app;
use reqwest::{Client, StatusCode};
use tokio::net::TcpListener;

const HOST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PLANNER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

async fn start(db: &std::path::Path) -> String {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let router = app(db, HOST, PLANNER).unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://127.0.0.1:{port}/ebbstreet.v1.Harbor")
}

#[tokio::test]
async fn protects_reads_before_accepting_any_input() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    let response = client().post(format!("{base}/Read")).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

use ebbstreet_engine::City;
use serde_json::{Value, json};
fn client() -> Client {
    Client::builder().no_proxy().build().unwrap()
}
fn rpc(base: &str, token: &str, method: &str) -> reqwest::RequestBuilder {
    client()
        .post(format!("{base}/{method}"))
        .bearer_auth(token)
        .header("Connect-Protocol-Version", "1")
}
async fn read(base: &str) -> Value {
    rpc(base, HOST, "Read")
        .json(&json!({}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap()
}
#[tokio::test]
async fn host_reads_exportable_initial_city() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    let snapshot = read(&base).await;
    assert_eq!(snapshot["revision"], "1");
    assert_eq!(
        City::load(snapshot["saveJson"].as_str().unwrap()).unwrap(),
        City::new(42)
    );
}

#[test]
fn rejects_invalid_or_shared_credentials_at_startup() {
    for key in ["", HOST, "short", &"g".repeat(64)] {
        assert!(app(std::path::Path::new(":memory:"), HOST, key).is_err());
    }
}

async fn submit(base: &str, token: &str, action: Value) -> reqwest::Response {
    rpc(base, token, "Submit")
        .json(&action)
        .send()
        .await
        .unwrap()
}
fn ferry() -> Value {
    json!({"expectedRevision":"1","requestId":"planner-1","project":"ferry"})
}
#[tokio::test]
async fn planner_builds_and_host_sees_result_on_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("coop.db");
    let base = start(&db).await;
    let response = submit(&base, PLANNER, ferry()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let planned = response.json::<Value>().await.unwrap();
    let reopened = read(&start(&db).await).await;
    assert_eq!(reopened["revision"], "2");
    assert_eq!(reopened["coins"], "54");
    assert_eq!(reopened["saveJson"], planned["saveJson"]);
}
#[tokio::test]
async fn uses_engine_for_project_costs_and_rejects_invalid_builds() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    for (i, project) in ["causeway", "lane", "homes"].iter().enumerate() {
        let body =
            json!({"expectedRevision":i+1,"requestId":format!("project-{i}"),"project":project});
        assert_eq!(submit(&base, HOST, body).await.status(), StatusCode::OK);
    }
    let current = read(&base).await;
    assert_eq!(current["coins"], "10");
    for (project, reason) in [("bridge", "Insufficient funds"), ("homes", "Already built")] {
        let body = json!({"expectedRevision":"4","requestId":project,"project":project});
        let error = submit(&base, HOST, body)
            .await
            .json::<Value>()
            .await
            .unwrap();
        assert_eq!(error["message"], reason);
        assert_eq!(read(&base).await, current);
    }
}

#[tokio::test]
async fn two_writers_must_reconcile_after_a_race() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("coop.db");
    let a = start(&db).await;
    let b = start(&db).await;
    let homes = json!({"expectedRevision":"1","requestId":"host-1","project":"homes"});
    let (one, two) = tokio::join!(submit(&a, HOST, homes), submit(&b, PLANNER, ferry()));
    let (loser, retry) = if one.status().is_success() {
        (two, "ferry")
    } else {
        (one, "homes")
    };
    assert_eq!(loser.status(), StatusCode::CONFLICT);
    assert_eq!(loser.json::<Value>().await.unwrap()["code"], "aborted");
    let revision = read(&a).await["revision"].clone();
    assert_eq!(revision, "2");
    let reconsidered = json!({"expectedRevision":revision,"requestId":"reviewed","project":retry});
    assert!(submit(&a, HOST, reconsidered).await.status().is_success());
    assert_eq!(read(&b).await["coins"], "4");
}

fn advance() -> Value {
    json!({"expectedRevision":"2","requestId":"host-time","ticks":6000})
}
#[tokio::test]
async fn only_host_can_run_time_and_results_match_local_replay() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    submit(&base, PLANNER, ferry())
        .await
        .error_for_status()
        .unwrap();
    assert_eq!(
        submit(&base, PLANNER, advance()).await.status(),
        StatusCode::FORBIDDEN
    );
    let end = submit(&base, HOST, advance())
        .await
        .error_for_status()
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    let mut city = City::new(42);
    city.apply(ebbstreet_engine::Command::Build(
        ebbstreet_engine::Crossing::Ferry,
    ))
    .unwrap();
    city.advance(6000);
    assert_eq!(end["saveJson"], city.save());
    assert_eq!(end["stateHash"], format!("{:016x}", city.hash()));
}
#[tokio::test]
async fn rejects_out_of_range_or_ambiguous_commands_without_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    for patch in [
        json!({"ticks":1}),
        json!({"project":"","ticks":6001}),
        json!({"requestId":"x".repeat(65)}),
        json!({"requestId":"spaces invalid"}),
        json!({"expectedRevision":0}),
        json!({"project":"taxes"}),
    ] {
        let mut order = ferry();
        order
            .as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        assert_eq!(
            submit(&base, HOST, order).await.status(),
            StatusCode::BAD_REQUEST
        );
    }
    assert_eq!(read(&base).await["revision"], "1");
}

#[tokio::test]
async fn safe_retry_after_lost_response_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("coop.db");
    let base = start(&db).await;
    submit(&base, PLANNER, ferry())
        .await
        .error_for_status()
        .unwrap();
    let end = submit(&base, HOST, advance())
        .await
        .json::<Value>()
        .await
        .unwrap();
    let restarted = start(&db).await;
    let retry = submit(&restarted, PLANNER, ferry())
        .await
        .error_for_status()
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    assert_eq!(retry["appliedRevision"], "2");
    assert_eq!(retry["revision"], "3");
    assert_eq!(retry["stateHash"], end["stateHash"]);
    let reused = json!({"expectedRevision":"3","requestId":"planner-1","project":"homes"});
    assert_eq!(
        submit(&restarted, PLANNER, reused).await.status(),
        StatusCode::CONFLICT
    );
    assert_eq!(read(&restarted).await["revision"], "3");
}

#[test]
fn server_fails_closed_when_no_tokens_are_set() {
    let dir = tempfile::tempdir().unwrap();
    let process = std::process::Command::new(env!("CARGO_BIN_EXE_ebbstreet-server"))
        .env_remove("EBBSTREET_HOST_TOKEN")
        .env_remove("EBBSTREET_PLANNER_TOKEN")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(!process.status.success());
    assert!(String::from_utf8_lossy(&process.stderr).contains("EBBSTREET_HOST_TOKEN"));
    assert!(!dir.path().join("saves/coop.sqlite3").exists());
}

#[tokio::test]
async fn limits_request_bodies_before_decoding() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    let response = rpc(&base, HOST, "Read")
        .header("content-type", "application/json")
        .body(format!("{}{{}}", " ".repeat(4096)))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}
#[tokio::test]
async fn rate_limits_each_role_and_unknown_credentials_separately() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    for (key, status) in [(HOST, StatusCode::OK), ("wrong", StatusCode::UNAUTHORIZED)] {
        for _ in 0..60 {
            let r = rpc(&base, key, "Read")
                .json(&json!({}))
                .send()
                .await
                .unwrap();
            assert_eq!(r.status(), status);
        }
        assert_eq!(
            rpc(&base, key, "Read")
                .json(&json!({}))
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::TOO_MANY_REQUESTS
        );
    }
    assert_eq!(
        rpc(&base, PLANNER, "Read")
            .json(&json!({}))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn requires_unary_connect_protocol_version_and_content_type() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    let missing = client()
        .post(format!("{base}/Read"))
        .bearer_auth(HOST)
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), StatusCode::BAD_REQUEST);
    let invalid = rpc(&base, HOST, "Read")
        .body("{}")
        .header("content-type", "text/plain")
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[tokio::test]
async fn binary_protobuf_and_json_clients_share_the_same_city() {
    use buffa::Message;
    use ebbstreet_server::ebbstreet::v1::{Snapshot, SubmitRequest};
    let dir = tempfile::tempdir().unwrap();
    let base = start(&dir.path().join("coop.db")).await;
    let order = SubmitRequest {
        expected_revision: 1,
        request_id: "binary".into(),
        project: "ferry".into(),
        ..Default::default()
    };
    let response = rpc(&base, PLANNER, "Submit")
        .header("content-type", "application/proto")
        .body(order.encode_to_vec())
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert_eq!(response.headers()["content-type"], "application/proto");
    let proto = Snapshot::decode_from_slice(&response.bytes().await.unwrap()).unwrap();
    assert_eq!(proto.applied_revision, 2);
    assert_eq!(read(&base).await["saveJson"], proto.save_json);
}

#[test]
fn refuses_unrelated_database_without_modifying_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("other.db");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE unrelated(id INTEGER);")
        .unwrap();
    assert!(app(&path, HOST, PLANNER).is_err());
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .unwrap(),
        0
    );
    db.execute_batch("PRAGMA user_version=2;").unwrap();
    assert!(app(&path, HOST, PLANNER).is_err());
}
