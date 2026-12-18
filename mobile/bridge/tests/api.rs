static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
use ebbstreet_mobile::{ebb_command, ebb_free};
use serde_json::Value;
use std::ffi::{CStr, CString};

fn call(input: &str) -> Value {
    let text = CString::new(input).unwrap();
    // SAFETY: supply a live NUL-terminated string, copy the result, then free it once.
    unsafe {
        let raw = ebb_command(text.as_ptr());
        assert!(!raw.is_null());
        let result = serde_json::from_slice(CStr::from_ptr(raw).to_bytes()).unwrap();
        ebb_free(raw);
        result
    }
}

#[test]
fn opening_the_harbor_returns_the_first_forecast() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    call("new");
    let state = call("state");
    assert_eq!(state["tide"], "Low");
    assert_eq!(state["money"], 70);
    assert_eq!(state["low"], 6);
    assert_eq!(state["high"], 0);
    assert_eq!(state["delivery"], 14);
}

#[test]
fn the_phone_runs_the_same_ferry_challenge_as_native_desktop() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    call("new");
    call("ferry");
    let won = call("advance 6000");
    assert_eq!(won["hash"], "76fa8d44ed996bd5");
    assert_eq!(won["status"], "Won");
    assert_eq!(call("new")["tick"], 0);
}

#[test]
fn the_phone_previews_projects_and_rejects_impossible_orders_atomically() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let original = call("new");
    let trial = call("preview homes");
    assert_eq!(trial["high"], 3);
    assert_eq!(trial["money"], 20);
    assert!(call("bridge")["error"].is_string());
    assert_eq!(call("state"), original);
}

#[test]
fn mobile_roundtrip_validates_a_save_before_replacing_the_live_city() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    call("new");
    call("homes");
    let original = call("advance 271");
    let text = call("save")["save"].as_str().unwrap().to_owned();
    call("new");
    assert_eq!(call(&format!("load {text}")), original);
    assert!(call("load {}")["error"].is_string());
    assert_eq!(call("state"), original);
}

#[test]
fn clients_can_display_the_engine_price_even_for_an_unaffordable_bridge() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    call("new");
    let rejected = call("preview bridge");
    assert!(rejected["error"].is_string());
    assert_eq!(
        rejected["costs"],
        serde_json::json!({
            "lane": 0, "ferry": 16, "bridge": 100, "causeway": 10, "homes": 50
        })
    );
}

#[test]
fn every_snapshot_advertises_the_protocol_revision() {
    let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for input in ["new", "preview ferry", "hello", "save"] {
        assert_eq!(call(input)["abi"], 1);
    }
}
