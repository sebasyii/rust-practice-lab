use libp2p::{identity, PeerId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalPeer {
    pub peer_id: PeerId,
}

pub fn generate_local_peer() -> LocalPeer {
    let keypair = identity::Keypair::generate_ed25519();
    let peer_id = PeerId::from(keypair.public());
    LocalPeer { peer_id }
}

pub fn peer_id_string(peer: &LocalPeer) -> String {
    peer.peer_id.to_string()
}
