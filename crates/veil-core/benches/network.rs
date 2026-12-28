use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use std::time::Duration;
use tokio::net::TcpListener;
use veil_core::{Connection, Packet, fingerprint, parse_pin};
fn network(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let a = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
    let b = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
    let ap = parse_pin(&fingerprint(&a)).unwrap();
    let bp = parse_pin(&fingerprint(&b)).unwrap();
    let mut group = c.benchmark_group("network");
    group
        .sample_size(10)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2));
    group.bench_function("localhost_session", |bench| {
        bench.iter(|| {
            runtime.block_on(async {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let addr = listener.local_addr().unwrap().to_string();
                let (client, server) = tokio::join!(
                    Connection::connect(&addr, &a, bp),
                    Connection::accept(&listener, &b, ap)
                );
                drop(client.unwrap());
                drop(server.unwrap());
            })
        })
    });
    let source = tempfile::tempdir().unwrap();
    let path = source.path().join("benchmark.bin");
    let size = 1024 * 1024;
    std::fs::write(&path, vec![42; size]).unwrap();
    group.throughput(Throughput::Bytes(size as u64));
    group.bench_function("localhost_file_1mib_including_session", |bench| {
        bench.iter(|| {
            runtime.block_on(async {
                let destination = tempfile::tempdir().unwrap();
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let addr = listener.local_addr().unwrap().to_string();
                let client = async {
                    let mut conn = Connection::connect(&addr, &a, bp).await.unwrap();
                    conn.send_file(&path).await.unwrap();
                };
                let server = async {
                    let mut conn = Connection::accept(&listener, &b, ap).await.unwrap();
                    let Packet::Start { name, size } = conn.receive().await.unwrap() else {
                        panic!("file start expected")
                    };
                    conn.receive_file(destination.path(), name, size)
                        .await
                        .unwrap();
                };
                tokio::join!(client, server);
            })
        })
    });
    group.finish();
}
criterion_group!(benches, network);
criterion_main!(benches);
