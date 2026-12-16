// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hub card's example must be the whole runnable file, not a fragment: read `example_lines` from
//! `easyants-card.toml`, check they cover `examples/quickstart.rs` (with its `use` and `fn main`), and run it.

use std::process::Command;

fn card_value(key: &str) -> String {
    let card = std::fs::read_to_string("easyants-card.toml").unwrap();
    let line = card
        .lines()
        .find(|l| l.starts_with(key))
        .unwrap_or_else(|| panic!("{key} missing from the card"));
    line.split_once('=').unwrap().1.trim().to_string()
}

#[test]
fn card_example_lines_cover_the_whole_runnable_file() {
    let path = card_value("example_path").trim_matches('"').to_string();
    let nums: Vec<usize> = card_value("example_lines")
        .trim_matches(['[', ']'])
        .split(',')
        .map(|n| n.trim().parse().unwrap())
        .collect();
    assert_eq!(nums.len(), 2);
    let file = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = file.lines().collect();
    let shown = lines[nums[0] - 1..nums[1]].join("\n");
    assert!(shown.contains("use secretant::"), "snippet has no `use`");
    assert!(shown.contains("fn main"), "snippet has no `fn main`");
    assert!(nums[1] <= lines.len(), "range runs past the file");
    assert!(
        nums[1] - nums[0] < 10,
        "the hub card allows at most 10 example lines"
    );
    assert!(
        !card_value("install_snippet").contains('@'),
        "install snippet pins a stale version"
    );
}

#[test]
fn card_example_file_runs() {
    let out = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--locked", "--example", "quickstart"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
