use crate::paths::PathPolicy;
use argus_core::error::ArgusError;
use argus_core::permissions::{Capability, Decision, PermissionGrant, PermissionRequest};
use std::path::Path;

/// The result of a broker evaluation before the runtime turns it into a
/// `Decision` with an approval id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrokerOutcome {
    Allowed { rule: String },
    NeedsApproval { reason: String },
    Denied { reason: String },
}

/// The single place where "may this agent do X to Y" is decided.
///
/// Order matters: a hard denial (credentials, platform-unsupported capability)
/// can never be overridden by a grant, while a missing grant only escalates to
/// a user prompt.
pub struct PermissionBroker {
    policy: PathPolicy,
}

impl PermissionBroker {
    pub fn new(policy: PathPolicy) -> Self {
        Self { policy }
    }

    pub fn policy(&self) -> &PathPolicy {
        &self.policy
    }

    pub fn evaluate(
        &self,
        request: &PermissionRequest,
        grants: &[PermissionGrant],
    ) -> BrokerOutcome {
        // 1. Capabilities this platform build cannot enforce are refused
        //    outright rather than "allowed but ignored".
        match request.capability {
            Capability::ProcessExecute => {
                return BrokerOutcome::Denied {
                    reason: "process execution is not available to agents in this build".into(),
                }
            }
            Capability::ApplicationLaunch
            | Capability::ClipboardRead
            | Capability::ClipboardWrite => {
                return BrokerOutcome::Denied {
                    reason: format!("{} is not implemented in this build", request.capability),
                }
            }
            _ => {}
        }

        // 2. Filesystem requests go through canonical path enforcement.
        if request.capability.is_filesystem() {
            // A raw `..` component is never a legitimate request: approving it
            // would approve an escape attempt. Hard-deny before resolving.
            if request
                .resource
                .split(['/', '\\'])
                .any(|component| component == "..")
            {
                return BrokerOutcome::Denied {
                    reason: "path traversal (`..`) is never permitted".into(),
                };
            }
            if let Err(err) = self
                .policy
                .resolve(Path::new(&request.resource), request.capability)
            {
                let is_denial = matches!(err, ArgusError::Denied(_));
                return if is_denial {
                    // Inside a root but explicitly protected, or outside a root.
                    // Outside a root is an approval prompt; a protected file is a
                    // hard denial, which `resolve` encodes as `Denied` too. We
                    // distinguish by re-checking the path against the deny list.
                    if crate::paths::is_denied_path(Path::new(&request.resource)) {
                        BrokerOutcome::Denied {
                            reason: err.to_string(),
                        }
                    } else if self.policy.is_empty() {
                        BrokerOutcome::Denied {
                            reason: "no folders are approved yet; approve a folder before granting access".into(),
                        }
                    } else {
                        BrokerOutcome::NeedsApproval {
                            reason: err.to_string(),
                        }
                    }
                } else {
                    BrokerOutcome::Denied {
                        reason: err.to_string(),
                    }
                };
            }
        }

        // 3. An explicit grant for this capability + scope.
        if let Some(grant) = grants.iter().find(|grant| {
            grant.capability == request.capability && scope_covers(&grant.scope, &request.resource)
        }) {
            if let Some(expires) = grant.expires_at {
                if expires < argus_core::ids::now_ms() {
                    return BrokerOutcome::NeedsApproval {
                        reason: "the previous grant has expired".into(),
                    };
                }
            }
            return BrokerOutcome::Allowed {
                rule: format!("grant:{}", grant.id),
            };
        }

        BrokerOutcome::NeedsApproval {
            reason: format!(
                "“{}” wants {} access to {}",
                request.agent_id, request.capability, request.resource
            ),
        }
    }
}

impl From<BrokerOutcome> for Decision {
    fn from(outcome: BrokerOutcome) -> Self {
        match outcome {
            BrokerOutcome::Allowed { rule } => Decision::Allow { rule },
            BrokerOutcome::NeedsApproval { reason } => Decision::NeedsApproval {
                reason,
                request_id: String::new(),
            },
            BrokerOutcome::Denied { reason } => Decision::Deny { reason },
        }
    }
}

/// A grant covers a resource when it is the same path or an ancestor of it.
/// Comparison is component-wise, so `/a/bc` is not covered by `/a/b`.
pub fn scope_covers(scope: &str, resource: &str) -> bool {
    if scope == "*" {
        return true;
    }
    if scope == resource {
        return true;
    }
    let scope = scope.trim_end_matches('/');
    resource.starts_with(&format!("{scope}/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use argus_core::permissions::Capability;
    use std::fs;

    fn request(capability: Capability, resource: &str) -> PermissionRequest {
        PermissionRequest {
            agent_id: "research".into(),
            capability,
            resource: resource.into(),
            reason: "test".into(),
        }
    }

    fn grant(capability: Capability, scope: &str) -> PermissionGrant {
        PermissionGrant {
            id: "g1".into(),
            agent_id: "research".into(),
            capability,
            scope: scope.into(),
            granted_at: 0,
            expires_at: None,
            note: String::new(),
        }
    }

    #[test]
    fn process_execution_is_always_denied() {
        let broker = PermissionBroker::new(PathPolicy::default());
        let outcome = broker.evaluate(
            &request(Capability::ProcessExecute, "ls"),
            &[grant(Capability::ProcessExecute, "*")],
        );
        assert!(matches!(outcome, BrokerOutcome::Denied { .. }));
    }

    #[test]
    fn outside_a_root_requires_approval_not_silence() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(tmp.path().join("other.txt"), "x").unwrap();
        let broker = PermissionBroker::new(PathPolicy::new([root]).unwrap());
        let outcome = broker.evaluate(
            &request(
                Capability::FilesystemRead,
                tmp.path().join("other.txt").to_str().unwrap(),
            ),
            &[],
        );
        assert!(
            matches!(outcome, BrokerOutcome::NeedsApproval { .. }),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_grant_inside_a_root_allows() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("a.md"), "x").unwrap();
        let broker = PermissionBroker::new(PathPolicy::new([root.clone()]).unwrap());
        let outcome = broker.evaluate(
            &request(
                Capability::FilesystemRead,
                root.join("a.md").to_str().unwrap(),
            ),
            &[grant(Capability::FilesystemRead, root.to_str().unwrap())],
        );
        assert!(
            matches!(outcome, BrokerOutcome::Allowed { .. }),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_grant_cannot_widen_access_outside_the_root() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(tmp.path().join("secret.txt"), "x").unwrap();
        let broker = PermissionBroker::new(PathPolicy::new([root.clone()]).unwrap());
        let outcome = broker.evaluate(
            &request(
                Capability::FilesystemRead,
                tmp.path().join("secret.txt").to_str().unwrap(),
            ),
            &[grant(Capability::FilesystemRead, "*")],
        );
        assert!(
            matches!(outcome, BrokerOutcome::NeedsApproval { .. }),
            "{outcome:?}"
        );
    }

    #[test]
    fn credentials_are_denied_even_with_a_wildcard_grant() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(".env"), "K=v").unwrap();
        let broker = PermissionBroker::new(PathPolicy::new([root.clone()]).unwrap());
        let outcome = broker.evaluate(
            &request(
                Capability::FilesystemRead,
                root.join(".env").to_str().unwrap(),
            ),
            &[grant(Capability::FilesystemRead, "*")],
        );
        assert!(
            matches!(outcome, BrokerOutcome::Denied { .. }),
            "{outcome:?}"
        );
    }

    #[test]
    fn scope_prefix_is_component_wise() {
        assert!(scope_covers("/a/b", "/a/b/c.txt"));
        assert!(!scope_covers("/a/b", "/a/bc/c.txt"));
        assert!(scope_covers("*", "/anything"));
    }
}
