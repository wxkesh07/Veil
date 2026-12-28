use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use p256::elliptic_curve::Generate;
use p256::{
    ecdh::EphemeralSecret,
    ecdsa::{
        Signature, SigningKey,
        signature::{Signer, Verifier},
    },
};
use std::{hint::black_box, time::Duration};
use veil_crypto as crypto;
fn benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("operations");
    group
        .sample_size(10)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2));
    let identity = crypto::identity(&crypto::new_seed().unwrap());
    let public = crypto::public(&identity);
    let signature = crypto::sign(&identity, b"bench");
    let (dk, ek) = crypto::ephemeral();
    let (ct, _) = crypto::encapsulate(&ek).unwrap();
    group.bench_function("mlkem768_keygen", |b| b.iter(crypto::ephemeral));
    group.bench_function("mlkem768_encapsulate", |b| {
        b.iter(|| crypto::encapsulate(black_box(&ek)).unwrap())
    });
    group.bench_function("mlkem768_decapsulate", |b| {
        b.iter(|| crypto::decapsulate(&dk, black_box(&ct)).unwrap())
    });
    group.bench_function("mldsa65_keygen", |b| {
        b.iter(|| crypto::identity(&crypto::new_seed().unwrap()))
    });
    group.bench_function("mldsa65_sign", |b| {
        b.iter(|| crypto::sign(&identity, black_box(b"bench")))
    });
    group.bench_function("mldsa65_verify", |b| {
        b.iter(|| crypto::verify(&public, black_box(b"bench"), &signature).unwrap())
    });
    let ecc = SigningKey::generate();
    let ecc_sig: Signature = ecc.sign(b"bench");
    let eph = EphemeralSecret::generate();
    let peer = EphemeralSecret::generate().public_key();
    group.bench_function("p256_ephemeral_keygen", |b| {
        b.iter(|| {
            let secret = EphemeralSecret::generate();
            let public = secret.public_key();
            (secret, public)
        })
    });
    group.bench_function("p256_ecdh", |b| {
        b.iter(|| eph.diffie_hellman(black_box(&peer)))
    });
    group.bench_function("p256_ecdsa_sign", |b| {
        b.iter(|| {
            let sig: Signature = ecc.sign(black_box(b"bench"));
            sig
        })
    });
    group.bench_function("p256_ecdsa_verify", |b| {
        b.iter(|| {
            ecc.verifying_key()
                .verify(black_box(b"bench"), &ecc_sig)
                .unwrap()
        })
    });
    group.finish();
    let mut group = c.benchmark_group("aes256gcm");
    group
        .sample_size(10)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2));
    let key = crypto::new_seed().unwrap();
    let data = vec![0u8; 32768];
    let ciphertext = crypto::seal(&key, 0, &data).unwrap();
    let mut seq = 1;
    group.throughput(Throughput::Bytes(data.len() as u64));
    group.bench_function("encrypt_32k", |b| {
        b.iter(|| {
            let record = crypto::seal(&key, seq, black_box(&data)).unwrap();
            seq += 1;
            record
        })
    });
    group.bench_function("decrypt_32k", |b| {
        b.iter(|| crypto::open(&key, 0, black_box(&ciphertext)).unwrap())
    });
    group.finish();
}
criterion_group!(benches, benchmarks);
criterion_main!(benches);
