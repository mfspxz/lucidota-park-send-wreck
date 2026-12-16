//! psw-court as an organelle (Tier A native migration). Claim adjudication.
//!
//! Tier A native migration: implements `organelle_host::Organelle` over the
//! existing crate API. The computation is unchanged; this file only adds the
//! capability contract, manifest, and host registration.

use crate::Court;
use organelle_host::{CallContext, HostRef, Organelle, OrganelleError};
use organelle_manifest::{
    Authority, Contract, MutationClass, OrganelleManifest, ReceiptPolicy, Transport, Valence,
    MANIFEST_SCHEMA_VERSION, RECEIPT_ALGORITHM,
};
use pw_domain::EpistemicStatus;
use serde_json::Value;
use std::sync::{Arc, Mutex};

fn req<'a>(input: &'a Value, key: &str) -> Result<&'a str, OrganelleError> {
    input
        .get(key)
        .and_then(|v| v.as_str())
        .ok_or_else(|| OrganelleError::failed(format!("missing required input: {key}")))
}

fn parse_epistemic(s: &str) -> Result<EpistemicStatus, OrganelleError> {
    match s {
        "PROVEN" => Ok(EpistemicStatus::Proven),
        "DISPROVEN" => Ok(EpistemicStatus::Disproven),
        "UNKNOWN" => Ok(EpistemicStatus::Unknown),
        other => Err(OrganelleError::failed(format!(
            "unknown epistemic status '{other}' (PROVEN|DISPROVEN|UNKNOWN)"
        ))),
    }
}

fn psw_court_manifest() -> OrganelleManifest {
    OrganelleManifest {
        schema_version: MANIFEST_SCHEMA_VERSION.to_string(),
        name: "psw-court".to_string(),
        codon: "qt".to_string(),
        version: "0.2.0".to_string(),
        description:
            "adjudication of claims over content-addressed observer-issued evidence (organelle)"
                .to_string(),
        contracts: vec![
            Contract {
                op: "observe".to_string(),
                description: "issue content-addressed evidence from a trusted trinary observation"
                    .to_string(),
                input_schema: serde_json::json!({"type":"object","required":["source","subject","epistemic","summary"],"properties":{"source":{"type":"string"},"subject":{"type":"string"},"epistemic":{"type":"string"},"summary":{"type":"string"}}}),
                mutation_class: Some(MutationClass::Write),
                required_capability: Some("psw.court.observe".to_string()),
            },
            Contract {
                op: "file".to_string(),
                description: "file a claim with issued evidence ids; returns the claim id"
                    .to_string(),
                input_schema: serde_json::json!({"type":"object","required":["statement","evidence_ids"],"properties":{"statement":{"type":"string"},"evidence_ids":{"type":"array","items":{"type":"string"}}}}),
                mutation_class: Some(MutationClass::Write),
                required_capability: Some("psw.court.write".to_string()),
            },
            Contract {
                op: "adjudicate".to_string(),
                description: "rule on a filed claim".to_string(),
                input_schema: serde_json::json!({"type":"object","required":["claim_id"],"properties":{"claim_id":{"type":"string"}}}),
                mutation_class: Some(MutationClass::Write),
                required_capability: Some("psw.court.write".to_string()),
            },
            Contract {
                op: "rulings_for".to_string(),
                description: "rulings recorded for a claim".to_string(),
                input_schema: serde_json::json!({"type":"object","required":["claim_id"],"properties":{"claim_id":{"type":"string"}}}),
                mutation_class: None,
                required_capability: None,
            },
        ],
        authority: Authority {
            mutation_class: MutationClass::Write,
            declared_valence: Valence::Candidate,
            required_capability: Some("psw.court.write".to_string()),
            granted_capabilities: vec![
                "psw.court.write".to_string(),
                "psw.court.observe".to_string(),
            ],
        },
        transports: vec![Transport::Native, Transport::UnixSocket],
        receipt_policy: ReceiptPolicy {
            content_addressed: true,
            algorithm: RECEIPT_ALGORITHM.to_string(),
            chain: true,
        },
    }
}

pub struct PswCourtOrg {
    manifest: OrganelleManifest,
    inner: Mutex<Court>,
}

pub fn psw_court_organelle() -> Arc<dyn Organelle> {
    Arc::new(PswCourtOrg {
        manifest: psw_court_manifest(),
        inner: Mutex::new(Court::new()),
    })
}

impl Organelle for PswCourtOrg {
    fn manifest(&self) -> OrganelleManifest {
        self.manifest.clone()
    }

    fn handle(
        &self,
        _ctx: &CallContext,
        _host: &dyn HostRef,
        op: &str,
        input: Value,
    ) -> Result<Value, OrganelleError> {
        match op {
            "observe" => {
                let inner = self.inner.lock().unwrap();
                let evidence = inner.observe(
                    req(&input, "source")?,
                    req(&input, "subject")?,
                    parse_epistemic(req(&input, "epistemic")?)?,
                    req(&input, "summary")?,
                );
                serde_json::to_value(&evidence)
                    .map_err(|e| OrganelleError::failed(format!("evidence not JSON: {e}")))
            }
            "file" => {
                let evidence_ids = input
                    .get("evidence_ids")
                    .and_then(Value::as_array)
                    .ok_or_else(|| OrganelleError::failed("missing required input: evidence_ids"))?
                    .iter()
                    .map(|id| {
                        id.as_str().map(str::to_owned).ok_or_else(|| {
                            OrganelleError::failed("evidence_ids entries must be strings")
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let inner = self.inner.lock().unwrap();
                let id = inner
                    .file(req(&input, "statement")?, evidence_ids)
                    .map_err(|e| OrganelleError::failed(format!("file failed: {e}")))?;
                Ok(serde_json::json!({"claim_id": id}))
            }
            "adjudicate" => {
                let inner = self.inner.lock().unwrap();
                let r = inner
                    .adjudicate(req(&input, "claim_id")?)
                    .map_err(|e| OrganelleError::failed(format!("adjudicate failed: {e}")))?;
                serde_json::to_value(&r)
                    .map_err(|e| OrganelleError::failed(format!("ruling not JSON: {e}")))
            }
            "rulings_for" => {
                let inner = self.inner.lock().unwrap();
                let v = inner.rulings_for(req(&input, "claim_id")?);
                serde_json::to_value(&v)
                    .map_err(|e| OrganelleError::failed(format!("not JSON: {e}")))
            }
            _ => Err(OrganelleError::not_found(format!("unknown op {op}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use organelle_host::Host;
    use organelle_manifest::validate_manifest_json;

    #[test]
    fn psw_court_static_manifest_validates() {
        let v: Value =
            serde_json::from_str(include_str!("../../../organelles/psw-court.manifest.json"))
                .expect("manifest JSON parses");
        let m = validate_manifest_json(&v).expect("static manifest must validate");
        assert_eq!(m.name, "psw-court");
        assert_eq!(m.codon, "qt");
    }

    #[test]
    fn psw_court_rust_manifest_matches_static_json() {
        let from_rust = serde_json::to_value(psw_court_manifest()).unwrap();
        let from_file: Value =
            serde_json::from_str(include_str!("../../../organelles/psw-court.manifest.json"))
                .unwrap();
        assert_eq!(
            from_rust, from_file,
            "Rust manifest() and organelles/*.json must agree"
        );
    }

    #[test]
    fn psw_court_registers_and_serves_through_host_with_receipts() {
        let host = Host::new();
        host.register(psw_court_organelle())
            .expect("registration must succeed");

        let ctx = CallContext::new(
            "migration-test",
            vec![
                "psw.court.write".to_string(),
                "psw.court.observe".to_string(),
            ],
        );
        let e1 = host.call(&ctx, "qt", "observe", serde_json::json!({
            "source": "ci-a", "subject": "the build is green", "epistemic": "PROVEN", "summary": "ci log"
        })).expect("observe");
        let e2 = host.call(&ctx, "qt", "observe", serde_json::json!({
            "source": "ci-b", "subject": "the build is green", "epistemic": "DISPROVEN", "summary": "flaky test"
        })).expect("observe");
        let out = host
            .call(
                &ctx,
                "qt",
                "file",
                serde_json::json!({
                    "statement": "the build is green",
                    "evidence_ids": [e1.output["id"], e2.output["id"]]
                }),
            )
            .expect("file");
        let cid = out
            .output
            .get("claim_id")
            .and_then(|v| v.as_str())
            .unwrap()
            .to_string();
        let ruling = host
            .call(
                &ctx,
                "qt",
                "adjudicate",
                serde_json::json!({"claim_id": cid}),
            )
            .expect("adjudicate");
        assert!(ruling.output.get("verdict").is_some());
        assert!(ruling.output.get("rationale").is_some());
        let n = host.verify_chain().expect("receipt chain must verify");
        assert!(n >= 2, "register + calls = >=2 receipts, got {n}");
    }

    #[test]
    fn psw_court_observe_requires_observer_capability() {
        // PROPERTY: filing authority cannot mint observer evidence.
        let host = Host::new();
        host.register(psw_court_organelle())
            .expect("registration must succeed");
        let write_only = CallContext::new("claim-filer", vec!["psw.court.write".to_string()]);
        let result = host.call(
            &write_only,
            "qt",
            "observe",
            serde_json::json!({
                "source": "caller",
                "subject": "claim",
                "epistemic": "PROVEN",
                "summary": "self-asserted"
            }),
        );
        assert!(result.is_err());
    }
}
