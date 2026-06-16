use std::io;

use tokio::net::TcpListener;
use tokio::sync::oneshot;

pub async fn run_echo_server(
    listener: TcpListener,
    mut shutdown: oneshot::Receiver<()>,
) -> io::Result<()> {
    loop {
        tokio::select! {
            result = listener.accept() => {
                let (stream, _) = result?;
                let (mut reader, mut writer) = stream.into_split();
                tokio::spawn(async move {
                    let _ = tokio::io::copy(&mut reader, &mut writer).await;
                });
            }
            _ = &mut shutdown => {
                return Ok(());
            }
        }
    }
}
