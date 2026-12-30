//! The GitHub side of Git Atlas on Linux: hosts, the client with its retries and waits, the token check, the token store trait and the pull request
//! search. No UI and no network code of its own; a [`Transport`] sends the requests, and the window brings the real one.

// gitatlas-canary-940695f6-7776-4a37-ac82-68ae0869738a (CANARY.md at the root)

pub mod account;
pub mod activity;
pub mod activity_build;
pub mod assist_pull;
pub mod attention;
pub mod bug_report;
pub mod client;
pub mod conversation_view;
pub mod device_flow;
pub mod endpoints;
pub mod error;
pub mod feed;
pub mod feed_build;
pub mod feed_write;
pub mod fetch_notifications;
pub mod fetch_pull_conversation;
pub mod fetch_pull_detail;
pub mod fetch_pull_file_patches;
pub mod fetch_pull_requests;
pub mod graphql;
pub mod hosts;
pub mod html_body;
pub mod inbox_scope;
pub mod json;
pub mod link;
pub mod notice_events;
pub mod notice_plan;
pub mod notification;
pub mod notification_view;
pub mod pr_view;
pub mod pull_actions;
pub mod pull_conversation;
pub mod pull_detail;
pub mod pull_file_patch;
pub mod pull_projects;
pub mod pull_request;
pub mod pull_request_mapper;
pub mod pull_request_state;
pub mod pull_start;
pub mod pull_start_read;
pub mod pull_write;
pub mod quiet;
pub mod remote_process;
pub mod repo_choices;
pub mod repo_names;
pub mod rest;
pub mod scopes;
pub mod search_queries;
pub mod sections;
pub mod sso;
pub mod time;
pub mod token_info;
pub mod token_store;
pub mod transport;
pub mod updates;

pub use client::Client;
pub use endpoints::Endpoints;
pub use error::GitHubError;
pub use token_store::{MemoryTokenStore, TokenStore, TokenStoreError};
pub use transport::{Headers, Request, Response, Transport, TransportError};
