//! Differential vectors from the Rust iroha_version crate in the consuming Iroha checkout.
use iroha_version::{RawVersioned, UnsupportedVersion, Version, codec, error::Error};
use norito::codec::Encode;
use std::io::{self, Write};
#[derive(Debug, norito::Encode, norito::Decode)]
#[norito(decode_from_slice)]
struct Probe(u32);
impl Version for Probe {
    fn version(&self) -> u8 {
        1
    }
    fn supported_versions() -> std::ops::Range<u8> {
        1..2
    }
}
impl codec::EncodeVersioned for Probe {
    fn encode_versioned(&self) -> Vec<u8> {
        let mut out = vec![self.version()];
        out.extend(norito::codec::encode_adaptive(self));
        out
    }
}
fn blob(out: &mut impl Write, data: &[u8]) -> io::Result<()> {
    out.write_all(&u16::try_from(data.len()).unwrap().to_le_bytes())?;
    out.write_all(data)
}
fn check(out: &mut impl Write, input: &[u8], source: &[u8]) -> io::Result<()> {
    out.write_all(&[1])?;
    blob(out, input)?;
    blob(out, source)?;
    match codec::decode_exact_versioned_with_raw::<Probe>(input, source) {
        Ok(value) => {
            out.write_all(&[1])?;
            out.write_all(&value.0.to_le_bytes())?;
        }
        Err(Error::NotVersioned) => out.write_all(&[0])?,
        Err(Error::UnsupportedVersion(error)) => {
            out.write_all(&[2, error.version])?;
            let RawVersioned::NoritoBytes(raw) = error.raw;
            blob(out, &raw)?;
        }
        Err(Error::NoritoCodec(_) | Error::NoritoResourceLimit(_) | Error::ExtraBytesLeft(_)) => {
            out.write_all(&[3])?
        }
    }
    Ok(())
}
fn main() -> io::Result<()> {
    use codec::EncodeVersioned;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let valid = Probe(0x12345678).encode_versioned();
    for tag in 0..=255 {
        let mut wire = valid.clone();
        wire[0] = tag;
        check(&mut out, &wire, &[255, 0, tag, 2])?;
    }
    for len in 0..valid.len() {
        check(&mut out, &valid[..len], &valid)?;
    }
    for n in [0, 1, 42, u32::MAX] {
        let mut wire = Probe(n).encode_versioned();
        check(&mut out, &wire, &[])?;
        wire.push(0);
        check(&mut out, &wire, &[])?;
    }
    for n in [0, 1, 3, 119, 120, 127, 128, 255, 256] {
        let raw: Vec<_> = (0..n).map(|x| x as u8).collect();
        let value = RawVersioned::NoritoBytes(raw.clone());
        for tag in [0, 1, 2, 255] {
            let diagnostic = UnsupportedVersion::new(tag, value.clone());
            out.write_all(&[2, tag])?;
            blob(&mut out, &raw)?;
            blob(&mut out, &value.encode())?;
            blob(&mut out, &diagnostic.encode())?;
        }
    }
    out.write_all(&[0])
}
