use anyhow::{Result, anyhow, bail};
use prost::Message;

use crate::frames::FrameTable;
use crate::model::{Node, Thread};
use crate::proto::SamplerData;

pub struct Sampler {
    pub data: SamplerData,
    pub threads: Vec<RawThread>,
}

#[derive(Default)]
pub struct RawThread {
    name: String,
    nodes: Vec<Node>,
    times: Vec<f32>,
    lens: Vec<u32>,
    thread_times: Vec<f64>,
    refs: Vec<u32>,
}

const VARINT: u8 = 0;
const FIXED64: u8 = 1;
const BYTES: u8 = 2;
const FIXED32: u8 = 5;

struct Reader<'a> {
    buf: &'a [u8],
}

impl<'a> Reader<'a> {
    fn varint(&mut self) -> Result<u64> {
        let mut value = 0u64;
        for (i, b) in self.buf.iter().take(10).enumerate() {
            value |= u64::from(b & 0x7f) << (7 * i);
            if b & 0x80 == 0 {
                self.buf = &self.buf[i + 1..];
                return Ok(value);
            }
        }
        Err(truncated())
    }

    fn key(&mut self) -> Result<(u32, u8)> {
        let key = self.varint()?;
        let field = u32::try_from(key >> 3).map_err(|_| truncated())?;
        if field == 0 {
            bail!("invalid field number");
        }
        Ok((field, (key & 7) as u8))
    }

    fn take(&mut self, n: u64) -> Result<&'a [u8]> {
        if n > self.buf.len() as u64 {
            return Err(truncated());
        }
        let (head, tail) = self.buf.split_at(n as usize);
        self.buf = tail;
        Ok(head)
    }

    fn bytes(&mut self) -> Result<&'a [u8]> {
        let len = self.varint()?;
        self.take(len)
    }

    fn string(&mut self, wire: u8) -> Result<&'a str> {
        expect(wire, BYTES)?;
        std::str::from_utf8(self.bytes()?).map_err(|_| anyhow!("invalid UTF-8 in string field"))
    }

    fn int32(&mut self, wire: u8) -> Result<i32> {
        expect(wire, VARINT)?;
        Ok(self.varint()? as i32)
    }

    fn skip(&mut self, wire: u8) -> Result<()> {
        match wire {
            VARINT => {
                self.varint()?;
            }
            FIXED64 => {
                self.take(8)?;
            }
            BYTES => {
                self.bytes()?;
            }
            FIXED32 => {
                self.take(4)?;
            }
            _ => bail!("unsupported wire type {wire}"),
        }
        Ok(())
    }

    fn doubles(&mut self, wire: u8, mut push: impl FnMut(f64)) -> Result<()> {
        let data = match wire {
            FIXED64 => self.take(8)?,
            BYTES => self.bytes()?,
            _ => bail!("invalid wire type for a double field"),
        };
        let (values, rest) = data.as_chunks::<8>();
        if !rest.is_empty() {
            return Err(truncated());
        }
        for v in values {
            push(f64::from_le_bytes(*v));
        }
        Ok(())
    }

    fn refs(&mut self, wire: u8, out: &mut Vec<u32>) -> Result<()> {
        let mut push = |v: u64| {
            if let Ok(r) = u32::try_from(v as i32) {
                out.push(r);
            }
        };
        match wire {
            VARINT => push(self.varint()?),
            BYTES => {
                let mut packed = Reader { buf: self.bytes()? };
                while !packed.buf.is_empty() {
                    push(packed.varint()?);
                }
            }
            _ => bail!("invalid wire type for a repeated int32 field"),
        }
        Ok(())
    }
}

fn truncated() -> anyhow::Error {
    anyhow!("truncated or malformed protobuf data")
}

fn expect(wire: u8, wanted: u8) -> Result<()> {
    if wire != wanted {
        bail!("invalid wire type {wire}, expected {wanted}");
    }
    Ok(())
}

pub fn decode(bytes: &[u8]) -> Result<Sampler> {
    let mut reader = Reader { buf: bytes };
    let mut rest: Vec<u8> = Vec::new();
    let mut table = FrameTable::default();
    let mut threads = Vec::new();
    while !reader.buf.is_empty() {
        let field_start = reader.buf;
        let (field, wire) = reader.key()?;
        if field == 2 {
            expect(wire, BYTES)?;
            threads.push(decode_thread(reader.bytes()?, &mut table)?);
        } else {
            reader.skip(wire)?;
            rest.extend_from_slice(&field_start[..field_start.len() - reader.buf.len()]);
        }
    }
    Ok(Sampler {
        data: SamplerData::decode(&*rest)?,
        threads,
    })
}

fn count_nodes(bytes: &[u8]) -> Result<usize> {
    let mut reader = Reader { buf: bytes };
    let mut count = 0;
    while !reader.buf.is_empty() {
        let (field, wire) = reader.key()?;
        count += usize::from(field == 3);
        reader.skip(wire)?;
    }
    Ok(count)
}

fn decode_thread(bytes: &[u8], table: &mut FrameTable) -> Result<RawThread> {
    let count = count_nodes(bytes)?;
    let mut thread = RawThread {
        nodes: Vec::with_capacity(count),
        lens: Vec::with_capacity(count),
        ..Default::default()
    };
    let mut reader = Reader { buf: bytes };
    while !reader.buf.is_empty() {
        let (field, wire) = reader.key()?;
        match field {
            1 => thread.name = reader.string(wire)?.to_string(),
            3 => {
                expect(wire, BYTES)?;
                decode_node(reader.bytes()?, table, &mut thread)?;
                if thread.nodes.len() == 1 {
                    thread.times.reserve(thread.times.len() * (count - 1));
                }
            }
            4 => reader.doubles(wire, |v| thread.thread_times.push(v))?,
            5 => reader.refs(wire, &mut thread.refs)?,
            _ => reader.skip(wire)?,
        }
    }
    Ok(thread)
}

fn decode_node(bytes: &[u8], table: &mut FrameTable, thread: &mut RawThread) -> Result<()> {
    let mut reader = Reader { buf: bytes };
    let (mut class, mut method, mut desc, mut line) = ("", "", "", 0);
    let mut children = Vec::new();
    let mut total = 0.0f64;
    let before = thread.times.len();
    while !reader.buf.is_empty() {
        let (field, wire) = reader.key()?;
        match field {
            3 => class = reader.string(wire)?,
            4 => method = reader.string(wire)?,
            5 => {
                reader.int32(wire)?;
            }
            6 => line = reader.int32(wire)?,
            7 => desc = reader.string(wire)?,
            8 => reader.doubles(wire, |v| {
                total += v;
                thread.times.push(v as f32);
            })?,
            9 => reader.refs(wire, &mut children)?,
            _ => reader.skip(wire)?,
        }
    }
    let mut node = table.node(class, method, desc, line);
    node.children = children;
    node.total = total;
    thread.nodes.push(node);
    thread.lens.push((thread.times.len() - before) as u32);
    Ok(())
}

impl From<SamplerData> for Sampler {
    fn from(mut data: SamplerData) -> Sampler {
        let mut table = FrameTable::default();
        let threads = std::mem::take(&mut data.threads)
            .into_iter()
            .map(|t| {
                let mut raw = RawThread {
                    name: t.name,
                    nodes: Vec::with_capacity(t.children.len()),
                    lens: Vec::with_capacity(t.children.len()),
                    thread_times: t.times,
                    refs: positive(&t.children_refs),
                    ..Default::default()
                };
                for c in t.children {
                    let mut node =
                        table.node(&c.class_name, &c.method_name, &c.method_desc, c.line_number);
                    node.children = positive(&c.children_refs);
                    node.total = c.times.iter().sum();
                    raw.lens.push(c.times.len() as u32);
                    raw.times.extend(c.times.iter().map(|v| *v as f32));
                    raw.nodes.push(node);
                }
                raw
            })
            .collect();
        Sampler { data, threads }
    }
}

fn positive(refs: &[i32]) -> Vec<u32> {
    refs.iter().filter_map(|r| u32::try_from(*r).ok()).collect()
}

impl RawThread {
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub(crate) fn build(self, expected_windows: usize) -> Thread {
        let RawThread {
            name,
            mut nodes,
            times,
            lens,
            thread_times,
            mut refs,
        } = self;
        let windows = if thread_times.is_empty() {
            expected_windows.max(1)
        } else {
            thread_times.len()
        };
        let count = nodes.len();
        let node_times = if lens.iter().all(|l| *l as usize == windows) {
            times
        } else {
            let mut out = vec![0.0f32; count * windows];
            let mut start = 0;
            for (i, len) in lens.iter().enumerate() {
                let len = *len as usize;
                let kept = len.min(windows);
                out[i * windows..i * windows + kept].copy_from_slice(&times[start..start + kept]);
                start += len;
            }
            out
        };
        let mut claimed = vec![false; count];
        refs.retain(|r| {
            claimed
                .get_mut(*r as usize)
                .is_some_and(|seen| !std::mem::replace(seen, true))
        });
        for i in 0..count {
            let mut children = std::mem::take(&mut nodes[i].children);
            children.retain(|c| {
                let k = *c as usize;
                if k >= count || k == i || claimed[k] {
                    return false;
                }
                claimed[k] = true;
                nodes[k].parent = Some(i as u32);
                true
            });
            nodes[i].children = children;
        }
        let roots = if refs.is_empty() {
            (0..count as u32)
                .filter(|i| nodes[*i as usize].parent.is_none())
                .collect()
        } else {
            refs
        };
        let mut window_totals = if thread_times.is_empty() {
            vec![0.0; windows]
        } else {
            thread_times
        };
        window_totals.resize(windows, 0.0);
        let mut total: f64 = window_totals.iter().sum();
        if total <= 0.0 {
            total = roots.iter().map(|r| nodes[*r as usize].total).sum();
            if windows == 1 {
                window_totals[0] = total;
            }
        }
        Thread {
            name,
            nodes,
            roots,
            windows,
            node_times,
            total,
            window_totals,
        }
    }
}
