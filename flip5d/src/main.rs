//! The small programs that always run in the background. One file; the name it is started with says which one it is:
//! flip5-usage (data of the hotspot), flip5-history (temperature, power, life of the battery), flip5-power (battery saver).
mod history; mod power; mod usage; mod util;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let me = a[0].rsplit('/').next().unwrap_or("").trim_start_matches("flip5-").to_string();
    let (me, rest) = if me.starts_with("flip5d") { (a.get(1).cloned().unwrap_or_default(), a[2.min(a.len())..].to_vec()) } else { (me, a[1..].to_vec()) };
    let r: Vec<&str> = rest.iter().map(|q| q.as_str()).collect();
    match me.trim_end_matches(".new") { "usage" => usage::main(&r), "history" => history::main(&r), "power" => power::main(&r), _ => { eprintln!("flip5d usage | history | power"); std::process::exit(2) } }
}
