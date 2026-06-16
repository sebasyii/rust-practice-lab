use std::io;

use tokio::net::TcpListener;
use tokio::sync::oneshot;

pub async fn run_echo_server(
    _listener: TcpListener,
    _shutdown: oneshot::Receiver<()>,
) -> io::Result<()> {
    todo!("accept TCP clients and echo bytes until shutdown")
}
