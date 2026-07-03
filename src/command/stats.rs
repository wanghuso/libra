use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use clap::Args;
use serde::Serialize;

/// 统计当前目录文件扩展名分布
#[derive(Args, Debug)]
pub struct Stats {
    /// 以 JSON 格式输出
    #[arg(long)]
    json: bool,
}

impl Stats {
    pub fn run(self) -> anyhow::Result<()> {
        let current_dir = std::env::current_dir()?;
        let mut ext_counts: BTreeMap<String, usize> = BTreeMap::new();

        collect_stats(&current_dir, &mut ext_counts)?;

        if self.json {
            #[derive(Serialize)]
            struct Output {
                extension: String,
                count: usize,
            }
            let entries: Vec<Output> = ext_counts
                .into_iter()
                .map(|(ext, cnt)| Output { extension: ext, count: cnt })
                .collect();
            println!("{}", serde_json::to_string_pretty(&entries)?);
        } else {
            for (ext, cnt) in &ext_counts {
                println!("{:<20} {}", ext, cnt);
            }
        }

        Ok(())
    }
}

fn collect_stats(dir: &Path, counts: &mut BTreeMap<String, usize>) -> anyhow::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                if dir_name == ".libra" || dir_name == "target" {
                    continue;
                }
            }
            collect_stats(&path, counts)?;
        } else if path.is_file() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("no_extension")
                .to_lowercase();

            *counts.entry(ext).or_insert(0) += 1;
        }
    }

    Ok(())
}