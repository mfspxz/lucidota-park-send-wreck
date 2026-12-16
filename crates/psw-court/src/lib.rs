//! psw-008 — Court: adjudication of claims.
//! Claims arrive with content-addressed evidence observations issued by the
//! court's observer boundary. Claim filers submit evidence ids; they cannot
//! tag their own evidence as supporting or refuting.
//! The rule is mechanical and published:
//!   - any refuting evidence            -> REFUTED
//!   - >=2 independent supporting sources -> SUPPORTED
//!   - otherwise                        -> INCONCLUSIVE
//!
//! Verdicts are recorded with the evidence snapshot; re-ruling appends a
//! new verdict, never rewrites history.
mod organelle;
pub use organelle::*;
use pw_domain::{hash_bytes_hex, AuthorityTier, Claim, EpistemicStatus, Verdict};
use pw_manifest::{Contract, OrganelleManifest, ReceiptPolicy, Transport, SCHEMA_VERSION};
use pw_organelles::{Organelle, OrganelleError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EvidenceStance {
    Supports,
    Refutes,
    Neutral,
}

#[derive(Debug, Clone, Serialize)]
pub struct Evidence {
    id: String,
    source: String,
    subject: String,
    epistemic: EpistemicStatus,
    stance: EvidenceStance,
    summary: String,
}

impl Evidence {
    fn issue(source: &str, subject: &str, epistemic: EpistemicStatus, summary: &str) -> Self {
        let stance = Self::stance_for(epistemic);
        let id = Self::content_id(source, subject, epistemic, stance, summary);
        Evidence {
            id,
            source: source.into(),
            subject: subject.into(),
            epistemic,
            stance,
            summary: summary.into(),
        }
    }

    fn stance_for(epistemic: EpistemicStatus) -> EvidenceStance {
        match epistemic {
            EpistemicStatus::Proven => EvidenceStance::Supports,
            EpistemicStatus::Disproven => EvidenceStance::Refutes,
            EpistemicStatus::Unknown => EvidenceStance::Neutral,
        }
    }

    fn content_id(
        source: &str,
        subject: &str,
        epistemic: EpistemicStatus,
        stance: EvidenceStance,
        summary: &str,
    ) -> String {
        let body = serde_json::to_vec(&serde_json::json!({
            "source": source,
            "subject": subject,
            "epistemic": epistemic,
            "stance": stance,
            "summary": summary,
        }))
        .expect("evidence body is serializable");
        format!("evidence-{}", hash_bytes_hex(&body))
    }

    pub fn verify(&self) -> bool {
        self.stance == Self::stance_for(self.epistemic)
            && self.id
                == Self::content_id(
                    &self.source,
                    &self.subject,
                    self.epistemic,
                    self.stance,
                    &self.summary,
                )
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn stance(&self) -> EvidenceStance {
        self.stance
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ruling {
    pub claim_id: String,
    pub verdict: Verdict,
    pub supports: usize,
    pub refutes: usize,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
}

pub struct Court {
    evidence: Mutex<HashMap<String, Evidence>>,
    claims: Mutex<HashMap<String, (Claim, Vec<Evidence>)>>,
    rulings: Mutex<Vec<Ruling>>,
}

impl Court {
    pub fn new() -> Self {
        Court {
            evidence: Mutex::new(HashMap::new()),
            claims: Mutex::new(HashMap::new()),
            rulings: Mutex::new(Vec::new()),
        }
    }

    /// Record an observation at the trusted observer boundary. Stance is
    /// derived from the trinary status and is never supplied by a claim filer.
    pub fn observe(
        &self,
        source: &str,
        subject: &str,
        epistemic: EpistemicStatus,
        summary: &str,
    ) -> Evidence {
        let evidence = Evidence::issue(source, subject, epistemic, summary);
        self.evidence
            .lock()
            .unwrap()
            .insert(evidence.id.clone(), evidence.clone());
        evidence
    }

    /// File a claim using already-issued evidence ids. Unknown or corrupted
    /// warrants fail closed; raw caller-tagged stances never cross this API.
    pub fn file(&self, statement: &str, evidence_ids: Vec<String>) -> Result<String, String> {
        let registry = self.evidence.lock().unwrap();
        let mut evidence = Vec::with_capacity(evidence_ids.len());
        for id in &evidence_ids {
            let item = registry
                .get(id)
                .ok_or_else(|| format!("unknown evidence {id}"))?;
            if !item.verify() {
                return Err(format!("invalid evidence warrant {id}"));
            }
            evidence.push(item.clone());
        }
        drop(registry);

        let claim = Claim::new(statement, evidence_ids);
        let id = claim.id.clone();
        self.claims
            .lock()
            .unwrap()
            .insert(id.clone(), (claim, evidence));
        Ok(id)
    }

    /// The published mechanical rule.
    fn rule(claim_id: &str, evidence: &[Evidence]) -> Ruling {
        let supports = evidence
            .iter()
            .filter(|e| e.verify() && e.stance == EvidenceStance::Supports)
            .map(|e| e.source.as_str())
            .collect::<std::collections::HashSet<_>>()
            .len();
        let refutes = evidence
            .iter()
            .filter(|e| e.verify() && e.stance == EvidenceStance::Refutes)
            .count();
        let (verdict, rationale) = if refutes > 0 {
            (
                Verdict::Refuted,
                format!("{refutes} refuting item(s) present: refutation dominates"),
            )
        } else if supports >= 2 {
            (
                Verdict::Supported,
                format!("{supports} independent supporting items, none refuting"),
            )
        } else {
            (
                Verdict::Inconclusive,
                format!("only {supports} supporting item(s): below threshold of 2"),
            )
        };
        Ruling {
            claim_id: claim_id.into(),
            verdict,
            supports,
            refutes,
            evidence_ids: evidence.iter().map(|e| e.id.clone()).collect(),
            rationale,
        }
    }

    pub fn adjudicate(&self, claim_id: &str) -> Result<Ruling, String> {
        let claims = self.claims.lock().unwrap();
        let (claim, evidence) = claims
            .get(claim_id)
            .ok_or_else(|| format!("unknown claim {claim_id}"))?;
        let ruling = Self::rule(&claim.id, evidence);
        self.rulings.lock().unwrap().push(ruling.clone());
        Ok(ruling)
    }

    pub fn rulings_for(&self, claim_id: &str) -> Vec<Ruling> {
        self.rulings
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.claim_id == claim_id)
            .cloned()
            .collect()
    }
}

impl Default for Court {
    fn default() -> Self {
        Court::new()
    }
}

fn manifest() -> OrganelleManifest {
    OrganelleManifest {
        schema: SCHEMA_VERSION.into(),
        name: "psw-court".into(),
        version: "0.2.0".into(),
        description: "Claim adjudication over content-addressed observer-issued evidence".into(),
        contracts: vec![
            Contract { name: "observe".into(), input_schema: "{\"source\":str,\"subject\":str,\"epistemic\":PROVEN|DISPROVEN|UNKNOWN,\"summary\":str}".into(), output_schema: "Evidence".into(), idempotent: true },
            Contract { name: "file".into(), input_schema: "{\"statement\":str,\"evidence_ids\":[str]}".into(), output_schema: "{\"claim_id\":str}".into(), idempotent: false },
            Contract { name: "adjudicate".into(), input_schema: "{\"claim_id\":str}".into(), output_schema: "Ruling".into(), idempotent: false },
            Contract { name: "rulings".into(), input_schema: "{\"claim_id\":str}".into(), output_schema: "[Ruling]".into(), idempotent: true },
        ],
        authority: AuthorityTier::Admin,
        transports: vec![Transport::InProcess],
        receipts: ReceiptPolicy::Always,
        entrypoint: "psw_court::Court".into(),
    }
}

fn parse_epistemic(v: &Value) -> Result<EpistemicStatus, OrganelleError> {
    match v.as_str() {
        Some("PROVEN") => Ok(EpistemicStatus::Proven),
        Some("DISPROVEN") => Ok(EpistemicStatus::Disproven),
        Some("UNKNOWN") => Ok(EpistemicStatus::Unknown),
        _ => Err(OrganelleError::BadInput(
            "epistemic must be PROVEN, DISPROVEN, or UNKNOWN".into(),
        )),
    }
}

fn parse_evidence_ids(v: &Value) -> Result<Vec<String>, OrganelleError> {
    v.as_array()
        .ok_or_else(|| OrganelleError::BadInput("evidence_ids must be an array".into()))?
        .iter()
        .map(|id| {
            id.as_str().map(str::to_owned).ok_or_else(|| {
                OrganelleError::BadInput("evidence_ids entries must be strings".into())
            })
        })
        .collect()
}

impl Organelle for Court {
    fn name(&self) -> &'static str {
        "psw-court"
    }
    fn manifest(&self) -> OrganelleManifest {
        manifest()
    }
    fn call(&self, contract: &str, input: Value) -> Result<Value, OrganelleError> {
        match contract {
            "observe" => {
                let source = input
                    .get("source")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| OrganelleError::BadInput("source".into()))?;
                let subject = input
                    .get("subject")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| OrganelleError::BadInput("subject".into()))?;
                let epistemic = parse_epistemic(input.get("epistemic").unwrap_or(&Value::Null))?;
                let summary = input
                    .get("summary")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| OrganelleError::BadInput("summary".into()))?;
                Ok(
                    serde_json::to_value(self.observe(source, subject, epistemic, summary))
                        .unwrap(),
                )
            }
            "file" => {
                let statement = input
                    .get("statement")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| OrganelleError::BadInput("statement".into()))?;
                let evidence_ids =
                    parse_evidence_ids(input.get("evidence_ids").unwrap_or(&Value::Null))?;
                let id = self
                    .file(statement, evidence_ids)
                    .map_err(OrganelleError::Execution)?;
                Ok(serde_json::json!({"claim_id": id}))
            }
            "adjudicate" => {
                let claim_id = input
                    .get("claim_id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| OrganelleError::BadInput("claim_id".into()))?;
                let ruling = self
                    .adjudicate(claim_id)
                    .map_err(OrganelleError::Execution)?;
                Ok(serde_json::to_value(ruling).unwrap())
            }
            "rulings" => {
                let claim_id = input
                    .get("claim_id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| OrganelleError::BadInput("claim_id".into()))?;
                Ok(serde_json::to_value(self.rulings_for(claim_id)).unwrap())
            }
            _ => Err(OrganelleError::UnknownContract(
                contract.into(),
                self.name().into(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(court: &Court, source: &str, epistemic: EpistemicStatus) -> Evidence {
        court.observe(source, "subject", epistemic, "s")
    }

    #[test]
    fn two_supports_supported() {
        let c = Court::new();
        let r = Court::rule(
            "c",
            &[
                ev(&c, "a", EpistemicStatus::Proven),
                ev(&c, "b", EpistemicStatus::Proven),
            ],
        );
        assert_eq!(r.verdict, Verdict::Supported);
    }

    #[test]
    fn one_support_inconclusive() {
        let c = Court::new();
        let r = Court::rule("c", &[ev(&c, "a", EpistemicStatus::Proven)]);
        assert_eq!(r.verdict, Verdict::Inconclusive);
    }

    #[test]
    fn refutation_dominates() {
        let c = Court::new();
        let r = Court::rule(
            "c",
            &[
                ev(&c, "a", EpistemicStatus::Proven),
                ev(&c, "b", EpistemicStatus::Proven),
                ev(&c, "c", EpistemicStatus::Disproven),
            ],
        );
        assert_eq!(r.verdict, Verdict::Refuted);
    }

    #[test]
    fn no_evidence_inconclusive() {
        let r = Court::rule("c", &[]);
        assert_eq!(r.verdict, Verdict::Inconclusive);
    }

    #[test]
    fn neutral_does_not_count() {
        let c = Court::new();
        let r = Court::rule(
            "c",
            &[
                ev(&c, "a", EpistemicStatus::Unknown),
                ev(&c, "b", EpistemicStatus::Unknown),
            ],
        );
        assert_eq!(r.verdict, Verdict::Inconclusive);
    }

    #[test]
    fn duplicate_source_is_not_independent_support() {
        // PROPERTY: duplicated testimony from one source never satisfies the
        // independent-support threshold.
        let c = Court::new();
        let r = Court::rule(
            "c",
            &[
                c.observe("same-source", "subject-a", EpistemicStatus::Proven, "a"),
                c.observe("same-source", "subject-b", EpistemicStatus::Proven, "b"),
            ],
        );
        assert_eq!(r.verdict, Verdict::Inconclusive);
    }

    #[test]
    fn raw_unknown_evidence_id_is_refused() {
        // PROPERTY: claim filers cannot inject a caller-tagged stance.
        let c = Court::new();
        assert!(c.file("s", vec!["evidence-forged".into()]).is_err());
    }

    #[test]
    fn issued_evidence_is_content_addressed() {
        let c = Court::new();
        let a = c.observe("source", "subject", EpistemicStatus::Proven, "summary");
        let b = c.observe("source", "subject", EpistemicStatus::Proven, "summary");
        assert_eq!(a.id(), b.id());
        assert!(a.verify());
    }

    #[test]
    fn adjudicate_unknown_claim_errors() {
        let c = Court::new();
        assert!(c.adjudicate("ghost").is_err());
    }

    #[test]
    fn rulings_append_never_rewrite() {
        let c = Court::new();
        let evidence = ev(&c, "a", EpistemicStatus::Proven);
        let id = c.file("s", vec![evidence.id().into()]).unwrap();
        c.adjudicate(&id).unwrap();
        c.adjudicate(&id).unwrap();
        assert_eq!(c.rulings_for(&id).len(), 2);
    }

    #[test]
    fn organelle_file_adjudicate() {
        let c = Court::new();
        let e1 = c
            .call(
                "observe",
                serde_json::json!({
                    "source": "a", "subject": "x", "epistemic": "PROVEN", "summary": "s"
                }),
            )
            .unwrap();
        let e2 = c
            .call(
                "observe",
                serde_json::json!({
                    "source": "b", "subject": "x", "epistemic": "PROVEN", "summary": "s"
                }),
            )
            .unwrap();
        let out = c
            .call(
                "file",
                serde_json::json!({
                    "statement": "x",
                    "evidence_ids": [e1["id"], e2["id"]]
                }),
            )
            .unwrap();
        let claim_id = out["claim_id"].as_str().unwrap();
        let ruling = c
            .call("adjudicate", serde_json::json!({"claim_id": claim_id}))
            .unwrap();
        assert_eq!(ruling["verdict"], "SUPPORTED");
    }

    #[test]
    fn claim_status_trinary() {
        let claim = Claim::new("x", vec![]);
        assert_eq!(claim.status, EpistemicStatus::Unknown);
    }
}
