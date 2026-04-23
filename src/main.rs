use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use genai::{
    Client,
    chat::{ChatMessage, ChatRequest},
};

mod prompts;

#[derive(Debug, Subcommand)]
pub enum Commands {
    #[clap(about = "Generate a git commit message")]
    GitCommit {
        #[clap(long, short, default_value = "gpt-5.1-2025-11-13")]
        model: Option<String>,
    },
    #[clap(about = "Generate a pull request message")]
    PullRequest {
        #[clap(long, short, default_value = "gpt-5.1-2025-11-13")]
        model: Option<String>,
    },
}

#[derive(Debug, clap::Parser)]
#[clap(author, version, bin_name = "konan", subcommand_required = true)]
pub struct App {
    #[clap(subcommand)]
    pub command: Commands,
}

#[tokio::main]
async fn main() -> Result<()> {
    let app = App::parse();
    match app.command {
        Commands::GitCommit { model } => {
            let message =
                git_commit_message(model.expect("We provided a default model").as_str()).await?;
            println!("{}", message);
            Ok(())
        }
        Commands::PullRequest { model } => {
            let message =
                git_pull_request_message(model.expect("We provided a default model").as_str())
                    .await?;
            println!("{}", message);
            Ok(())
        }
    }
}

async fn git_commit_message(model: &str) -> Result<String> {
    let git_diff_process = std::process::Command::new("git")
        .args(vec!["diff", "--staged", ":(exclude)*lock*"])
        .output()?;
    if git_diff_process.status.success() {
        let diff = String::from_utf8_lossy(&git_diff_process.stdout);
        if diff.is_empty() {
            anyhow::bail!("No changes detected in git diff");
        };
        let chat_req = ChatRequest::new(vec![
            ChatMessage::system(prompts::GIT_COMMIT_MESSAGE_SYSTEM_PROMPT),
            ChatMessage::user(diff.to_string()),
        ]);
        let client = Client::default();
        let chat_res = client
            .exec_chat(model, chat_req, None)
            .await
            .with_context(|| "Failed to create git diff chat completion")?;
        let commit_message = chat_res
            .first_text()
            .with_context(|| "Failed to gather first message from response")?
            .to_string();
        Ok(commit_message)
    } else {
        let error_message = String::from_utf8_lossy(&git_diff_process.stderr);
        anyhow::bail!("Failed to get git diff: {}", error_message);
    }
}

async fn git_pull_request_message(model: &str) -> Result<String> {
    let commits_up_to_main_branch = std::process::Command::new("git")
        .args(vec!["log", "origin/main.."])
        .output()?;
    if commits_up_to_main_branch.status.success() {
        let diff = String::from_utf8_lossy(&commits_up_to_main_branch.stdout);
        if diff.is_empty() {
            anyhow::bail!("No changes detected in git diff");
        };
        let chat_req = ChatRequest::new(vec![
            ChatMessage::system(prompts::PULL_REQUEST_MESSAGE_SYSTEM_PROMPT),
            ChatMessage::user(diff.to_string()),
        ]);
        let client = Client::default();
        let chat_res = client
            .exec_chat(model, chat_req, None)
            .await
            .with_context(|| "Failed to create git pull request completion")?;
        let pull_request_message = chat_res
            .first_text()
            .with_context(|| "Failed to gather first message from response")?
            .to_string();
        Ok(pull_request_message)
    } else {
        let error_message = String::from_utf8_lossy(&commits_up_to_main_branch.stderr);
        anyhow::bail!("Failed to get commits up to main branch: {}", error_message);
    }
}
