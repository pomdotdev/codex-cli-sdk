//! Structured output — get a typed JSON response from the agent.
//!
//! Uses `OutputSchema::Inline` to provide a JSON Schema. The agent's
//! response is guaranteed to conform to the schema, so you can
//! deserialize `turn.final_response` directly.
//!
//! ```bash
//! cargo run --example 06_structured_output
//! ```

use codex_cli_sdk::config::OutputSchema;
use codex_cli_sdk::{Codex, CodexConfig, ThreadOptions};
use serde::Deserialize;

/// The shape we expect back from the agent.
#[derive(Debug, Deserialize)]
struct CodeReview {
    summary: String,
    issues: Vec<Issue>,
    score: u8,
}

#[derive(Debug, Deserialize)]
struct Issue {
    file: String,
    line: Option<u32>,
    severity: String,
    message: String,
}

#[tokio::main]
async fn main() -> codex_cli_sdk::Result<()> {
    let schema = serde_json::json!({
        "type": "object",
        "required": ["summary", "issues", "score"],
        "properties": {
            "summary": {
                "type": "string",
                "description": "One-paragraph overall assessment"
            },
            "issues": {
                "type": "array",
                "items": {
                    "type": "object",
                    "required": ["file", "severity", "message"],
                    "properties": {
                        "file":     { "type": "string" },
                        "line":     { "type": "integer" },
                        "severity": { "type": "string", "enum": ["error", "warning", "info"] },
                        "message":  { "type": "string" }
                    }
                }
            },
            "score": {
                "type": "integer",
                "minimum": 0,
                "maximum": 10,
                "description": "Overall code quality score out of 10"
            }
        }
    });

    let codex = Codex::new(CodexConfig::default())?;
    let options = ThreadOptions::builder()
        .output_schema(OutputSchema::Inline(schema))
        .build();

    let mut thread = codex.start_thread(options);
    let turn = thread
        .run(
            "Review the Rust source files in src/ for code quality issues",
            Default::default(),
        )
        .await?;

    // Deserialize directly — the schema guarantees the shape
    let review: CodeReview =
        serde_json::from_str(&turn.final_response).expect("agent response should match the schema");

    println!("Score: {}/10", review.score);
    println!("Summary: {}", review.summary);

    if review.issues.is_empty() {
        println!("\nNo issues found.");
    } else {
        println!("\nIssues ({}):", review.issues.len());
        for issue in &review.issues {
            let location = issue
                .line
                .map(|l| format!("{}:{}", issue.file, l))
                .unwrap_or_else(|| issue.file.clone());
            println!("  [{:7}] {} — {}", issue.severity, location, issue.message);
        }
    }

    Ok(())
}
