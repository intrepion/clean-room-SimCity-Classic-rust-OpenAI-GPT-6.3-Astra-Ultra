//! Render a desktop survey without rebuilding or executing its clients.
use serde_json::Value;
use std::{env, fmt::Write as _, fs, io::Write as _, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const CLIENTS: [(&str, &str); 6] = [
    ("raw", "Raw wgpu"),
    ("egui", "egui"),
    ("gpui", "GPUI"),
    ("iced", "Iced"),
    ("slint", "Slint"),
    ("no-ui", "No UI"),
];

fn text(value: &Value) -> String {
    escape(value.as_str().unwrap_or("Unavailable"))
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn status(data: &Value, key: &str) -> &'static str {
    if data["replay_requested"] != true {
        return "Not requested";
    }
    let replay = &data["clients"][key]["replay"];
    match replay["status"].as_str() {
        Some("match")
            if replay["exit_code"] == 0
                && data["expected_replay"].is_string()
                && replay["stdout"] == data["expected_replay"] =>
        {
            "Match"
        }
        Some("mismatch" | "match") => "Mismatch",
        Some("failed") => "Failed",
        Some("timeout") => "Timeout",
        Some("missing") => "Missing executable",
        _ => "Unavailable",
    }
}
const METRICS: [(&str, &str, &str); 6] = [
    (
        "Packages",
        "/graph/dependencies",
        "Reachable normal and build dependencies, excluding the application root.",
    ),
    (
        "Links",
        "/graph/edges",
        "Unique package links including links from the root.",
    ),
    (
        "Depth",
        "/graph/depth",
        "Longest dependency path measured in links.",
    ),
    (
        "Duplicates",
        "/graph/duplicate_names",
        "Package names with multiple resolved versions. Expand a client for the list.",
    ),
    (
        "Rust lines",
        "/lines/rust",
        "Physical lines in client Rust sources, including comments and inline tests. See details for other languages.",
    ),
    (
        "Binary",
        "/executable_bytes",
        "Existing executable in MiB rounded to the nearest whole unit. Exact bytes appear below. Freshness and stripping are unverified.",
    ),
];
fn charts(clients: &Value, html: &mut String) -> std::fmt::Result {
    html.push_str("<fieldset><legend>Compare footprints</legend>");
    for (i, (label, path, note)) in METRICS.iter().enumerate() {
        let checked = if i == 0 { "checked" } else { "" };
        write!(
            html,
            "<input type=radio name=metric id=m{i} {checked}><label for=m{i}>{label}</label><figure><figcaption>{note}</figcaption>"
        )?;
        let rows =
            CLIENTS.map(|(key, name)| (name, clients[key].pointer(path).and_then(Value::as_u64)));
        let max = rows.iter().filter_map(|r| r.1).max().unwrap_or(0).max(1);
        for (name, value) in rows {
            write!(html, "<div class=row><b>{name}</b>")?;
            if let Some(n) = value {
                let width = 100.0 * n as f64 / max as f64;
                let shown = if *path == "/executable_bytes" {
                    format!("{:.0} MiB", n as f64 / 1048576.0)
                } else {
                    n.to_string()
                };
                write!(
                    html,
                    "<span class=track aria-hidden=true><i style='width:{width}%'></i></span><strong>{shown}</strong>"
                )?;
            } else {
                html.push_str("<span></span><span>Unavailable</span>");
            }
            html.push_str("</div>");
        }
        html.push_str("</figure>");
    }
    html.push_str("</fieldset>");
    Ok(())
}
fn inspect(c: &Value, html: &mut String) -> std::fmt::Result {
    html.push_str("<dl>");
    for (name, path) in [
        ("Packages", "/graph/dependencies"),
        ("Direct", "/graph/direct"),
        ("Transitive only", "/graph/transitive_only"),
        ("Links", "/graph/edges"),
        ("Depth", "/graph/depth"),
        ("Multiple versions", "/graph/duplicate_names"),
        ("Rust lines", "/lines/rust"),
        ("Tests", "/lines/tests"),
        ("Build script", "/lines/build_script"),
        ("Slint markup", "/lines/slint"),
        ("WGSL", "/lines/wgsl"),
        ("Executable bytes", "/executable_bytes"),
    ] {
        let value = c
            .pointer(path)
            .and_then(Value::as_u64)
            .map(|n| n.to_string())
            .unwrap_or_else(|| "Unavailable".to_string());
        write!(html, "<div><dt>{name}</dt><dd>{value}</dd></div>")?;
    }
    html.push_str("</dl>");
    for value in [&c["error"], &c["replay"]["stdout"], &c["replay"]["error"]] {
        if value.is_string() {
            write!(html, "<pre>{}</pre>", text(value))?;
        }
    }
    if let Some(versions) = c["graph"]["duplicate_versions"]
        .as_object()
        .filter(|v| !v.is_empty())
    {
        html.push_str("<h3>Multiple versions</h3><ul>");
        for (name, versions) in versions {
            if let Some(list) = versions.as_array() {
                write!(
                    html,
                    "<li><code>{}</code> {}</li>",
                    escape(name),
                    list.iter().map(text).collect::<Vec<_>>().join(", ")
                )?;
            }
        }
        html.push_str("</ul>");
    }
    Ok(())
}
fn report(data: &Value) -> Result<String> {
    let clients = &data["clients"];
    if !CLIENTS.iter().any(|(key, _)| clients[*key].is_object()) {
        return Err("Expected desktop survey clients".into());
    }
    let dirty = match data["dirty"].as_bool() {
        Some(true) => "Uncommitted changes",
        Some(false) => "Clean checkout",
        None => "Unknown checkout",
    };
    let mut html = format!(
        "{HEAD}<header><div><small>EBBSTREET &nbsp; / &nbsp; FIRST CONTROLS</small>
<h1>Desktop study</h1><p>{} &nbsp;·&nbsp; {} &nbsp;·&nbsp; {dirty}</p></div>",
        text(&data["target"]),
        text(&data["profile"])
    );
    let matched = CLIENTS
        .iter()
        .filter(|(key, _)| status(data, key) == "Match")
        .count();
    let result = if data["replay_requested"] == true {
        format!("{matched} of 6 matched")
    } else {
        "Not requested".to_string()
    };
    write!(
        html,
        "<section><small>TWO-TICK REPLAY</small><h2>{result}</h2><code>{}</code></section></header>",
        text(&data["expected_replay"])
    )?;
    charts(clients, &mut html)?;
    html.push_str("<h2>Client details</h2><p>Expand a client for counts, replay output and package versions. Graphical baseline means No UI with the game world rendered.</p>");
    for (key, label) in CLIENTS {
        write!(
            html,
            "<details><summary>{label}<span>{}</span></summary>",
            status(data, key)
        )?;
        inspect(&clients[key], &mut html)?;
        html.push_str("</details>");
    }
    write!(
        html,
        "<footer><h2>Collection notes</h2><p>No frame times, startup times or build times were measured. These counts describe the selected builds and implementations. Matching the expected replay only checks the reported simulation outcome.</p><p>Physical line counts include blanks and comments. Shared crates and generated files are excluded. Missing values stay unavailable.</p><p>Study compiler &nbsp; <code>{}</code><br>Revision &nbsp; <code>{}</code></p></footer></main></html>",
        text(&data["study_compiler"]),
        text(&data["revision"])
    )?;
    Ok(html)
}
fn main() -> Result<()> {
    let [input, output]: [PathBuf; 2] = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "Usage: desktop-report INPUT.json OUTPUT.html")?;
    let data = serde_json::from_slice(&fs::read(input)?)?;
    let html = report(&data)?;
    fs::File::create_new(output)?.write_all(html.as_bytes())?;
    Ok(())
}

const HEAD: &str = r#"<!doctype html><html lang=en><meta charset=utf-8>
<meta name=viewport content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>Ebbstreet · Desktop study</title>
<style>
*{box-sizing:border-box}
body{margin:0;background:#f4f2e9;color:#123c42;font:1rem/1.5 system-ui,sans-serif;overflow-wrap:anywhere}
main{max-width:1080px;margin:auto;padding:clamp(1rem,4vw,3rem)}
header{display:flex;align-items:center;justify-content:space-between;gap:1rem;flex-wrap:wrap;padding:clamp(1rem,4vw,2rem);border-radius:16px;background:#113e46;color:#f8f8e9}
header p,header h2{margin:.35rem 0}
h1{font:600 clamp(2.3rem,5vw,3.6rem)/1.14 Georgia,serif;margin:.45rem 0}
small{letter-spacing:.14em;font-weight:bold;color:#ffcf76}
header code{font-size:.92rem;color:#b7eee5}
h2,legend{font-size:1.4rem;font-weight:700;letter-spacing:-.025em;margin:1.5rem 0 .4rem}
p{margin:.35rem 0 1rem}
fieldset{display:flex;flex-wrap:wrap;gap:.45rem;border:0;margin:1.55rem 0;padding:0;min-width:0}
legend{padding:0 0 .3rem}
input{position:absolute;clip-path:inset(50%);width:1px;height:1px}
label,summary{cursor:pointer;font-weight:600;border-radius:7px;padding:.55rem .9rem}
label{border:1px solid #86a6a3}
label:hover,summary:hover{background:#e2eee8}
input:checked + label{background:#12645f;color:white;border-color:#12645f}
input:focus-visible + label,summary:focus-visible{outline:3px solid #ac4d0d;outline-offset:2px}
figure{display:none;order:2;width:100%;margin:.55rem 0 0;padding:1.3rem;border-radius:14px;background:#fffef9;border:1px solid #d3dfd9}
input:checked + label + figure{display:block}
figcaption{margin-bottom:.8rem;color:#33585d}
.row{display:grid;grid-template-columns:6rem 1fr 7rem;align-items:center;gap:.8rem;min-height:2.65rem;text-align:right;font-variant-numeric:tabular-nums}
.row b{text-align:left}
.track,i{display:block;height:1rem;border-radius:4px;background:#e5eee9}
i{background:#137d78}
.row:last-child i{background:#aa660a}
details{border-top:1px solid #c1d1c9}
summary{padding:1rem .6rem}
summary span{float:right;font-weight:500}
details[open]{background:#fffef9}
dl,pre,ul,h3{margin:0 1rem;padding:1rem 0}
dl{display:grid;grid-template-columns:repeat(auto-fit,minmax(133px,1fr));gap:1rem}
dt{font-size:.88rem}
dd{font-size:1.15rem;font-weight:bold;margin:0}
ul{list-style:none;columns:17rem}
pre{white-space:pre-wrap}
code,pre{font-size:.93rem}
footer{border-top:2px solid #12645f;color:#33585d}
@media(max-width:540px){.row{grid-template-columns:5rem 1fr 5.5rem;font-size:.85rem;gap:.4rem}figure{padding:.8rem}label{padding:.45rem .6rem}}
@media print{figure{display:block}input,label{display:none}}
</style><main>"#;
