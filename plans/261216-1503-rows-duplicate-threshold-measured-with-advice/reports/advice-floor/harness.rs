use fgos_agent_context_engine::store::{nearest_rows,EmbedderChoice,RowFile,StoreHome};
fn main(){let a:Vec<String>=std::env::args().collect();let s=&a[1];
let rows:Vec<RowFile>=std::fs::read_to_string(format!("{s}/manifest.tsv")).unwrap().lines().map(|l|{let f:Vec<&str>=l.split('\t').collect();RowFile{id:f[0].into(),path:format!("plans/backlog/{}",f[1]),text:std::fs::read(format!("{s}/corpus/{}",f[1])).unwrap()}}).collect();
let home=StoreHome{project_root:format!("{s}/proj").into(),model_dir:a[2].clone().into(),embedder:EmbedderChoice::Model};
let skip=std::fs::read_to_string(format!("{s}/done.txt")).unwrap();for (i,r) in rows.iter().enumerate(){if skip.lines().any(|l|l==r.id){continue}let o:Vec<RowFile>=rows.iter().filter(|x|x.id!=r.id).cloned().collect();
match nearest_rows(&home,&r.path,&r.text,&o){Ok(m)=>for h in m.hits{println!("{}\t{}\t{:.4}",r.id,h.id,h.score)},Err(e)=>eprintln!("ERR {} {}",r.id,e.0)}
if i%50==0{eprintln!("{i}")}}}
