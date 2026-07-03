use std::fs;
use assert_cmd::Command;
use tempfile::tempdir;

#[test]
fn test_stats_counts_extensions_in_workdir() {
    let temp = tempdir().unwrap();
    let p = temp.path();

    // 创建测试文件结构
    fs::write(p.join("a.txt"), "hello").unwrap();
    fs::write(p.join("b.txt"), "world").unwrap();
    fs::write(p.join("README"), "readme").unwrap();           // 无扩展名
    let sub = p.join("subdir");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("c.rs"), "fn main() {}").unwrap();
    // 需要忽略的目录
    let libra_dir = p.join(".libra");
    fs::create_dir(&libra_dir).unwrap();
    fs::write(libra_dir.join("config"), "ignore").unwrap();
    let target_dir = p.join("target");
    fs::create_dir(&target_dir).unwrap();
    fs::write(target_dir.join("debug.log"), "ignore").unwrap();

    let mut cmd = Command::cargo_bin("libra").unwrap();
    cmd.current_dir(p);
    cmd.arg("stats");
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    // 验证预期输出
    assert!(stdout.contains("txt") && stdout.contains("2"));
    assert!(stdout.contains("rs") && stdout.contains("1"));
    assert!(stdout.contains("no_extension"));
    // 确保忽略的目录没有出现
    assert!(!stdout.contains("config"));
    assert!(!stdout.contains("debug.log"));
}

#[test]
fn test_stats_json_output() {
    let temp = tempdir().unwrap();
    let p = temp.path();

    fs::write(p.join("x.rs"), "").unwrap();
    fs::write(p.join("y.md"), "").unwrap();
    fs::write(p.join("README"), "").unwrap();

    let mut cmd = Command::cargo_bin("libra").unwrap();
    cmd.current_dir(p);
    cmd.arg("stats").arg("--json");
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let arr = json.as_array().unwrap();
    assert_eq!(arr.len(), 3);
    assert!(arr.iter().any(|v| v["extension"] == "rs" && v["count"] == 1));
    assert!(arr.iter().any(|v| v["extension"] == "md" && v["count"] == 1));
    assert!(arr.iter().any(|v| v["extension"] == "no_extension" && v["count"] == 1));
}