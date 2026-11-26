mod client;

use tokio::{net::TcpListener, sync::broadcast};

use client::handle_client;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("localhost:8080").await.unwrap();

    let (tx, _) = broadcast::channel(10);

    loop {
        let (socket, addr) = listener.accept().await.unwrap();

        let tx = tx.clone();
        let rx = tx.subscribe();

        tokio::spawn(handle_client(socket, addr, tx, rx));
    }
}
