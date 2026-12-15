use anyhow::Result;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::cli::EventsArgs;
use crate::config::AppContext;
use crate::http::ApiClient;
use crate::jsonapi::Resource;
use crate::output::{CommandOutput, Output};

// --- JSON:API response ---

#[derive(Debug, Deserialize)]
struct EventsResponse {
    data: Vec<Resource<EventAttributes>>,
    #[serde(default)]
    meta: EventsMeta,
}

#[derive(Debug, Default, Deserialize)]
struct EventsMeta {
    next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EventAttributes {
    event: serde_json::Map<String, serde_json::Value>,
    source: String,
    recorded_at: String,
    resource: EventResource,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EventResource {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
}

// --- Output types ---

#[derive(Debug, Serialize)]
pub struct EventRow {
    pub id: String,
    pub recorded_at: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub source: String,
    pub resource: EventResource,
    pub event: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct EventListOutput {
    pub events: Vec<EventRow>,
    pub next_cursor: Option<String>,
}

#[derive(tabled::Tabled)]
struct EventTableRow<'a> {
    recorded_at: &'a str,
    #[tabled(rename = "type")]
    kind: &'a str,
    source: &'a str,
    resource_type: &'a str,
    resource_id: &'a str,
}

impl CommandOutput for EventListOutput {
    fn plain(&self) -> String {
        use tabled::settings::Style;
        use tabled::Table;
        let rows = self.events.iter().map(|e| EventTableRow {
            recorded_at: &e.recorded_at,
            kind: &e.kind,
            source: &e.source,
            resource_type: &e.resource.kind,
            resource_id: &e.resource.id,
        });
        let mut s = Table::new(rows).with(Style::markdown()).to_string();
        if let Some(cursor) = &self.next_cursor {
            s.push_str(&format!("\n\nNext cursor: {cursor}"));
        }
        s
    }
}

// --- Command ---

fn query(args: &EventsArgs) -> Vec<(&'static str, String)> {
    let mut q = Vec::new();
    if !args.events.is_empty() {
        q.push(("filter[event]", args.events.join(",")));
    }
    if let Some(name) = args.resource_name {
        let value = name.to_possible_value().expect("no skipped variants");
        q.push(("filter[resource_name]", value.get_name().to_string()));
    }
    let optional = [
        ("filter[start]", &args.start),
        ("filter[end]", &args.end),
        ("filter[resource_id]", &args.resource_id),
        ("filter[patient_id]", &args.patient_id),
        ("page[cursor]", &args.cursor),
    ];
    q.extend(
        optional
            .into_iter()
            .filter_map(|(k, v)| v.as_ref().map(|v| (k, v.clone()))),
    );
    q.push(("page[limit]", args.limit.to_string()));
    q
}

pub async fn list(args: EventsArgs, ctx: &AppContext, out: &Output) -> Result<()> {
    let api = ApiClient::new(ctx).await?;
    let resp: EventsResponse = api.get_query("events", &query(&args)).await?;

    let events = resp
        .data
        .into_iter()
        .map(|r| {
            let a = r.attributes;
            EventRow {
                id: r.id,
                recorded_at: a.recorded_at,
                kind: a
                    .event
                    .get("type")
                    .and_then(|t| t.as_str())
                    .unwrap_or_default()
                    .to_string(),
                source: a.source,
                resource: a.resource,
                event: a.event,
            }
        })
        .collect();

    out.print(&EventListOutput {
        events,
        next_cursor: resp.meta.next_cursor,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ResourceName;
    use clap::Parser;
    use mockito::{Matcher, Server};

    struct TestAuthGuard {
        dir: tempfile::TempDir,
    }

    impl TestAuthGuard {
        fn new() -> Self {
            use crate::auth_cache::{save_auth_cache, AuthCache};
            let dir = tempfile::TempDir::new().unwrap();
            let cache = AuthCache::Bearer {
                access_token: "test-token".to_string(),
                refresh_token: None,
                expires_at: i64::MAX,
            };
            save_auth_cache(dir.path(), "test", &cache).unwrap();
            TestAuthGuard { dir }
        }

        fn app_context(&self, base_url: &str) -> AppContext {
            use crate::cli::Stage;
            use std::collections::BTreeMap;
            AppContext {
                config_dir: self.dir.path().to_path_buf(),
                profile: "test".to_string(),
                auth_profile: "test".to_string(),
                stage: Stage::Dev,
                auth_stage: Stage::Dev,
                base_url: base_url.to_string(),
                defaults: BTreeMap::new(),
            }
        }
    }

    fn args() -> EventsArgs {
        EventsArgs {
            events: Vec::new(),
            start: None,
            end: None,
            resource_name: None,
            resource_id: None,
            patient_id: None,
            limit: 25,
            cursor: None,
        }
    }

    fn response(next_cursor: Option<&str>) -> String {
        serde_json::json!({
            "data": [{
                "type": "events",
                "id": "ev-1",
                "attributes": {
                    "event": { "type": "InteractionCreated", "foo": 1 },
                    "source": "api",
                    "recorded_at": "2026-11-30T12:00:00.000000Z",
                    "resource": { "type": "interactions", "id": "res-1" }
                }
            }],
            "meta": { "next_cursor": next_cursor }
        })
        .to_string()
    }

    #[test]
    fn test_query_defaults_to_limit_only() {
        assert_eq!(query(&args()), vec![("page[limit]", "25".to_string())]);
    }

    fn parse(extra: &[&str]) -> Result<EventsArgs, clap::Error> {
        let argv = ["rw", "events"].iter().chain(extra).copied();
        let cli = crate::cli::Cli::try_parse_from(argv)?;
        let crate::cli::Commands::Events(a) = cli.command else {
            panic!("expected events command");
        };
        Ok(a)
    }

    #[test]
    fn test_single_event_type() {
        let a = parse(&["--event", "ProgramUpdated"]).unwrap();
        assert_eq!(
            query(&a),
            vec![
                ("filter[event]", "ProgramUpdated".to_string()),
                ("page[limit]", "25".to_string()),
            ]
        );
    }

    #[test]
    fn test_repeated_event_option_joins_names_and_types() {
        let a = parse(&["--event", "ProgramEvent", "--event", "ActionCreated"]).unwrap();
        assert_eq!(
            query(&a),
            vec![
                ("filter[event]", "ProgramEvent,ActionCreated".to_string()),
                ("page[limit]", "25".to_string()),
            ]
        );
    }

    #[test]
    fn test_resource_pair_sends_both_filters() {
        let a = parse(&["--resource-name", "action", "--resource-id", "res-1"]).unwrap();
        assert_eq!(
            query(&a),
            vec![
                ("filter[resource_name]", "action".to_string()),
                ("filter[resource_id]", "res-1".to_string()),
                ("page[limit]", "25".to_string()),
            ]
        );
    }

    #[test]
    fn test_resource_flags_require_each_other() {
        for extra in [
            &["--resource-name", "action"][..],
            &["--resource-id", "res-1"][..],
        ] {
            let err = parse(extra).unwrap_err();
            assert_eq!(err.kind(), clap::error::ErrorKind::MissingRequiredArgument);
        }
    }

    #[test]
    fn test_patient_id_filter() {
        let a = parse(&["--patient-id", "pat-1"]).unwrap();
        assert_eq!(
            query(&a),
            vec![
                ("filter[patient_id]", "pat-1".to_string()),
                ("page[limit]", "25".to_string()),
            ]
        );
    }

    #[test]
    fn test_plain_output_shows_row_and_next_cursor() {
        let resp: EventsResponse = serde_json::from_str(&response(Some("abc"))).unwrap();
        assert_eq!(resp.meta.next_cursor.as_deref(), Some("abc"));
        let out = EventListOutput {
            events: vec![EventRow {
                id: "ev-1".into(),
                recorded_at: "2026-11-30T12:00:00Z".into(),
                kind: "InteractionCreated".into(),
                source: "api".into(),
                resource: EventResource {
                    kind: "interactions".into(),
                    id: "res-1".into(),
                },
                event: serde_json::Map::new(),
            }],
            next_cursor: Some("abc".into()),
        };
        let s = out.plain();
        assert!(s.contains("InteractionCreated"));
        assert!(s.contains("res-1"));
        assert!(s.ends_with("Next cursor: abc"));
    }

    #[tokio::test]
    async fn test_list_sends_all_filters() {
        let auth = TestAuthGuard::new();
        let mut server = Server::new_async().await;
        let mock = server
            .mock("GET", "/events")
            .match_query(Matcher::AllOf(vec![
                Matcher::UrlEncoded("filter[event]".into(), "PatientEvent".into()),
                Matcher::UrlEncoded("filter[resource_name]".into(), "patient".into()),
                Matcher::UrlEncoded("filter[start]".into(), "2026-11-01T00:00:00Z".into()),
                Matcher::UrlEncoded("filter[end]".into(), "2026-11-30T00:00:00Z".into()),
                Matcher::UrlEncoded("filter[resource_id]".into(), "res-1".into()),
                Matcher::UrlEncoded("filter[patient_id]".into(), "pat-1".into()),
                Matcher::UrlEncoded("page[cursor]".into(), "abc".into()),
                Matcher::UrlEncoded("page[limit]".into(), "10".into()),
            ]))
            .with_status(200)
            .with_body(response(None))
            .create_async()
            .await;

        let a = EventsArgs {
            events: vec!["PatientEvent".into()],
            start: Some("2026-11-01T00:00:00Z".into()),
            end: Some("2026-11-30T00:00:00Z".into()),
            resource_name: Some(ResourceName::Patient),
            resource_id: Some("res-1".into()),
            patient_id: Some("pat-1".into()),
            cursor: Some("abc".into()),
            limit: 10,
        };
        let result = list(a, &auth.app_context(&server.url()), &Output { json: true }).await;
        assert!(result.is_ok(), "{result:?}");
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_list_api_error_returns_err() {
        let auth = TestAuthGuard::new();
        let mut server = Server::new_async().await;
        let mock = server
            .mock("GET", "/events")
            .match_query(Matcher::Any)
            .with_status(403)
            .with_body("Forbidden")
            .create_async()
            .await;

        let result = list(
            args(),
            &auth.app_context(&server.url()),
            &Output { json: false },
        )
        .await;
        assert!(result.is_err());
        mock.assert_async().await;
    }
}
