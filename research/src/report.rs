use crate::{Result, Run};
use std::{fs::File, io::Write, path::Path};

/// Recompute all summaries from raw batches, including when loading older runs.
pub fn chart(path: &Path, runs: &[&Run]) -> Result<()> {
    let mut data = Vec::new();
    for run in runs {
        let stats = run
            .samples
            .series
            .iter()
            .map(|s| s.summary())
            .collect::<Result<Vec<_>>>()?;
        data.push((run, stats));
    }
    // The report may contain user-supplied metadata. Prevent script end tags.
    let escaped = serde_json::to_string(&data)?.replace('<', "\\u003c");
    let html = include_str!("report.html").replace("%%DATA%%", &escaped);
    File::create_new(path)?.write_all(html.as_bytes())?;
    Ok(())
}
