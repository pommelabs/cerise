//! Runs one fragment function on the CPU for one pixel, with buffers full
//! of 0.5 and `int` fields 2, and prints the result.
use cerise_air::air::Arg;
use cerise_air::interp::{Level, Machine, Textures, Val};
use std::collections::HashMap;
struct T;
impl Textures for T {
    fn sample(&self, _: u32, _: u32, _: [f32; 2], _: Level) -> [f32; 4] {
        [0.5; 4]
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let lib = cerise_air::Library::parse(&std::fs::read(&a[0]).unwrap()).unwrap();
    let (m, e) = lib.entry(&a[1]).unwrap();
    let mut buffers = HashMap::new();
    for arg in &e.args {
        if let Arg::Buffer { slot, fields, .. } = arg {
            let mut b: Vec<u8> = (0..64).flat_map(|_| 0.5f32.to_le_bytes()).collect();
            for f in fields {
                if f.ty == "int" {
                    b[f.offset as usize..f.offset as usize + 4]
                        .copy_from_slice(&2u32.to_le_bytes());
                }
            }
            buffers.insert(*slot, b);
        }
    }
    let mut inputs = HashMap::new();
    for (i, arg) in e.args.iter().enumerate() {
        if matches!(arg, Arg::Varying { .. } | Arg::Position) {
            inputs.insert(i, Val::Agg(vec![Val::F(0.3); 4]));
        }
    }
    let c = HashMap::new();
    let mut machine = Machine::new(m, &c, &T);
    let r = machine.run_entry(&e, &inputs, &buffers);
    println!("{:?}", r);
    // Then how long each run takes, run many times.
    let n = 20_000;
    let t = std::time::Instant::now();
    for _ in 0..n {
        let _ = machine.run(&e, &inputs);
    }
    println!("{:?} per run", t.elapsed() / n);
}
