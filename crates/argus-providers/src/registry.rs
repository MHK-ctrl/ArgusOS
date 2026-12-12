use crate::types::ModelProvider;
use argus_core::models::{ProviderInfo, RoutingPolicy};
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    pub provider_id: String,
    pub model: String,
    pub is_local: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RouteError {
    #[error(
        "no model provider is configured; add a local server or an OpenAI-compatible endpoint"
    )]
    NoProvider,
    #[error("provider `{0}` is not configured")]
    UnknownProvider(String),
    #[error("provider `{0}` is disabled")]
    Disabled(String),
    #[error(
        "routing policy is local-only and `{0}` is a cloud provider; change the policy explicitly in Settings to allow it"
    )]
    LocalOnlyBlocked(String),
    #[error("routing policy requires an explicit provider selection")]
    SelectionRequired,
    #[error("provider `{0}` has no model selected")]
    NoModel(String),
}

/// Holds the live providers plus the routing policy.
///
/// Rebuilt (not mutated) when configuration changes, so a request can never
/// observe a half-updated registry.
pub struct ProviderRegistry {
    entries: Vec<(ProviderInfo, Arc<dyn ModelProvider>)>,
    policy: RoutingPolicy,
    default_provider: Option<String>,
    default_model: Option<String>,
}

impl ProviderRegistry {
    pub fn new(
        entries: Vec<(ProviderInfo, Arc<dyn ModelProvider>)>,
        policy: RoutingPolicy,
        default_provider: Option<String>,
        default_model: Option<String>,
    ) -> Self {
        Self {
            entries,
            policy,
            default_provider,
            default_model,
        }
    }

    pub fn infos(&self) -> Vec<ProviderInfo> {
        self.entries.iter().map(|(info, _)| info.clone()).collect()
    }

    pub fn policy(&self) -> RoutingPolicy {
        self.policy
    }

    pub fn provider(&self, id: &str) -> Option<Arc<dyn ModelProvider>> {
        self.entries
            .iter()
            .find(|(info, _)| info.id == id && info.enabled)
            .map(|(_, provider)| Arc::clone(provider))
    }

    pub fn provider_info(&self, id: &str) -> Option<ProviderInfo> {
        self.entries
            .iter()
            .find(|(info, _)| info.id == id)
            .map(|(info, _)| info.clone())
    }

    /// Pick the provider and model for a request.
    ///
    /// There is no automatic cross-provider fallback by design: a failure must
    /// surface, not be rerouted to another vendor.
    pub fn resolve(
        &self,
        provider_id: Option<&str>,
        model: Option<&str>,
    ) -> Result<Route, RouteError> {
        let mode = self.mode();
        let chosen = match provider_id {
            Some(id) => self
                .entries
                .iter()
                .find(|(info, _)| info.id == id)
                .ok_or_else(|| RouteError::UnknownProvider(id.to_string()))?,
            None => {
                if self.policy == RoutingPolicy::ExplicitOnly {
                    return Err(RouteError::SelectionRequired);
                }
                let preferred = self
                    .default_provider
                    .as_deref()
                    .and_then(|id| self.entries.iter().find(|(info, _)| info.id == id));
                preferred
                    .or_else(|| match mode {
                        Mode::LocalOnly => self
                            .entries
                            .iter()
                            .find(|(info, _)| info.enabled && info.is_local),
                        _ => self.entries.iter().find(|(info, _)| info.enabled),
                    })
                    .ok_or(RouteError::NoProvider)?
            }
        };

        let (info, _) = chosen;
        if !info.enabled {
            return Err(RouteError::Disabled(info.id.clone()));
        }
        if self.policy == RoutingPolicy::LocalOnly && !info.is_local {
            return Err(RouteError::LocalOnlyBlocked(info.id.clone()));
        }

        let model = model
            .filter(|m| !m.trim().is_empty())
            .map(str::to_string)
            .or_else(|| {
                if provider_id.is_none() {
                    self.default_model.clone()
                } else {
                    None
                }
            })
            .or_else(|| info.default_model.clone())
            .or_else(|| info.models.first().cloned())
            .ok_or_else(|| RouteError::NoModel(info.id.clone()))?;

        Ok(Route {
            provider_id: info.id.clone(),
            model,
            is_local: info.is_local,
        })
    }

    /// True when the selected provider is usable for a request without a
    /// policy change.
    pub fn is_reachable(&self, provider_id: Option<&str>) -> bool {
        self.resolve(provider_id, None).is_ok()
    }

    fn mode(&self) -> Mode {
        match self.policy {
            RoutingPolicy::LocalOnly => Mode::LocalOnly,
            RoutingPolicy::ExplicitOnly | RoutingPolicy::CloudAllowed => Mode::Explicit,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    LocalOnly,
    Explicit,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockProvider;

    fn info(id: &str, is_local: bool, enabled: bool) -> ProviderInfo {
        ProviderInfo {
            id: id.into(),
            label: id.into(),
            kind: if is_local {
                argus_core::models::ProviderKind::Local
            } else {
                argus_core::models::ProviderKind::OpenAiCompatible
            },
            base_url: Some(if is_local {
                "http://127.0.0.1:8080/v1".into()
            } else {
                "https://api.example.com/v1".into()
            }),
            models: vec!["m1".into()],
            default_model: Some("m1".into()),
            has_credential: false,
            is_local,
            enabled,
            last_check: None,
        }
    }

    fn registry(policy: RoutingPolicy, entries: Vec<(&str, bool, bool)>) -> ProviderRegistry {
        let built = entries
            .into_iter()
            .map(|(id, local, enabled)| {
                (
                    info(id, local, enabled),
                    Arc::new(MockProvider::new()) as Arc<dyn ModelProvider>,
                )
            })
            .collect();
        ProviderRegistry::new(built, policy, None, None)
    }

    #[test]
    fn local_only_refuses_a_cloud_provider() {
        let reg = registry(RoutingPolicy::LocalOnly, vec![("cloud", false, true)]);
        let err = reg.resolve(Some("cloud"), None).unwrap_err();
        assert!(
            matches!(err, RouteError::LocalOnlyBlocked(_)),
            "got {err:?}"
        );
    }

    #[test]
    fn local_only_prefers_the_local_provider() {
        let reg = registry(
            RoutingPolicy::LocalOnly,
            vec![("cloud", false, true), ("llama", true, true)],
        );
        let route = reg.resolve(None, None).unwrap();
        assert_eq!(route.provider_id, "llama");
        assert!(route.is_local);
    }

    #[test]
    fn explicit_mode_requires_a_selection() {
        let reg = registry(RoutingPolicy::ExplicitOnly, vec![("llama", true, true)]);
        assert_eq!(
            reg.resolve(None, None).unwrap_err(),
            RouteError::SelectionRequired
        );
    }

    #[test]
    fn explicit_cloud_is_allowed_only_when_asked_for() {
        let reg = registry(RoutingPolicy::CloudAllowed, vec![("cloud", false, true)]);
        let route = reg.resolve(Some("cloud"), Some("m1")).unwrap();
        assert!(!route.is_local);
        assert_eq!(route.model, "m1");
    }

    #[test]
    fn disabled_provider_is_rejected() {
        let reg = registry(RoutingPolicy::CloudAllowed, vec![("off", true, false)]);
        assert!(matches!(
            reg.resolve(Some("off"), None),
            Err(RouteError::Disabled(_))
        ));
    }

    #[test]
    fn unknown_provider_is_rejected() {
        let reg = registry(RoutingPolicy::LocalOnly, vec![]);
        assert!(matches!(
            reg.resolve(Some("nope"), None),
            Err(RouteError::UnknownProvider(_))
        ));
        assert_eq!(reg.resolve(None, None).unwrap_err(), RouteError::NoProvider);
    }
}
