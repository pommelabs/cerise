//! Translates every shader function in a metallib and reports which
//! translate and validate. With `--print NAME`, prints that one's WGSL.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bytes = std::fs::read(&args[0]).unwrap();
    let lib = cerise_air::Library::parse(&bytes).unwrap();
    let print = args
        .iter()
        .position(|a| a == "--print")
        .map(|i| args[i + 1].clone());
    let (mut ok, mut bad) = (0, 0);
    for (name, stage) in lib.functions() {
        if print.as_ref().is_some_and(|p| *p != name) {
            continue;
        }
        match lib
            .translate(&name, &Default::default())
            .and_then(|s| s.wgsl())
        {
            Ok(w) => {
                ok += 1;
                if print.is_some() {
                    println!("{w}");
                }
            }
            Err(e) => {
                bad += 1;
                println!("{name} ({stage:?}): {e}");
            }
        }
    }
    println!("ok={ok} failed={bad}");
}
