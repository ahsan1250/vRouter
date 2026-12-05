//! Generated tonic/prost bindings for the canonical protobuf contracts.
//!
//! The `.proto` files under `docs/03-interfaces/protobuf/` are the source of truth. This crate
//! generates Rust bindings into `OUT_DIR` at build time; generated code is never committed.

#![allow(clippy::all)]

/// Versioned vRouter v1 protobuf API.
pub mod v1 {
    tonic::include_proto!("vrouter.v1");
}

#[cfg(test)]
mod tests {
    use prost::Message;

    use super::v1;

    fn round_trip<M>(message: M)
    where
        M: Message + Default + PartialEq + std::fmt::Debug,
    {
        let mut encoded = Vec::new();
        message.encode(&mut encoded).expect("encode");
        let decoded = M::decode(encoded.as_slice()).expect("decode");
        assert_eq!(message, decoded);
    }

    #[test]
    fn config_service_messages_round_trip() {
        round_trip(v1::Config {
            generation: 7,
            config_json: "{}".to_owned(),
            ..Default::default()
        });
        round_trip(v1::ValidationResult::default());
        round_trip(v1::CommitResult::default());
    }

    #[test]
    fn interface_and_routing_messages_round_trip() {
        round_trip(v1::Interface::default());
        round_trip(v1::Route::default());
        round_trip(v1::BgpPeer::default());
        round_trip(v1::Vrf::default());
    }

    #[test]
    fn subscriber_and_aaa_messages_round_trip() {
        round_trip(v1::Session::default());
        round_trip(v1::Pool::default());
        round_trip(v1::RadiusGroup::default());
    }

    #[test]
    fn policy_and_nat_messages_round_trip() {
        round_trip(v1::AclPolicy::default());
        round_trip(v1::QosPolicy::default());
        round_trip(v1::NatBinding::default());
        round_trip(v1::PbaBlock::default());
    }

    #[test]
    fn audit_event_telemetry_and_system_messages_round_trip() {
        round_trip(v1::AuditRecord::default());
        round_trip(v1::Event::default());
        round_trip(v1::Snapshot::default());
        round_trip(v1::Hardware::default());
    }
}
