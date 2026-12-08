//! Prints, for each bitcode module in the files given (bare bitcode or a
//! metallib), its functions and a count of each instruction kind, to check
//! the reader against `llvm-dis`.
fn main() {
    for file in std::env::args().skip(1) {
        let bytes = std::fs::read(&file).unwrap();
        let mut modules = cerise_air::metallib::modules(&bytes);
        if modules.is_empty() {
            modules.push(&bytes);
        }
        for (index, module) in modules.into_iter().enumerate() {
            let path = format!("{file}#{index}");
            dump(&path, module);
        }
    }
}

fn dump(path: &str, bytes: &[u8]) {
    match cerise_air::bitcode::read(bytes) {
        Err(e) => println!("{path}: ERROR {e}"),
        Ok(m) => {
            let mut counts = std::collections::BTreeMap::new();
            for f in &m.functions {
                if let Some(b) = &f.body {
                    for i in &b.insts {
                        let name = format!("{:?}", i.inst);
                        let name = name.split([' ', '(', '{']).next().unwrap().to_string();
                        *counts.entry(name).or_insert(0) += 1;
                    }
                }
            }
            let defined = m.functions.iter().filter(|f| f.body.is_some()).count();
            println!(
                "{path}: {} {} fns {defined} defined {counts:?}",
                m.source_filename,
                m.functions.len()
            );
        }
    }
}
