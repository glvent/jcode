use super::*;
fn sha(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(super) fn output() -> Result<ToolOutput> {
    let text = match build::BuildManifest::load() {
        Ok(m) => match m.history.iter().max_by_key(|b| b.built_at) {
            Some(b) if sha(&b.full_hash) => format!(
                "Last successful local build: {} {}{}\n",
                b.built_at,
                b.full_hash,
                if b.dirty { " (dirty build)" } else { "" }
            ),
            None => "No successful local build recorded.\n".into(),
            _ => "Local build metadata invalid.\n".into(),
        },
        Err(_) => "Local build history unavailable.\n".into(),
    };
    Ok(ToolOutput::new(text))
}
