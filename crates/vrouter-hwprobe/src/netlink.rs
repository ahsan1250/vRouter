//! Read-only rtnetlink link enrichment.
//!
//! Sysfs remains the primary inventory source. This collector is opt-in because a fixture-backed
//! probe must not read the host netlink namespace.

use netlink_packet_core::{
    Emitable, NetlinkHeader, NetlinkMessage, NetlinkPayload, NLM_F_DUMP, NLM_F_REQUEST,
};
use netlink_packet_route::{
    link::{LinkAttribute, LinkMessage},
    RouteNetlinkMessage,
};
use netlink_sys::{Socket, SocketAddr};

/// Link facts observed through rtnetlink.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetlinkLink {
    /// Interface name.
    pub ifname: String,
    /// Interface index.
    pub ifindex: u32,
    /// MTU.
    pub mtu: Option<u32>,
    /// Operational state.
    pub operstate: Option<String>,
    /// Physical port name.
    pub phys_port_name: Option<String>,
    /// Carrier state.
    pub carrier: Option<bool>,
}

/// Netlink collection failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NetlinkError {
    /// Socket creation, bind or connect failed.
    #[error("rtnetlink socket failed: {0}")]
    Socket(String),
    /// Request emission or send failed.
    #[error("rtnetlink request failed: {0}")]
    Send(String),
    /// Response receive failed.
    #[error("rtnetlink receive failed: {0}")]
    Receive(String),
    /// Response decode failed.
    #[error("rtnetlink response invalid: {0}")]
    Parse(String),
}

/// Dumps all links from the current network namespace.
pub fn collect_links() -> Result<Vec<NetlinkLink>, NetlinkError> {
    let socket = Socket::new(libc::NETLINK_ROUTE as isize)
        .map_err(|error| NetlinkError::Socket(error.to_string()))?;
    socket
        .bind_auto()
        .map_err(|error| NetlinkError::Socket(error.to_string()))?;
    socket
        .connect(&SocketAddr::new(0, 0))
        .map_err(|error| NetlinkError::Socket(error.to_string()))?;

    let mut packet = NetlinkMessage::new(
        NetlinkHeader::default(),
        NetlinkPayload::from(RouteNetlinkMessage::GetLink(LinkMessage::default())),
    );
    packet.header.flags = NLM_F_DUMP | NLM_F_REQUEST;
    packet.header.sequence_number = 1;
    let mut request = Vec::new();
    packet
        .emit(&mut request)
        .map_err(|error| NetlinkError::Send(error.to_string()))?;
    socket
        .send(&request, 0)
        .map_err(|error| NetlinkError::Send(error.to_string()))?;

    let mut receive_buffer = vec![0_u8; 64 * 1024];
    let mut links = Vec::new();
    loop {
        let size = socket
            .recv(&mut receive_buffer[..], 0)
            .map_err(|error| NetlinkError::Receive(error.to_string()))?;
        let mut offset = 0;
        loop {
            let bytes = &receive_buffer[offset..size];
            let message: NetlinkMessage<RouteNetlinkMessage> =
                NetlinkMessage::deserialize(bytes)
                    .map_err(|error| NetlinkError::Parse(error.to_string()))?;
            match message.payload {
                NetlinkPayload::Done(_) => {
                    links.sort_by_key(|link: &NetlinkLink| link.ifindex);
                    return Ok(links);
                }
                NetlinkPayload::Error(error) => {
                    return Err(NetlinkError::Parse(format!("{error:?}")))
                }
                NetlinkPayload::InnerMessage(RouteNetlinkMessage::NewLink(link)) => {
                    if let Some(link) = link_from_message(link) {
                        links.push(link);
                    }
                }
                _ => {}
            }
            offset += message.header.length as usize;
            if offset == size || message.header.length == 0 {
                break;
            }
        }
    }
}

fn link_from_message(message: LinkMessage) -> Option<NetlinkLink> {
    let mut ifname = None;
    let mut mtu = None;
    let mut operstate = None;
    let mut phys_port_name = None;
    let mut carrier = None;
    for attribute in message.attributes {
        match attribute {
            LinkAttribute::IfName(value) => ifname = Some(value),
            LinkAttribute::Mtu(value) => mtu = Some(value),
            LinkAttribute::OperState(value) => {
                operstate = Some(format!("{value:?}").to_lowercase())
            }
            LinkAttribute::PhysPortName(value) => phys_port_name = Some(value),
            LinkAttribute::Carrier(value) => carrier = Some(value),
            _ => {}
        }
    }
    Some(NetlinkLink {
        ifname: ifname?,
        ifindex: message.header.index,
        mtu,
        operstate,
        phys_port_name,
        carrier,
    })
}

#[cfg(test)]
mod tests {
    use netlink_packet_route::link::{LinkAttribute, LinkMessage};

    use super::link_from_message;

    #[test]
    fn parses_link_attributes() {
        let mut message = LinkMessage::default();
        message.header.index = 7;
        message.attributes = vec![
            LinkAttribute::IfName("eth0".to_owned()),
            LinkAttribute::Mtu(9000),
            LinkAttribute::PhysPortName("0".to_owned()),
            LinkAttribute::Carrier(true),
        ];
        let link = link_from_message(message).expect("link");
        assert_eq!(link.ifname, "eth0");
        assert_eq!(link.ifindex, 7);
        assert_eq!(link.mtu, Some(9000));
        assert_eq!(link.phys_port_name.as_deref(), Some("0"));
        assert_eq!(link.carrier, Some(true));
    }
}
