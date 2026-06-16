use p024_tcp_echo_server::run_echo_server;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

#[tokio::test]
async fn echoes_client_bytes() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let address = listener.local_addr().expect("local address");
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    let server = tokio::spawn(run_echo_server(listener, shutdown_receiver));

    let mut stream = TcpStream::connect(address).await.expect("connect");
    stream.write_all(b"hello").await.expect("write");
    stream.shutdown().await.expect("shutdown write side");

    let mut output = Vec::new();
    stream.read_to_end(&mut output).await.expect("read echo");
    assert_eq!(output, b"hello");

    let _ = shutdown_sender.send(());
    server.await.expect("server task").expect("server result");
}
