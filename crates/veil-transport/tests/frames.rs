use tokio::{
    io::AsyncWriteExt,
    net::{TcpListener, TcpStream},
};
#[tokio::test]
async fn rejects_oversized_and_empty_frames() {
    for size in [0, veil_transport::MAX_FRAME as u32 + 1] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = async {
            let mut stream = TcpStream::connect(addr).await.unwrap();
            stream.write_u32(size).await.unwrap();
        };
        let server = async {
            let (mut stream, _) = listener.accept().await.unwrap();
            assert!(veil_transport::read(&mut stream).await.is_err());
        };
        tokio::join!(client, server);
    }
}
