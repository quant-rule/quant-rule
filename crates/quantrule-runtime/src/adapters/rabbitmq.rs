//! The RabbitMQ adapter.
//!
//! The only module allowed to name the `lapin` client. A message is bytes plus a
//! routing key; the envelope is `quantrule.queue/v1` and belongs to the caller.
//!
//! # Topology
//!
//! Every queue is a durable quorum queue. The run, evidence, and stage work
//! queues carry a three-delivery limit and dead-letter to
//! [`DEAD_LETTER_EXCHANGE`]; the dead-letter queue itself has no dead-letter
//! target, so an exhausted message cannot loop. Queue names come from
//! [`QueueNames`], which appends the configured generation. A changed
//! declaration therefore arrives under a new name instead of colliding with a
//! live queue.
//!
//! The adapter declares the topology when it connects, so both the producer and
//! the consumer have the same arguments. The consumer re-declares the one queue
//! it consumes with the same arguments; a mismatch is a broker error, not a
//! silent second definition.
//!
//! The connection sits behind a shared lock. A consumer that loses the broker
//! rebuilds it through [`crate::adapters::QueueConsumer::reconnect`] from the
//! stored URL and CA; a retry never reuses the closed socket.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicPublishOptions, BasicQosOptions, BasicRejectOptions,
    ConfirmSelectOptions, ExchangeDeclareOptions, QueueBindOptions, QueueDeclareOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use lapin::{
    Channel, Confirmation, Connection, DefaultConnectionBuilder, ExchangeKind, tcp::OwnedTLSConfig,
};

use crate::adapters::{
    Backend, BoxFuture, Message, MessageHandler, Queue, QueueConsumer, QueueError,
};
use crate::queue::{
    QueueKind, QueueNames, ROUTING_CANCELLED, ROUTING_COMPUTED, ROUTING_DEAD, ROUTING_FINALIZED,
    ROUTING_REQUESTED, ROUTING_RESEARCH_DECIDED, ROUTING_STAGE_CANCELLED, ROUTING_STAGE_REQUESTED,
};

/// The control-plane exchange every run and stage routing key belongs to.
pub const EXCHANGE: &str = "quantrule.runs";

/// The log filter directive for this driver.
pub const LOG_FILTER_DIRECTIVE: &str = "lapin=warn";

/// The dead-letter exchange for every queue generation.
pub const DEAD_LETTER_EXCHANGE: &str = "quantrule.runs.dlx";

/// How many failed deliveries a work message gets before it is dead-lettered.
///
/// A message may be redelivered up to this many times; the next failed
/// delivery is dead-lettered. This is the broker's safety net for a consumer
/// that keeps returning an error. The worker's own retry budget is also three
/// attempts; a run that spends it marks the run failed and publishes `run.dead`
/// before acknowledging, so this limit catches a consumer that cannot reach
/// that path.
pub const DELIVERY_LIMIT: i32 = 3;

/// How many failed deliveries a notification message gets before it is dropped.
///
/// The email log stops a real send failure after five attempts; this limit is
/// one higher, so the log cap is reached before the broker discards the
/// message. A notification that fails before it can claim an email (for
/// example, an evidence read error) has a bounded number of attempts and does
/// not spin forever. The notification queue has no dead-letter exchange: a
/// dead letter no consumer reads would look like delivery while hiding the
/// loss, and the email log already records the failure.
pub const NOTIFY_DELIVERY_LIMIT: i32 = 6;

/// The queue type every queue is declared with.
const QUEUE_TYPE: &str = "quorum";

/// How long a publish waits for the broker's confirmation.
const PUBLISH_CONFIRM_TIMEOUT: Duration = Duration::from_secs(5);

/// One queue binding in the declared topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Binding {
    exchange: &'static str,
    queue: QueueKind,
    key: &'static str,
}

/// Bindings from the control-plane exchange to a work queue or the dead-letter
/// queue.
const MAIN_BINDINGS: &[Binding] = &[
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::Backtest,
        key: ROUTING_REQUESTED,
    },
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::Backtest,
        key: ROUTING_CANCELLED,
    },
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::Evidence,
        key: ROUTING_COMPUTED,
    },
    // The worker publishes `run.dead` explicitly when its retry budget is
    // spent. The same queue also receives broker-dead-lettered work.
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_DEAD,
    },
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::Stage,
        key: ROUTING_STAGE_REQUESTED,
    },
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::Stage,
        key: ROUTING_STAGE_CANCELLED,
    },
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::Notify,
        key: ROUTING_FINALIZED,
    },
    Binding {
        exchange: EXCHANGE,
        queue: QueueKind::Notify,
        key: ROUTING_RESEARCH_DECIDED,
    },
];

/// Bindings from the dead-letter exchange to the dead-letter queue.
///
/// The original routing key is preserved, so an exhausted `run.requested`
/// arrives as `run.requested` and an operator can replay it unchanged. The
/// `x-death` header records the source queue, the reason, and the count.
const DEAD_LETTER_BINDINGS: &[Binding] = &[
    Binding {
        exchange: DEAD_LETTER_EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_REQUESTED,
    },
    Binding {
        exchange: DEAD_LETTER_EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_CANCELLED,
    },
    Binding {
        exchange: DEAD_LETTER_EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_COMPUTED,
    },
    Binding {
        exchange: DEAD_LETTER_EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_STAGE_REQUESTED,
    },
    Binding {
        exchange: DEAD_LETTER_EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_STAGE_CANCELLED,
    },
    Binding {
        exchange: DEAD_LETTER_EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_FINALIZED,
    },
    Binding {
        exchange: DEAD_LETTER_EXCHANGE,
        queue: QueueKind::DeadLetter,
        key: ROUTING_RESEARCH_DECIDED,
    },
];

/// A RabbitMQ channel.
pub struct RabbitQueue {
    shared: Arc<RabbitShared>,
}

/// The connection state shared by every cloned consumer future.
struct RabbitShared {
    url: String,
    ca: Option<PathBuf>,
    names: QueueNames,
    state: std::sync::RwLock<RabbitState>,
}

/// The live connection and publisher channel.
struct RabbitState {
    connection: Arc<Connection>,
    channel: Channel,
}

impl std::fmt::Debug for RabbitQueue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RabbitQueue")
            .field("exchange", &EXCHANGE)
            .field("generation", &self.shared.names.generation())
            .finish()
    }
}

impl RabbitQueue {
    /// Connect and declare the durable exchanges and the queue generation.
    ///
    /// # Errors
    ///
    /// Returns the broker message when the connection or a declaration fails.
    pub async fn connect(url: &str, names: QueueNames) -> Result<Self, QueueError> {
        Self::connect_with_tls(url, names, None).await
    }

    /// Connect and declare the topology, optionally trusting one private CA.
    ///
    /// When `ca` names a PEM bundle, the connection uses `amqps://` and only
    /// that bundle as the root of trust. A missing file, a handshake failure or
    /// a hostname mismatch returns an error; there is no plaintext retry. The
    /// queue declarations, quorum type, delivery limit and dead-letter
    /// exchange are unchanged.
    ///
    /// # Errors
    ///
    /// Returns the broker or CA message when the connection or a declaration
    /// fails.
    pub async fn connect_with_tls(
        url: &str,
        names: QueueNames,
        ca: Option<&Path>,
    ) -> Result<Self, QueueError> {
        let state = connect_state(url, ca, &names).await?;
        Ok(Self {
            shared: Arc::new(RabbitShared {
                url: url.to_owned(),
                ca: ca.map(Path::to_path_buf),
                names,
                state: std::sync::RwLock::new(state),
            }),
        })
    }

    /// The queue generation this connection declared and consumes.
    #[must_use]
    pub fn names(&self) -> &QueueNames {
        &self.shared.names
    }

    /// Whether the broker is still connected.
    ///
    /// # Errors
    ///
    /// Returns the library state when the connection is not open, or when the
    /// connection state cannot be read.
    pub fn check(&self) -> Result<(), QueueError> {
        let state = self
            .shared
            .state
            .read()
            .map_err(|_| QueueError("the queue connection state is poisoned".to_owned()))?;
        if state.connection.status().connected() {
            Ok(())
        } else {
            Err(QueueError(format!(
                "connection {:?}",
                state.connection.status()
            )))
        }
    }

    /// Reopen the connection from the stored URL and CA when it is dead.
    ///
    /// A live connection is left alone. A reconnect is idempotent: if two
    /// consumers race, the freshest state wins and the other connection is
    /// dropped rather than reused.
    ///
    /// # Errors
    ///
    /// Returns the broker or CA message when the new connection fails.
    pub async fn reopen(&self) -> Result<(), QueueError> {
        reopen(&self.shared).await
    }

    /// Read a declared queue's message count with a passive declare.
    ///
    /// The publish channel is reused; a passive declare does not change the
    /// queue. The caller labels the result with a fixed queue kind, never the
    /// generated name.
    ///
    /// # Errors
    ///
    /// Returns the broker error when the queue is absent or the channel fails.
    pub async fn depth(&self, queue: &str) -> Result<u64, QueueError> {
        let channel = self
            .shared
            .state
            .read()
            .map_err(|_| QueueError("the queue connection state is poisoned".to_owned()))?
            .channel
            .clone();
        let declared = channel
            .queue_declare(
                queue.into(),
                QueueDeclareOptions {
                    passive: true,
                    ..QueueDeclareOptions::default()
                },
                FieldTable::default(),
            )
            .await
            .map_err(|error| QueueError(error.to_string()))?;
        Ok(u64::from(declared.message_count()))
    }

    /// The live connection for a new consumer channel.
    fn consume_connection(&self) -> Result<Arc<Connection>, QueueError> {
        let state = self
            .shared
            .state
            .read()
            .map_err(|_| QueueError("the queue connection state is poisoned".to_owned()))?;
        Ok(Arc::clone(&state.connection))
    }
}

/// Reopen a shared connection when it is not connected.
async fn reopen(shared: &RabbitShared) -> Result<(), QueueError> {
    {
        let state = shared
            .state
            .read()
            .map_err(|_| QueueError("the queue connection state is poisoned".to_owned()))?;
        if state.connection.status().connected() {
            return Ok(());
        }
    }
    let state = connect_state(&shared.url, shared.ca.as_deref(), &shared.names).await?;
    let mut current = shared
        .state
        .write()
        .map_err(|_| QueueError("the queue connection state is poisoned".to_owned()))?;
    *current = state;
    Ok(())
}

impl Queue for RabbitQueue {
    fn backend(&self) -> Backend {
        Backend::RabbitMq
    }

    fn publish(&self, routing_key: &str, payload: Vec<u8>) -> BoxFuture<Result<(), QueueError>> {
        let channel = match self.shared.state.read() {
            Ok(state) => state.channel.clone(),
            Err(_) => {
                return Box::pin(async {
                    Err(QueueError(
                        "the queue connection state is poisoned".to_owned(),
                    ))
                });
            }
        };
        let routing_key = routing_key.to_owned();
        Box::pin(async move {
            let confirmation = channel
                .basic_publish(
                    EXCHANGE.into(),
                    routing_key.as_str().into(),
                    BasicPublishOptions::default(),
                    &payload,
                    lapin::BasicProperties::default().with_delivery_mode(2),
                )
                .await
                .map_err(|error| QueueError(error.to_string()))?;
            match tokio::time::timeout(PUBLISH_CONFIRM_TIMEOUT, confirmation).await {
                Ok(result) => confirmed(result),
                Err(_) => Err(QueueError(
                    "the broker did not confirm the message in time".to_owned(),
                )),
            }
        })
    }
}

impl RabbitQueue {
    /// The consumer loop, optionally bounded by a drain signal.
    ///
    /// The prefetch slot is one delivery. A drain signal observed between
    /// deliveries returns immediately and drops the consumer, so the broker
    /// requeues an unacknowledged message. A handler already running is never
    /// interrupted: it finishes, and the next loop iteration sees the signal.
    fn consume_inner(
        &self,
        queue: &str,
        handler: MessageHandler,
        shutdown: Option<crate::shutdown::Shutdown>,
    ) -> BoxFuture<Result<(), QueueError>> {
        let connection = match self.consume_connection() {
            Ok(connection) => connection,
            Err(error) => return Box::pin(async move { Err(error) }),
        };
        let names = self.shared.names.clone();
        let queue = queue.to_owned();
        Box::pin(async move {
            let kind = names.kind(&queue).ok_or_else(|| {
                QueueError(format!(
                    "{queue} is not part of queue generation {}",
                    names.generation()
                ))
            })?;
            // A consumer owns its channel and its prefetch slot. The run and
            // stage consumers therefore cannot hold each other's delivery, and
            // a second run consumer gets its own slot instead of sharing one.
            let channel = connection
                .create_channel()
                .await
                .map_err(|error| QueueError(error.to_string()))?;
            declare_queue(&channel, &queue, queue_arguments(kind)).await?;
            channel
                .basic_qos(1, BasicQosOptions::default())
                .await
                .map_err(|error| QueueError(error.to_string()))?;
            let mut arguments = FieldTable::default();
            if kind == QueueKind::Stage {
                // A diagnostic stage is lower priority than an evidence run.
                // The queues are already separate, so this keeps the stage
                // consumer from competing with a run consumer that drains the
                // same worker process.
                arguments.insert("x-priority".into(), AMQPValue::LongInt(-1));
            }
            let mut consumer = channel
                .basic_consume(
                    queue.as_str().into(),
                    format!("quantrule-{queue}").as_str().into(),
                    BasicConsumeOptions::default(),
                    arguments,
                )
                .await
                .map_err(|error| QueueError(error.to_string()))?;
            loop {
                let next = if let Some(shutdown) = &shutdown {
                    let mut wait = shutdown.clone();
                    tokio::select! {
                        biased;
                        () = wait.wait() => return Ok(()),
                        next = consumer.next() => next,
                    }
                } else {
                    consumer.next().await
                };
                let Some(delivery) = next else {
                    return Ok(());
                };
                let delivery = delivery.map_err(|error| QueueError(error.to_string()))?;
                if shutdown
                    .as_ref()
                    .is_some_and(crate::shutdown::Shutdown::is_requested)
                {
                    // A delivery raced the signal. Requeue it instead of
                    // starting work the deadline may abort.
                    delivery
                        .reject(BasicRejectOptions { requeue: true })
                        .await
                        .map_err(|error| QueueError(error.to_string()))?;
                    return Ok(());
                }
                let message = Message {
                    routing_key: delivery.routing_key.as_str().to_owned(),
                    payload: delivery.data.clone(),
                    redelivered: delivery.redelivered,
                };
                match handler(message).await {
                    Ok(()) => {
                        delivery
                            .ack(BasicAckOptions::default())
                            .await
                            .map_err(|error| QueueError(error.to_string()))?;
                    }
                    Err(error) => {
                        // RabbitMQ 4.3 and later count only `basic.reject` (a
                        // genuine failed delivery) toward the quorum delivery
                        // limit; `basic.nack` with requeue does not. Reject is
                        // therefore what makes the limit a real poison-message
                        // guard instead of an infinite requeue loop.
                        tracing::warn!(
                            queue = %queue,
                            routing_key = %delivery.routing_key,
                            delivery_count = delivery_count(&delivery),
                            "queue handler failed; rejecting the delivery"
                        );
                        delivery
                            .reject(BasicRejectOptions { requeue: true })
                            .await
                            .map_err(|error| QueueError(error.to_string()))?;
                        return Err(error);
                    }
                }
            }
        })
    }
}

impl QueueConsumer for RabbitQueue {
    fn backend(&self) -> Backend {
        Backend::RabbitMq
    }

    fn consume(&self, queue: &str, handler: MessageHandler) -> BoxFuture<Result<(), QueueError>> {
        self.consume_inner(queue, handler, None)
    }

    fn consume_until(
        &self,
        queue: &str,
        handler: MessageHandler,
        shutdown: crate::shutdown::Shutdown,
    ) -> BoxFuture<Result<(), QueueError>> {
        self.consume_inner(queue, handler, Some(shutdown))
    }

    fn reconnect(&self) -> BoxFuture<Result<(), QueueError>> {
        let shared = Arc::clone(&self.shared);
        Box::pin(async move { reopen(&shared).await })
    }
}

/// Open one connection and its confirmed publisher channel.
///
/// The CA bundle is read on every call, so a reconnect picks up a rotated
/// bundle instead of reusing the one read at process start.
async fn connect_state(
    url: &str,
    ca: Option<&Path>,
    names: &QueueNames,
) -> Result<RabbitState, QueueError> {
    let builder = DefaultConnectionBuilder::new()
        .map_err(|error| QueueError(error.to_string()))?
        .with_uri_str(url.to_owned());
    let builder = if let Some(ca) = ca {
        let pem = std::fs::read(ca)
            .map_err(|error| QueueError(format!("cannot read the queue CA bundle: {error}")))?;
        builder.with_tls_config(OwnedTLSConfig {
            identity: None,
            cert_chain: Some(
                String::from_utf8(pem)
                    .map_err(|_| QueueError("the queue CA bundle is not UTF-8 PEM".to_owned()))?,
            ),
        })
    } else {
        builder
    };
    let connection = builder
        .connect()
        .await
        .map_err(|error| QueueError(error.to_string()))?;
    let channel = connection
        .create_channel()
        .await
        .map_err(|error| QueueError(error.to_string()))?;
    // The publisher channel confirms every write before `publish` returns.
    // Consumers open their own channels below, so a consumer's QoS never
    // changes the publisher's confirmation mode.
    channel
        .confirm_select(ConfirmSelectOptions::default())
        .await
        .map_err(|error| QueueError(error.to_string()))?;
    declare_topology(&channel, names).await?;
    Ok(RabbitState {
        connection: Arc::new(connection),
        channel,
    })
}

/// Declare both exchanges, every queue in the generation, and every binding.
async fn declare_topology(channel: &Channel, names: &QueueNames) -> Result<(), QueueError> {
    declare_exchange(channel, EXCHANGE).await?;
    declare_exchange(channel, DEAD_LETTER_EXCHANGE).await?;
    for kind in QueueKind::ALL {
        declare_queue(channel, names.name(kind), queue_arguments(kind)).await?;
    }
    for binding in MAIN_BINDINGS.iter().chain(DEAD_LETTER_BINDINGS) {
        channel
            .queue_bind(
                names.name(binding.queue).into(),
                binding.exchange.into(),
                binding.key.into(),
                QueueBindOptions::default(),
                FieldTable::default(),
            )
            .await
            .map_err(|error| QueueError(error.to_string()))?;
    }
    Ok(())
}

async fn declare_exchange(channel: &Channel, name: &str) -> Result<(), QueueError> {
    channel
        .exchange_declare(
            name.into(),
            ExchangeKind::Direct,
            ExchangeDeclareOptions {
                durable: true,
                ..ExchangeDeclareOptions::default()
            },
            FieldTable::default(),
        )
        .await
        .map_err(|error| QueueError(error.to_string()))?;
    Ok(())
}

async fn declare_queue(
    channel: &Channel,
    queue: &str,
    arguments: FieldTable,
) -> Result<(), QueueError> {
    channel
        .queue_declare(
            queue.into(),
            QueueDeclareOptions {
                durable: true,
                ..QueueDeclareOptions::default()
            },
            arguments,
        )
        .await
        .map_err(|error| QueueError(error.to_string()))?;
    Ok(())
}

/// The declaration arguments for one queue.
///
/// The dead-letter queue is quorum as well, but it deliberately has no
/// dead-letter exchange and no delivery limit: a message that reaches it is
/// kept for the operator, not requeued or dead-lettered a second time.
///
/// The notification queue has its own limit and no dead-letter exchange. Its
/// consumer acknowledges a send failure at the five-attempt email log, so the
/// broker limit only catches a failure that happens before the claim; sending
/// that to a dead-letter queue with no reader would hide the loss.
fn queue_arguments(kind: QueueKind) -> FieldTable {
    let mut arguments = FieldTable::default();
    arguments.insert(
        "x-queue-type".into(),
        AMQPValue::LongString(QUEUE_TYPE.into()),
    );
    match kind {
        QueueKind::DeadLetter => {}
        QueueKind::Notify => {
            arguments.insert(
                "x-delivery-limit".into(),
                AMQPValue::LongInt(NOTIFY_DELIVERY_LIMIT),
            );
        }
        QueueKind::Backtest | QueueKind::Evidence | QueueKind::Stage => {
            arguments.insert(
                "x-delivery-limit".into(),
                AMQPValue::LongInt(DELIVERY_LIMIT),
            );
            arguments.insert(
                "x-dead-letter-exchange".into(),
                AMQPValue::LongString(DEAD_LETTER_EXCHANGE.into()),
            );
        }
    }
    arguments
}

/// The broker's delivery count for a quorum message, when it supplies one.
fn delivery_count(delivery: &lapin::message::Delivery) -> Option<i32> {
    match delivery
        .properties
        .headers()
        .as_ref()?
        .inner()
        .get("x-delivery-count")?
    {
        AMQPValue::LongInt(count) => Some(*count),
        AMQPValue::LongUInt(count) => i32::try_from(*count).ok(),
        AMQPValue::LongLongInt(count) => i32::try_from(*count).ok(),
        _ => None,
    }
}

/// Map one broker confirmation onto the queue result.
fn confirmed(result: Result<Confirmation, lapin::Error>) -> Result<(), QueueError> {
    match result {
        Ok(Confirmation::Ack(_)) => Ok(()),
        Ok(Confirmation::Nack(_)) => Err(QueueError("the broker rejected the message".to_owned())),
        Ok(Confirmation::NotRequested) => Err(QueueError(
            "the channel is not in publisher-confirm mode".to_owned(),
        )),
        Err(error) => Err(QueueError(error.to_string())),
    }
}

#[cfg(test)]
mod tls_tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Duration;

    use rcgen::{
        BasicConstraints, Certificate, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose,
        date_time_ymd,
    };
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;
    use tokio_rustls::rustls::ServerConfig;
    use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

    use super::RabbitQueue;
    use crate::queue::QueueNames;

    #[tokio::test]
    async fn a_missing_queue_ca_fails_before_connecting() {
        let error = RabbitQueue::connect_with_tls(
            "amqps://quantrule:secret@rabbitmq:5671/%2f",
            QueueNames::new(1),
            Some(Path::new("/nonexistent/quantrule-ca.crt")),
        )
        .await
        .expect_err("a missing CA must not fall back");
        assert!(error.to_string().contains("CA bundle"), "{error}");
    }

    struct Ca {
        pem: String,
        params: CertificateParams,
        key: KeyPair,
    }

    impl Ca {
        fn new() -> Self {
            let mut params = CertificateParams::new(vec!["quantrule-queue-test-ca".to_owned()])
                .expect("CA parameters");
            params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
            params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
            let key = KeyPair::generate().expect("CA key");
            let cert = params.self_signed(&key).expect("CA certificate");
            Self {
                pem: cert.pem(),
                params,
                key,
            }
        }

        fn leaf(&self) -> (Certificate, KeyPair) {
            let mut params =
                CertificateParams::new(vec!["127.0.0.1".to_owned()]).expect("leaf parameters");
            params.not_before = date_time_ymd(2024, 1, 1);
            params.not_after = date_time_ymd(2030, 1, 1);
            params.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
            let key = KeyPair::generate().expect("leaf key");
            let issuer = Issuer::from_params(&self.params, &self.key);
            let cert = params.signed_by(&key, &issuer).expect("signed leaf");
            (cert, key)
        }
    }

    fn ca_file(pem: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "qr-queue-tls-ca-{}-{}.crt",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, pem).expect("CA fixture");
        path
    }

    async fn serve(cert: Certificate, key: KeyPair) -> (u16, tokio::task::JoinHandle<()>) {
        let certificate = CertificateDer::from(cert.der().to_vec());
        let private_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der()));
        let config = ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![certificate], private_key)
            .expect("server config");
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let port = listener.local_addr().expect("address").port();
        let task = tokio::spawn(async move {
            let Ok((stream, _peer)) = listener.accept().await else {
                return;
            };
            let _ = acceptor.accept(stream).await;
        });
        (port, task)
    }

    async fn connect(port: u16, ca: &Path) -> String {
        let url = format!("amqps://guest:guest@127.0.0.1:{port}/%2f");
        let result = tokio::time::timeout(
            Duration::from_secs(10),
            RabbitQueue::connect_with_tls(&url, QueueNames::new(1), Some(ca)),
        )
        .await
        .expect("the queue connect timed out");
        match result {
            Ok(_) => panic!("the TLS fixture is not an AMQP broker"),
            Err(error) => error.to_string(),
        }
    }

    #[tokio::test]
    async fn the_private_ca_is_the_only_queue_root() {
        let _ = tokio_rustls::rustls::crypto::ring::default_provider().install_default();
        let trusted = Ca::new();
        let trusted_ca = ca_file(&trusted.pem);
        let (cert, key) = trusted.leaf();
        let (port, server) = serve(cert, key).await;
        let accepted = connect(port, &trusted_ca).await;
        assert!(
            !accepted.to_lowercase().contains("certificate"),
            "the private CA was rejected: {accepted}"
        );
        server.abort();
        let _ = std::fs::remove_file(trusted_ca);

        let unrelated = Ca::new();
        let unrelated_ca = ca_file(&unrelated.pem);
        let (cert, key) = trusted.leaf();
        let (port, server) = serve(cert, key).await;
        let rejected = connect(port, &unrelated_ca).await;
        assert!(
            rejected.to_lowercase().contains("certificate"),
            "an unrelated CA was not rejected as a certificate error: {rejected}"
        );
        server.abort();
        let _ = std::fs::remove_file(unrelated_ca);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_argument<'a>(arguments: &'a FieldTable, key: &str) -> Option<&'a str> {
        match arguments.inner().get(key)? {
            AMQPValue::LongString(value) => std::str::from_utf8(value.as_bytes()).ok(),
            _ => None,
        }
    }

    fn int_argument(arguments: &FieldTable, key: &str) -> Option<i32> {
        match arguments.inner().get(key)? {
            AMQPValue::LongInt(value) => Some(*value),
            AMQPValue::LongUInt(value) => i32::try_from(*value).ok(),
            AMQPValue::LongLongInt(value) => i32::try_from(*value).ok(),
            _ => None,
        }
    }

    fn bound_keys(exchange: &str, queue: QueueKind) -> Vec<&'static str> {
        MAIN_BINDINGS
            .iter()
            .chain(DEAD_LETTER_BINDINGS)
            .filter(|binding| binding.exchange == exchange && binding.queue == queue)
            .map(|binding| binding.key)
            .collect()
    }

    #[test]
    fn an_ack_is_success() {
        assert!(confirmed(Ok(Confirmation::Ack(None))).is_ok());
    }

    #[test]
    fn a_nack_is_an_error() {
        let error = confirmed(Ok(Confirmation::Nack(None))).expect_err("a nack is an error");
        assert!(error.0.contains("rejected"), "{error}");
    }

    #[test]
    fn a_channel_without_confirms_is_an_error() {
        let error =
            confirmed(Ok(Confirmation::NotRequested)).expect_err("a missing confirm is an error");
        assert!(error.0.contains("confirm"), "{error}");
    }

    #[test]
    fn work_queues_are_quorum_with_a_delivery_limit_and_dead_letter_exchange() {
        for kind in [QueueKind::Backtest, QueueKind::Evidence, QueueKind::Stage] {
            let arguments = queue_arguments(kind);
            assert_eq!(text_argument(&arguments, "x-queue-type"), Some("quorum"));
            assert_eq!(
                int_argument(&arguments, "x-delivery-limit"),
                Some(DELIVERY_LIMIT)
            );
            assert_eq!(
                text_argument(&arguments, "x-dead-letter-exchange"),
                Some(DEAD_LETTER_EXCHANGE)
            );
        }
    }

    #[test]
    fn the_dead_letter_queue_is_quorum_and_has_no_dead_letter_target() {
        let arguments = queue_arguments(QueueKind::DeadLetter);
        assert_eq!(text_argument(&arguments, "x-queue-type"), Some("quorum"));
        assert_eq!(int_argument(&arguments, "x-delivery-limit"), None);
        assert_eq!(text_argument(&arguments, "x-dead-letter-exchange"), None);
    }

    #[test]
    fn the_notification_queue_has_its_own_limit_and_no_dead_letter_target() {
        let arguments = queue_arguments(QueueKind::Notify);
        assert_eq!(text_argument(&arguments, "x-queue-type"), Some("quorum"));
        assert_eq!(
            int_argument(&arguments, "x-delivery-limit"),
            Some(NOTIFY_DELIVERY_LIMIT)
        );
        assert_eq!(text_argument(&arguments, "x-dead-letter-exchange"), None);
    }

    #[test]
    fn every_work_queue_is_bound_to_its_routing_keys() {
        assert_eq!(
            bound_keys(EXCHANGE, QueueKind::Backtest),
            vec![ROUTING_REQUESTED, ROUTING_CANCELLED]
        );
        assert_eq!(
            bound_keys(EXCHANGE, QueueKind::Evidence),
            vec![ROUTING_COMPUTED]
        );
        assert_eq!(
            bound_keys(EXCHANGE, QueueKind::Stage),
            vec![ROUTING_STAGE_REQUESTED, ROUTING_STAGE_CANCELLED]
        );
        assert_eq!(
            bound_keys(EXCHANGE, QueueKind::Notify),
            vec![ROUTING_FINALIZED, ROUTING_RESEARCH_DECIDED]
        );
    }

    #[test]
    fn the_dead_letter_queue_receives_explicit_and_exhausted_work() {
        assert_eq!(
            bound_keys(EXCHANGE, QueueKind::DeadLetter),
            vec![ROUTING_DEAD]
        );
        assert_eq!(
            bound_keys(DEAD_LETTER_EXCHANGE, QueueKind::DeadLetter),
            vec![
                ROUTING_REQUESTED,
                ROUTING_CANCELLED,
                ROUTING_COMPUTED,
                ROUTING_STAGE_REQUESTED,
                ROUTING_STAGE_CANCELLED,
                ROUTING_FINALIZED,
                ROUTING_RESEARCH_DECIDED,
            ]
        );
    }

    #[test]
    fn every_generation_binds_the_same_routing_keys_to_new_names() {
        let first = QueueNames::new(1);
        let second = QueueNames::new(2);
        for binding in MAIN_BINDINGS.iter().chain(DEAD_LETTER_BINDINGS) {
            assert!(first.kind(first.name(binding.queue)).is_some());
            assert_ne!(first.name(binding.queue), second.name(binding.queue));
        }
    }
}
