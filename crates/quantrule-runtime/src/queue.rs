//! The control-plane queue contract.
//!
//! The routing keys and queue base names are shared by the gateway, both
//! workers, and the adapter. They live here, not in the RabbitMQ module, so a
//! service never names a client library just to publish a message.
//!
//! The module also names the two records a durable queue exchanges with its
//! consumer: a [`Delivery`] is one claim and the lease that owns it, and a
//! [`DeadLetter`] is an exhausted message kept for the operator. The retry
//! policy is deliberately not here. The worker counts the run's attempts and
//! holds the delivery for 5 s and then 25 s
//! ([`docs/architecture/control-plane.md`](../../../docs/architecture/control-plane.md)
//! section 3); the queue records the visibility the caller asks for. A queue
//! that invented a second policy would diverge from the RabbitMQ profile.
//!
//! # Queue topology
//!
//! Diagnostic stage work travels on its own queue. Every queue name carries the
//! configured [`QueueNames::generation`], so a topology change can declare a
//! new generation beside the live one instead of redeclaring a name with new
//! arguments:
//!
//! ```text
//! exchange  quantrule.runs           (direct, durable)
//! exchange  quantrule.runs.dlx       (direct, durable)
//! queue     runs.backtest.g2         run.requested, run.cancelled
//! queue     runs.evidence.g2         run.computed
//! queue     runs.dead-letter.g2      run.dead and dead-lettered work
//! queue     stages.worker.g2         stage.requested, stage.cancelled
//! queue     notifications.gateway.g2 run.finalized, research.decided
//! ```
//!
//! The adapter declares the run, stage, and evidence queues as quorum queues
//! with `x-delivery-limit=3` and `x-dead-letter-exchange=quantrule.runs.dlx`.
//! A message that exhausts the limit keeps its original routing key and lands
//! in the dead-letter queue with an `x-death` header. The dead-letter queue is
//! quorum and has no dead-letter target of its own, so a poison message cannot
//! loop. The notification queue has its own policy: a limit above the email
//! log's five attempts and no dead-letter exchange, so a failed result email is
//! retried through the log rather than dead-lettered to an unconsumed queue.
//! The operator retires a drained generation deliberately; the service never
//! deletes a queue.
//!
//! `stage.computed` and `stage.failed` are notifications with no required
//! consumer, exactly like `run.failed`; they name the stage row whose state is
//! authoritative. The stage queue is separate from the run queue so a long
//! diagnostic stage cannot delay an evidence run, and the backtest worker
//! registers the run consumer first. The stage consumer also declares a lower
//! RabbitMQ consumer priority (`x-priority = -1`) than the run consumer, which
//! is the default `0`.
//!
//! Every stage message carries only the stage run id. It never carries a
//! reading, a candle, an artifact, or a client path; the stage row holds the
//! input and the artifact manifest. A run message carries only the run id; the
//! run row holds the inputs.

/// The run-request queue base name.
pub const QUEUE_BACKTEST_BASE: &str = "runs.backtest";
/// The computed-run queue base name.
pub const QUEUE_EVIDENCE_BASE: &str = "runs.evidence";
/// The exhausted-retry queue base name.
pub const QUEUE_DEAD_LETTER_BASE: &str = "runs.dead-letter";
/// The diagnostic stage queue base name.
pub const QUEUE_STAGE_BASE: &str = "stages.worker";
/// The gateway notification queue base name.
pub const QUEUE_NOTIFY_BASE: &str = "notifications.gateway";

/// The generation used when `QR_QUEUE_GENERATION` is unset.
///
/// Generation 2 gives the notification queue its own retry policy without
/// redeclaring a live generation-1 queue with different arguments. Generation 1
/// remains a valid named generation for a deployment that has not drained it;
/// an operator drains the old queues before retiring them, and the service
/// never deletes a queue.
pub const DEFAULT_QUEUE_GENERATION: u32 = 2;

/// The separator between a queue base name and its generation.
pub const QUEUE_GENERATION_SEPARATOR: &str = ".g";

/// A run is ready to execute.
pub const ROUTING_REQUESTED: &str = "run.requested";
/// A run has its artifact manifest and digest.
pub const ROUTING_COMPUTED: &str = "run.computed";
/// A run failed terminally.
pub const ROUTING_FAILED: &str = "run.failed";
/// A run was cancelled.
pub const ROUTING_CANCELLED: &str = "run.cancelled";
/// A run spent its retry budget.
pub const ROUTING_DEAD: &str = "run.dead";

/// A diagnostic stage is ready to execute.
pub const ROUTING_STAGE_REQUESTED: &str = "stage.requested";
/// A diagnostic stage recorded its artifact.
pub const ROUTING_STAGE_COMPUTED: &str = "stage.computed";
/// A diagnostic stage failed terminally.
pub const ROUTING_STAGE_FAILED: &str = "stage.failed";
/// A diagnostic stage was cancelled.
pub const ROUTING_STAGE_CANCELLED: &str = "stage.cancelled";
/// A run reached a terminal state and may need an owner email.
pub const ROUTING_FINALIZED: &str = "run.finalized";
/// A research decision was recorded and may need an owner email.
pub const ROUTING_RESEARCH_DECIDED: &str = "research.decided";

/// One queue in the control-plane topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QueueKind {
    /// A run-request work queue.
    Backtest,
    /// A computed-run work queue.
    Evidence,
    /// The exhausted-retry queue.
    DeadLetter,
    /// A diagnostic stage work queue.
    Stage,
    /// The gateway email notification queue.
    Notify,
}

impl QueueKind {
    /// Every queue in declaration order.
    pub const ALL: [Self; 5] = [
        Self::Backtest,
        Self::Evidence,
        Self::DeadLetter,
        Self::Stage,
        Self::Notify,
    ];

    /// The generation-independent base name.
    #[must_use]
    pub fn base(self) -> &'static str {
        match self {
            Self::Backtest => QUEUE_BACKTEST_BASE,
            Self::Evidence => QUEUE_EVIDENCE_BASE,
            Self::DeadLetter => QUEUE_DEAD_LETTER_BASE,
            Self::Stage => QUEUE_STAGE_BASE,
            Self::Notify => QUEUE_NOTIFY_BASE,
        }
    }
}

/// The queue names of one generation.
///
/// The generation is appended to every base name. Two generations therefore
/// have disjoint queue names, which is what lets a changed declaration (a
/// different queue type, delivery limit, or dead-letter target) be deployed
/// without redeclaring a live queue. The exchange names stay stable: only the
/// queues move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueNames {
    generation: u32,
    backtest: String,
    evidence: String,
    dead_letter: String,
    stage: String,
    notify: String,
}

impl QueueNames {
    /// Build the names for one generation.
    ///
    /// The configuration rejects generation zero; this constructor does not
    /// panic on it, because a name is still well formed and a library value
    /// must not abort.
    #[must_use]
    pub fn new(generation: u32) -> Self {
        Self {
            generation,
            backtest: generated(QueueKind::Backtest, generation),
            evidence: generated(QueueKind::Evidence, generation),
            dead_letter: generated(QueueKind::DeadLetter, generation),
            stage: generated(QueueKind::Stage, generation),
            notify: generated(QueueKind::Notify, generation),
        }
    }

    /// The generation suffix.
    #[must_use]
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// The declared name of one queue.
    #[must_use]
    pub fn name(&self, kind: QueueKind) -> &str {
        match kind {
            QueueKind::Backtest => &self.backtest,
            QueueKind::Evidence => &self.evidence,
            QueueKind::DeadLetter => &self.dead_letter,
            QueueKind::Stage => &self.stage,
            QueueKind::Notify => &self.notify,
        }
    }

    /// The queue this declared name belongs to, or `None` when the name is not
    /// part of this generation.
    ///
    /// The consumer uses this to refuse a base name or another generation's
    /// name instead of silently creating a queue outside the topology.
    #[must_use]
    pub fn kind(&self, name: &str) -> Option<QueueKind> {
        QueueKind::ALL
            .into_iter()
            .find(|kind| self.name(*kind) == name)
    }
}

fn generated(kind: QueueKind, generation: u32) -> String {
    format!(
        "{}{}{}",
        kind.base(),
        QUEUE_GENERATION_SEPARATOR,
        generation
    )
}

/// Whether a routing key belongs to the diagnostic stage surface.
///
/// Evidence and workers use this to keep the two surfaces apart: a stage key
/// never selects a run handler and a run key never selects a stage handler.
#[must_use]
pub fn is_stage_routing_key(key: &str) -> bool {
    matches!(
        key,
        ROUTING_STAGE_REQUESTED
            | ROUTING_STAGE_COMPUTED
            | ROUTING_STAGE_FAILED
            | ROUTING_STAGE_CANCELLED
    )
}

/// The version carried by the control-plane message envelope.
pub const QUEUE_ENVELOPE_VERSION: u64 = 1;

/// One decoded `quantrule.queue/v1` message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueMessage {
    /// The message type, equal to the routing key.
    pub message_type: String,
    /// The reserved payload object carried by the envelope.
    pub payload: serde_json::Value,
    /// The message-specific fields carried alongside the envelope header.
    pub fields: serde_json::Map<String, serde_json::Value>,
}

impl QueueMessage {
    /// Read one message-specific field.
    #[must_use]
    pub fn field(&self, key: &str) -> Option<&serde_json::Value> {
        self.fields.get(key)
    }

    /// Read one string message-specific field.
    #[must_use]
    pub fn field_str(&self, key: &str) -> Option<&str> {
        self.field(key).and_then(serde_json::Value::as_str)
    }
}

/// Why a queue message could not be decoded as `quantrule.queue/v1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueMessageError(pub String);

impl std::fmt::Display for QueueMessageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for QueueMessageError {}

/// Whether a routing key belongs to the declared control-plane surface.
#[must_use]
pub fn is_known_routing_key(key: &str) -> bool {
    matches!(
        key,
        ROUTING_REQUESTED
            | ROUTING_COMPUTED
            | ROUTING_FAILED
            | ROUTING_CANCELLED
            | ROUTING_DEAD
            | ROUTING_STAGE_REQUESTED
            | ROUTING_STAGE_COMPUTED
            | ROUTING_STAGE_FAILED
            | ROUTING_STAGE_CANCELLED
            | ROUTING_FINALIZED
            | ROUTING_RESEARCH_DECIDED
    )
}

/// Encode one message as the documented `quantrule.queue/v1` envelope.
///
/// The body fields are carried alongside the envelope header and an empty
/// `payload` object, matching the published example:
/// `{ "v": 1, "type": "run.requested", "run_id": "…", "payload": {} }`.
#[must_use]
pub fn encode(message_type: &str, body: serde_json::Value) -> Vec<u8> {
    let mut envelope = serde_json::Map::new();
    envelope.insert(
        "v".to_owned(),
        serde_json::Value::from(QUEUE_ENVELOPE_VERSION),
    );
    envelope.insert(
        "type".to_owned(),
        serde_json::Value::from(message_type.to_owned()),
    );
    if let serde_json::Value::Object(body) = body {
        for (key, value) in body {
            if !matches!(key.as_str(), "v" | "type" | "payload") {
                envelope.insert(key, value);
            }
        }
    }
    envelope.insert(
        "payload".to_owned(),
        serde_json::Value::Object(serde_json::Map::new()),
    );
    serde_json::to_vec(&serde_json::Value::Object(envelope)).unwrap_or_default()
}

/// Decode one `quantrule.queue/v1` message without checking its type.
///
/// # Errors
///
/// Returns [`QueueMessageError`] when the bytes are not a JSON object, the
/// envelope version is not 1, the type is unknown, or the payload is not an
/// object.
pub fn decode(bytes: &[u8]) -> Result<QueueMessage, QueueMessageError> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|error| QueueMessageError(format!("the message is not JSON: {error}")))?;
    let serde_json::Value::Object(mut object) = value else {
        return Err(QueueMessageError(
            "the message is not a JSON object".to_owned(),
        ));
    };
    let version = object
        .remove("v")
        .ok_or_else(|| QueueMessageError("the message has no envelope version".to_owned()))?;
    if version.as_u64() != Some(QUEUE_ENVELOPE_VERSION) {
        return Err(QueueMessageError(format!(
            "the message envelope version is not {QUEUE_ENVELOPE_VERSION}"
        )));
    }
    let message_type = match object.remove("type") {
        Some(serde_json::Value::String(message_type)) => message_type,
        _ => {
            return Err(QueueMessageError(
                "the message has no string type".to_owned(),
            ));
        }
    };
    if !is_known_routing_key(&message_type) {
        return Err(QueueMessageError(format!(
            "the message type {message_type:?} is not declared"
        )));
    }
    let payload = object
        .remove("payload")
        .ok_or_else(|| QueueMessageError("the message has no payload object".to_owned()))?;
    if !payload.is_object() {
        return Err(QueueMessageError(
            "the message payload is not an object".to_owned(),
        ));
    }
    Ok(QueueMessage {
        message_type,
        payload,
        fields: object,
    })
}

/// Decode one message and require its type to match the routing key.
///
/// # Errors
///
/// Returns [`QueueMessageError`] when the message is invalid or its type does
/// not equal `expected_type`.
pub fn decode_for(expected_type: &str, bytes: &[u8]) -> Result<QueueMessage, QueueMessageError> {
    let message = decode(bytes)?;
    if message.message_type != expected_type {
        return Err(QueueMessageError(format!(
            "the message type {} does not match routing key {expected_type}",
            message.message_type
        )));
    }
    Ok(message)
}

/// One claimed message and the lease that owns it.
///
/// The bytes are the producer's, unchanged. A redelivery carries the same
/// payload, so a consumer can hash it and compare digests; only `attempts` and
/// the redelivery flag differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    /// The stored message identity, stable across redeliveries.
    pub id: i64,
    /// The routing key the producer published under.
    pub routing_key: String,
    /// The exact bytes the producer published.
    pub payload: Vec<u8>,
    /// How many times this message has been delivered, including this one.
    pub attempts: u32,
    /// The opaque lease token that must accompany an acknowledgement.
    pub lease_owner: String,
}

impl Delivery {
    /// Whether this is a redelivery, which is true after the first attempt.
    #[must_use]
    pub fn redelivered(&self) -> bool {
        self.attempts > 1
    }
}

/// An exhausted message kept for the operator.
///
/// A dead letter carries the original bytes. A broker-dead-lettered work
/// message keeps its original routing key and gains the broker's `x-death`
/// header; the worker's explicit retry-budget publish uses [`ROUTING_DEAD`].
/// The queue never rewrites the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeadLetter {
    /// The dead-letter row identity.
    pub id: i64,
    /// The routing key the message was dead-lettered under.
    pub routing_key: String,
    /// The routing key the message was originally published under, when it
    /// arrived through a delivery rather than a direct publish.
    pub source_routing_key: Option<String>,
    /// The original bytes, unchanged.
    pub payload: Vec<u8>,
    /// How many deliveries the message had before it was dead-lettered.
    pub attempts: u32,
    /// Why the message was dead-lettered.
    pub reason: String,
    /// When the dead-letter row was written, RFC 3339 UTC.
    pub dead_lettered_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_queue_and_routing_key_has_one_name() {
        let queues = [
            QUEUE_BACKTEST_BASE,
            QUEUE_EVIDENCE_BASE,
            QUEUE_DEAD_LETTER_BASE,
            QUEUE_STAGE_BASE,
            QUEUE_NOTIFY_BASE,
        ];
        let keys = [
            ROUTING_REQUESTED,
            ROUTING_COMPUTED,
            ROUTING_FAILED,
            ROUTING_CANCELLED,
            ROUTING_DEAD,
            ROUTING_STAGE_REQUESTED,
            ROUTING_STAGE_COMPUTED,
            ROUTING_STAGE_FAILED,
            ROUTING_STAGE_CANCELLED,
            ROUTING_FINALIZED,
            ROUTING_RESEARCH_DECIDED,
        ];
        for (index, name) in queues.iter().enumerate() {
            assert!(!name.is_empty());
            assert!(!queues[..index].contains(name));
        }
        for (index, name) in keys.iter().enumerate() {
            assert!(!name.is_empty());
            assert!(!keys[..index].contains(name));
        }
        assert_ne!(QUEUE_BACKTEST_BASE, QUEUE_EVIDENCE_BASE);
        assert_ne!(QUEUE_EVIDENCE_BASE, QUEUE_DEAD_LETTER_BASE);
        assert_ne!(QUEUE_STAGE_BASE, QUEUE_BACKTEST_BASE);
    }

    #[test]
    fn every_queue_name_carries_the_generation() {
        let names = QueueNames::new(1);
        assert_eq!(names.generation(), 1);
        assert_eq!(names.name(QueueKind::Backtest), "runs.backtest.g1");
        assert_eq!(names.name(QueueKind::Evidence), "runs.evidence.g1");
        assert_eq!(names.name(QueueKind::DeadLetter), "runs.dead-letter.g1");
        assert_eq!(names.name(QueueKind::Stage), "stages.worker.g1");
        assert_eq!(names.name(QueueKind::Notify), "notifications.gateway.g1");
        for kind in QueueKind::ALL {
            assert!(names.name(kind).ends_with(".g1"), "{}", names.name(kind));
            assert_eq!(names.kind(names.name(kind)), Some(kind));
        }
    }

    #[test]
    fn a_new_generation_uses_new_names_and_rejects_the_old_ones() {
        let first = QueueNames::new(1);
        let second = QueueNames::new(2);
        for kind in QueueKind::ALL {
            assert_ne!(first.name(kind), second.name(kind));
            assert_eq!(second.kind(first.name(kind)), None);
            assert_eq!(first.kind(kind.base()), None);
        }
    }

    #[test]
    fn the_stage_surface_is_separate_from_the_run_surface() {
        for key in [
            ROUTING_STAGE_REQUESTED,
            ROUTING_STAGE_COMPUTED,
            ROUTING_STAGE_FAILED,
            ROUTING_STAGE_CANCELLED,
        ] {
            assert!(is_stage_routing_key(key), "{key}");
            assert!(key.starts_with("stage."), "{key}");
        }
        for key in [
            ROUTING_REQUESTED,
            ROUTING_COMPUTED,
            ROUTING_FAILED,
            ROUTING_CANCELLED,
            ROUTING_DEAD,
            ROUTING_FINALIZED,
            ROUTING_RESEARCH_DECIDED,
        ] {
            assert!(!is_stage_routing_key(key), "{key}");
        }
    }

    #[test]
    fn the_envelope_round_trips_and_rejects_flat_messages() {
        let bytes = encode(ROUTING_REQUESTED, serde_json::json!({"run_id": "run-1"}));
        let value: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(value["v"], serde_json::json!(1));
        assert_eq!(value["type"], serde_json::json!("run.requested"));
        assert_eq!(value["run_id"], serde_json::json!("run-1"));
        assert_eq!(value["payload"], serde_json::json!({}));
        let decoded = decode_for(ROUTING_REQUESTED, &bytes).expect("decode");
        assert_eq!(decoded.field_str("run_id"), Some("run-1"));
        assert!(decode_for(ROUTING_CANCELLED, &bytes).is_err());
        assert!(
            decode(br#"{"run_id":"run-1"}"#).is_err(),
            "a flat message decoded as the documented envelope"
        );
        assert!(
            decode(br#"{"v":2,"type":"run.requested","payload":{}}"#).is_err(),
            "another envelope version was accepted"
        );
        assert!(
            decode(br#"{"v":1,"type":"not.a.key","payload":{}}"#).is_err(),
            "an undeclared message type was accepted"
        );
        assert!(
            decode(br#"{"v":1,"type":"run.requested","payload":[]}"#).is_err(),
            "a non-object payload was accepted"
        );
    }

    #[test]
    fn a_delivery_is_a_redelivery_after_the_first_attempt() {
        let first = Delivery {
            id: 1,
            routing_key: ROUTING_REQUESTED.to_owned(),
            payload: b"run".to_vec(),
            attempts: 1,
            lease_owner: "consumer-1".to_owned(),
        };
        assert!(!first.redelivered());
        let second = Delivery {
            attempts: 2,
            ..first
        };
        assert!(second.redelivered());
    }
}
