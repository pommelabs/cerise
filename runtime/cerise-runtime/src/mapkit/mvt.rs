//! Mapbox Vector Tiles: the protocol buffer format map tiles come in.
//!
//! A tile is a list of layers (water, roads, places and so on), each a list
//! of features with a geometry in tile units (0 to the layer's extent,
//! usually 4096, y down) and tags that index the layer's keys and values.
//!
//! Sources: the Mapbox Vector Tile specification, version 2.1
//! (github.com/mapbox/vector-tile-spec, CC BY 3.0), and the protocol
//! buffer wire format (protobuf.dev/programming-guides/encoding).

/// A decoded tile.
#[derive(Debug, Default)]
pub struct Tile {
    pub layers: Vec<Layer>,
}

#[derive(Debug, Default)]
pub struct Layer {
    pub name: String,
    pub extent: u32,
    pub keys: Vec<String>,
    pub values: Vec<Value>,
    pub features: Vec<Feature>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Number(f64),
    Bool(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeomType {
    Unknown,
    Point,
    LineString,
    Polygon,
}

#[derive(Debug, Default)]
pub struct Feature {
    pub tags: Vec<u32>,
    pub kind: Option<GeomType>,
    /// Rings or lines (or, for points, one point per entry), in tile units.
    pub geometry: Vec<Vec<(f32, f32)>>,
}

impl Layer {
    /// A feature's value for `key`.
    pub fn get<'a>(&'a self, f: &Feature, key: &str) -> Option<&'a Value> {
        f.tags.as_chunks::<2>().0.iter().find_map(|&[k, v]| {
            (self.keys.get(k as usize)?.as_str() == key)
                .then(|| self.values.get(v as usize))
                .flatten()
        })
    }

    pub fn str<'a>(&'a self, f: &Feature, key: &str) -> Option<&'a str> {
        match self.get(f, key)? {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn num(&self, f: &Feature, key: &str) -> Option<f64> {
        match self.get(f, key)? {
            Value::Number(n) => Some(*n),
            Value::Bool(b) => Some(*b as u8 as f64),
            Value::String(_) => None,
        }
    }
}

impl Feature {
    pub fn kind(&self) -> GeomType {
        self.kind.unwrap_or(GeomType::Unknown)
    }
}

/// Reads protocol buffer fields.
struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

enum Field<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Self {
        Reader { b, at: 0 }
    }

    fn varint(&mut self) -> Option<u64> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let byte = *self.b.get(self.at)?;
            self.at += 1;
            v |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let s = self.b.get(self.at..end)?;
        self.at = end;
        Some(s)
    }

    /// The next field number and value, or `None` at the end (or on
    /// malformed input, which ends the message).
    fn field(&mut self) -> Option<(u64, Field<'a>)> {
        if self.at >= self.b.len() {
            return None;
        }
        let key = self.varint()?;
        let v = match key & 7 {
            0 => Field::Varint(self.varint()?),
            1 => Field::Fixed64(u64::from_le_bytes(self.take(8)?.try_into().ok()?)),
            2 => {
                let n = self.varint()? as usize;
                Field::Bytes(self.take(n)?)
            }
            5 => Field::Fixed32(u32::from_le_bytes(self.take(4)?.try_into().ok()?)),
            _ => return None,
        };
        Some((key >> 3, v))
    }
}

fn packed(b: &[u8]) -> Vec<u32> {
    let mut r = Reader::new(b);
    let mut out = Vec::new();
    while r.at < b.len() {
        match r.varint() {
            Some(v) => out.push(v as u32),
            None => break,
        }
    }
    out
}

fn zigzag(v: u32) -> i32 {
    ((v >> 1) as i32) ^ -((v & 1) as i32)
}

fn decode_value(b: &[u8]) -> Value {
    let mut r = Reader::new(b);
    let mut v = Value::String(String::new());
    while let Some((n, f)) = r.field() {
        v = match (n, f) {
            (1, Field::Bytes(s)) => Value::String(String::from_utf8_lossy(s).into_owned()),
            (2, Field::Fixed32(x)) => Value::Number(f32::from_bits(x) as f64),
            (3, Field::Fixed64(x)) => Value::Number(f64::from_bits(x)),
            (4, Field::Varint(x)) => Value::Number(x as i64 as f64),
            (5, Field::Varint(x)) => Value::Number(x as f64),
            (6, Field::Varint(x)) => Value::Number(((x >> 1) as i64 ^ -((x & 1) as i64)) as f64),
            (7, Field::Varint(x)) => Value::Bool(x != 0),
            _ => continue,
        };
    }
    v
}

/// Runs a feature's geometry commands into rings, lines or points.
fn decode_geometry(cmds: &[u32]) -> Vec<Vec<(f32, f32)>> {
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    let (mut x, mut y) = (0i32, 0i32);
    let mut i = 0;
    while i < cmds.len() {
        let (id, count) = (cmds[i] & 7, (cmds[i] >> 3) as usize);
        i += 1;
        match id {
            // MoveTo starts a new part for each point.
            1 => {
                for _ in 0..count {
                    let (Some(&dx), Some(&dy)) = (cmds.get(i), cmds.get(i + 1)) else {
                        return out;
                    };
                    i += 2;
                    x += zigzag(dx);
                    y += zigzag(dy);
                    out.push(vec![(x as f32, y as f32)]);
                }
            }
            2 => {
                for _ in 0..count {
                    let (Some(&dx), Some(&dy)) = (cmds.get(i), cmds.get(i + 1)) else {
                        return out;
                    };
                    i += 2;
                    x += zigzag(dx);
                    y += zigzag(dy);
                    if let Some(part) = out.last_mut() {
                        part.push((x as f32, y as f32));
                    }
                }
            }
            // ClosePath: rings are closed by the fill; nothing to add.
            7 => {}
            _ => return out,
        }
    }
    out
}

fn decode_feature(b: &[u8]) -> Feature {
    let mut r = Reader::new(b);
    let mut f = Feature::default();
    while let Some((n, v)) = r.field() {
        match (n, v) {
            (2, Field::Bytes(s)) => f.tags = packed(s),
            (3, Field::Varint(t)) => {
                f.kind = Some(match t {
                    1 => GeomType::Point,
                    2 => GeomType::LineString,
                    3 => GeomType::Polygon,
                    _ => GeomType::Unknown,
                })
            }
            (4, Field::Bytes(s)) => f.geometry = decode_geometry(&packed(s)),
            _ => {}
        }
    }
    f
}

fn decode_layer(b: &[u8], wanted: &dyn Fn(&str) -> bool) -> Option<Layer> {
    let mut r = Reader::new(b);
    let mut l = Layer {
        extent: 4096,
        ..Layer::default()
    };
    let mut features = Vec::new();
    while let Some((n, v)) = r.field() {
        match (n, v) {
            (1, Field::Bytes(s)) => {
                l.name = String::from_utf8_lossy(s).into_owned();
                if !wanted(&l.name) {
                    return None;
                }
            }
            (2, Field::Bytes(s)) => features.push(s),
            (3, Field::Bytes(s)) => l.keys.push(String::from_utf8_lossy(s).into_owned()),
            (4, Field::Bytes(s)) => l.values.push(decode_value(s)),
            (5, Field::Varint(e)) => l.extent = (e as u32).max(1),
            _ => {}
        }
    }
    l.features = features.into_iter().map(decode_feature).collect();
    Some(l)
}

/// Decodes a tile, gzipped or not, keeping only the layers `wanted`
/// accepts.
pub fn decode(bytes: &[u8], wanted: &dyn Fn(&str) -> bool) -> Tile {
    let unzipped;
    let bytes = if bytes.starts_with(&[0x1f, 0x8b]) {
        use std::io::Read;
        let mut out = Vec::new();
        if flate2::read::GzDecoder::new(bytes)
            .read_to_end(&mut out)
            .is_err()
        {
            return Tile::default();
        }
        unzipped = out;
        &unzipped[..]
    } else {
        bytes
    };
    let mut r = Reader::new(bytes);
    let mut t = Tile::default();
    while let Some((n, v)) = r.field() {
        if let (3, Field::Bytes(s)) = (n, v) {
            if let Some(l) = decode_layer(s, wanted) {
                t.layers.push(l);
            }
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(mut v: u64, out: &mut Vec<u8>) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                out.push(b);
                return;
            }
            out.push(b | 0x80);
        }
    }

    fn bytes_field(n: u64, b: &[u8], out: &mut Vec<u8>) {
        varint(n << 3 | 2, out);
        varint(b.len() as u64, out);
        out.extend_from_slice(b);
    }

    fn packed_field(n: u64, vals: &[u32], out: &mut Vec<u8>) {
        let mut p = Vec::new();
        for &v in vals {
            varint(v as u64, &mut p);
        }
        bytes_field(n, &p, out);
    }

    #[test]
    fn decodes_the_spec_example_polygon() {
        // The specification's polygon example: MoveTo(3,6) LineTo(8,12)
        // (20,34) ClosePath.
        let mut feature = Vec::new();
        packed_field(2, &[0, 0], &mut feature);
        varint(3 << 3, &mut feature);
        varint(3, &mut feature);
        packed_field(4, &[9, 6, 12, 18, 10, 12, 24, 44, 15], &mut feature);
        let mut value = Vec::new();
        bytes_field(1, b"ocean", &mut value);
        let mut layer = Vec::new();
        bytes_field(1, b"water", &mut layer);
        bytes_field(2, &feature, &mut layer);
        bytes_field(3, b"class", &mut layer);
        bytes_field(4, &value, &mut layer);
        let mut tile = Vec::new();
        bytes_field(3, &layer, &mut tile);
        let t = decode(&tile, &|_| true);
        assert_eq!(t.layers.len(), 1);
        let l = &t.layers[0];
        assert_eq!(l.name, "water");
        assert_eq!(l.extent, 4096);
        let f = &l.features[0];
        assert_eq!(f.kind(), GeomType::Polygon);
        assert_eq!(
            f.geometry,
            vec![vec![(3.0, 6.0), (8.0, 12.0), (20.0, 34.0)]]
        );
        assert_eq!(l.str(f, "class"), Some("ocean"));
        assert!(decode(&tile, &|n| n != "water").layers.is_empty());
    }
}
