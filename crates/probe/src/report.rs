//! The probe's lines: one per thing looked at, each PASS, FAIL or SKIP.

use std::io::{self, BufRead, Write};

#[derive(Debug, Default)]
pub struct Report {
    passed: u32,
    failed: u32,
    skipped: u32,
}

impl Report {
    pub fn pass(&mut self, line: &str, what: &str) {
        self.passed += 1;
        println!("{line} PASS  {what}");
    }

    pub fn fail(&mut self, line: &str, what: &str) {
        self.failed += 1;
        println!("{line} FAIL  {what}");
    }

    // Used only by a probe built without frames.
    #[cfg_attr(feature = "kde", allow(dead_code))]
    pub fn skip(&mut self, line: &str, why: &str) {
        self.skipped += 1;
        println!("{line} SKIP  {why}");
    }

    pub fn summary(&self) -> String {
        format!("{} passed, {} failed, {} skipped.", self.passed, self.failed, self.skipped)
    }

    pub fn all_passed(&self) -> bool {
        self.failed == 0 && self.skipped == 0
    }
}

/// Asks the person a yes-or-no question. Anything but `y` or `yes` is no.
pub fn asked_yes(question: &str) -> bool {
    print!("{question} (y/n) ");
    let _ = io::stdout().flush();
    let mut answer = String::new();
    let _ = io::stdin().lock().read_line(&mut answer);
    matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}
