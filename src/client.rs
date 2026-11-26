use std::net::SocketAddr;

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
    sync::broadcast,
};

pub type Message = (String, SocketAddr);

pub async fn handle_client(
    mut socket: TcpStream,
    addr: SocketAddr,
    tx: broadcast::Sender<Message>,
    mut rx: broadcast::Receiver<Message>,
) {
    let (read, mut write) = socket.split();
    let mut reader = BufReader::new(read);

    let mut line = String::new();

    loop {
        tokio::select! {
            bytes_read = reader.read_line(&mut line) => {
                if bytes_read.unwrap() == 0 {
                    break;
                }

                tx.send((std::mem::take(&mut line), addr)).unwrap();
            }

            result = rx.recv() => {
                let (msg, sender_addr) = result.unwrap();

                if sender_addr != addr {
                    write.write_all(msg.as_bytes()).await.unwrap();
                }
            }
        }
    }
}
