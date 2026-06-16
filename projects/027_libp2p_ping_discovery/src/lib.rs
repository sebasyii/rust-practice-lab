use libp2p::PeerId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalPeer {
    pub peer_id: PeerId,
}

pub fn generate_local_peer() -> LocalPeer {
    todo!("generate a local libp2p peer identity")
}

pub fn peer_id_string(_peer: &LocalPeer) -> String {
    todo!("return the peer id as a string")
}
