# Changelog

## 0.11.12 (2026-12-23)

- The version follows Sew 0.11.12. No API or behaviour change.

## 0.11.11 (2026-12-16)

- The version follows Sew 0.11.11. No API or behaviour change.

## 0.11.10 (2026-12-13)

- The version follows Sew 0.11.10. No API or behaviour change.

## 0.11.9 (2026-12-12)

- The version follows Sew 0.11.9. No API or behaviour change.

## 0.11.8 (2026-12-08)

- The version follows Sew 0.11.8.
- Ed25519 keys and signatures now use the current major release of ed25519-dalek, which is built on a curve25519-dalek release that resolves advisory RUSTSEC-2026-0620. The same seed gives the same key and the same message the same signature as before.

## 0.11.7 (2026-11-28)

- The version follows Sew 0.11.7. No API or behaviour change.

## 0.11.6 (2026-11-25)

- The version follows Sew 0.11.6. No API or behaviour change.

## 0.11.5 (2026-11-25)

- The version follows Sew 0.11.5. No API or behaviour change.

## 0.11.4 (2026-11-22)

- The version follows Sew 0.11.4. No API or behaviour change.

## 0.11.3 (2026-11-21)

- The version follows Sew 0.11.3. No API or behaviour change.

## 0.11.2 (2026-11-20)

- The version follows Sew 0.11.2. No API or behaviour change.

## 0.11.1 (2026-11-20)

- The version follows Sew 0.11.1. No API or behaviour change.

## 0.11.0 (2026-11-19)

- The version follows Sew 0.11.0. No API or behaviour change.

## 0.10.6 (2026-11-19)

- The version follows Sew 0.10.6. No API or behaviour change.

## 0.10.5 (2026-11-18)

- The version follows Sew 0.10.5. No API or behaviour change.

## 0.10.4 (2026-11-17)

- The version follows Sew 0.10.4. No API or behaviour change. The package's metadata and
  README follow the published-crate standard (issues, MSRV, features, a compiling example that
  runs as a doc test).

## 0.10.3 (2026-11-16)

- The version follows Sew 0.10.3. No API or behaviour change.

## 0.10.2 (2026-11-16)

- The version follows Sew 0.10.2 (there is no 0.10.1). No API or behaviour change.

## 0.10.0 (2026-11-15)

- The version follows Sew 0.10.0. No API or behaviour change.

## 0.9.3 (2026-11-12)

- The version follows Sew 0.9.3. No API or behaviour change.

## 0.9.2 (2026-11-11)

- The version follows Sew 0.9.2. No API or behaviour change.

## 0.9.0 (2026-11-10)

- The version follows Sew 0.9.0. The first release on crates.io (0.7.2 to 0.8.3 were in the
  sew-crates mirror only).
- The `rfc9180-vectors` feature is gone. It only compiled a test of Sew's repository, whose
  vectors are not in the package, so turning it on broke the build; the test now runs in Sew's
  repository without a feature.
- `SignatureKeyPair` (and its `StorageId`): the signature key pair of a basic credential,
  replacing `openmls_basic_credential`'s with the same API (`new`, `from_raw`, `public`,
  `to_public_vec`, `signature_scheme`, `id`, `store`, `read`, `delete`, `Signer`) and the same
  key, signature, serde, TLS and storage formats, for Ed25519 and ECDSA P-256 (P-384 is refused,
  as the provider refuses it). Key pairs and groups made with either work with the other.
- On RustCrypto's current line: `p256` 0.14 and `hpke` 0.15.1 (both on `crypto-bigint` 0.7). The
  crate no longer links `crypto-bigint` 0.5.5 (RUSTSEC-2026-0387). Signatures, public keys, HPKE
  ciphertexts and exporters are unchanged, and the RFC 9180 vectors still pass.
- `derive_hpke_keypair` now returns clamped X25519 private keys (RFC 9180 §7.1.2); public keys,
  ciphertexts and exporters are unchanged. Before, it returned the unclamped bytes; it is the
  same key, and either form opens the same ciphertexts.

## 0.8.3 (2026-11-10)

- The version follows Sew 0.8.3. No API or behaviour change.

## 0.8.2 (2026-11-06)

- The version follows Sew 0.8.2. No API or behaviour change.

## 0.8.1 (2026-11-06)

- The version follows Sew 0.8.1. No API or behaviour change.

## 0.8.0 (2026-11-05)

- The version follows Sew 0.8.0. The README is revised. No API or behaviour change.

## 0.7.4 (2026-11-05)

- The version follows Sew 0.7.4. The README is revised. No API or behaviour change.

## 0.7.3 (2026-11-04)

- The version follows Sew 0.7.3. No API or behaviour change.

## 0.7.2 (2026-11-03)

- First mirror release.
- `MlsCrypto`, an implementation of `openmls_traits` 0.6's `OpenMlsCrypto` and `OpenMlsRand` over
  RustCrypto crates, with HPKE (RFC 9180, base mode) from the `hpke` crate 0.13.0.
- `MlsProvider`, `MlsCrypto` with `openmls_memory_storage`'s `MemoryStorage`, as an OpenMLS
  provider.
- Ciphersuites 0x0001, 0x0002 and 0x0003, with the behaviour of `openmls_rust_crypto` 0.6.0 for
  each.
- Builds for Linux, macOS, Windows and wasm32.
- Licence: MIT OR Apache-2.0. `src/crypto.rs` is derived from `openmls_rust_crypto` 0.6.0 (MIT);
  `NOTICE` carries its licence.
