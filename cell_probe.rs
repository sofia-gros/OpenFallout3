//! P12-11 probe: size histograms + samples for the six residual CELL
//! subrecords (XEZN/XCET/XOWN/XCMT/XRNK/IMPF) across the real ESMs.
//! Usage: cell_probe <esm> [esm...]
use fo3_esm::reader::{EsmEntry, EsmReader};
use std::collections::BTreeMap;
use std::env;

const TARGETS: [&str; 6] = ["XEZN", "XCET", "XOWN", "XCMT", "XRNK", "IMPF"];

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    // sizes[sig][size] = count
    let mut sizes: BTreeMap<String, BTreeMap<usize, u64>> = BTreeMap::new();
    let mut samples: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut total_cells: u64 = 0;
    for path in &args {
        let mut reader = EsmReader::open(path).expect("open esm");
        loop {
            match reader.read_next_entry() {
                Ok(Some(EsmEntry::Record(header, subs))) => {
                    if header.type_id.as_str() != "CELL" {
                        continue;
                    }
                    total_cells += 1;
                    for s in &subs {
                        let name = s.type_id.as_str().to_string();
                        if !TARGETS.contains(&name.as_str()) {
                            continue;
                        }
                        *sizes
                            .entry(name.clone())
                            .or_default()
                            .entry(s.data.len())
                            .or_default() += 1;
                        let v = samples.entry(name.clone()).or_default();
                        if v.len() < 4 {
                            let hex: Vec<String> =
                                s.data.iter().take(32).map(|b| format!("{b:02X}")).collect();
                            let u32v = if s.data.len() == 4 {
                                format!(
                                    " u32=0x{:08X}",
                                    u32::from_le_bytes([s.data[0], s.data[1], s.data[2], s.data[3]])
                                )
                            } else {
                                String::new()
                            };
                            v.push(format!(
                                "cell {:08X} len {}{} [{}]",
                                header.form_id.0,
                                s.data.len(),
                                u32v,
                                hex.join(" ")
                            ));
                        }
                    }
                }
                Ok(Some(EsmEntry::Group(_))) => {}
                Ok(None) => break,
                Err(e) => {
                    eprintln!("walk error in {path}: {e}");
                    std::process::exit(2);
                }
            }
        }
    }
    println!("CELL records walked: {total_cells}");
    for sig in TARGETS {
        let total: u64 = sizes.get(sig).map(|m| m.values().sum()).unwrap_or(0);
        println!("{sig}: total {total} sizes {:?}", sizes.get(sig));
        if let Some(v) = samples.get(sig) {
            for s in v {
                println!("  sample {s}");
            }
        }
    }
}
