// Step 3 of phase 03: ask every open row against every other row (open, closed and plans) through nearest_rows,
// the function the door calls. Args: <scratch> <model folder>. Prints "asked<TAB>hit<TAB>score" for every hit.
use fgos_agent_context_engine::store::{nearest_rows, EmbedderChoice, RowFile, StoreHome};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s = &a[1];
    let mut kind = std::collections::HashMap::new();
    let rows: Vec<RowFile> = std::fs::read_to_string(format!("{s}/manifest.tsv")).unwrap().lines().map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        kind.insert(f[0].to_string(), f[2].to_string());
        RowFile { id: f[0].into(), path: format!("plans/backlog/{}", f[1]), text: std::fs::read(format!("{s}/corpus/{}", f[1])).unwrap() }
    }).collect();
    let home = StoreHome { project_root: format!("{s}/proj").into(), model_dir: a[2].clone().into(), embedder: EmbedderChoice::Model };
    let skip = std::fs::read_to_string(format!("{s}/done.txt")).unwrap_or_default();
    for (i, r) in rows.iter().enumerate() {
        if kind[&r.id] != "open" || skip.lines().any(|l| l == r.id) { continue; }
        let o: Vec<RowFile> = rows.iter().filter(|x| x.id != r.id).cloned().collect();
        match nearest_rows(&home, &r.path, &r.text, &o) {
            Ok(m) => { for h in m.hits { println!("{}\t{}\t{:.4}", r.id, h.id, h.score) } println!("{}\t\t", r.id); }
            Err(e) => eprintln!("ERR {} {}", r.id, e.0),
        }
        if i % 25 == 0 { eprintln!("{i}"); }
    }
}
