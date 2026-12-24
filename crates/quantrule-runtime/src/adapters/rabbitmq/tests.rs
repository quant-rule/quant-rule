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
