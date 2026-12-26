//! Exercises the actual worker from an extracted package against a loopback
//! fixture. Runs only with an explicit binary path supplied by release CI.
use std::process::{Command, Stdio};
use std::time::Duration;
use testkit::sim::miner_api::{MinerApiSim, MinerPendingStuff};

#[test]
#[ignore = "release stage only, uses the extracted worker"]
fn packaged_worker_submits_to_loopback() {
    let exe = std::path::PathBuf::from(std::env::var_os("HACASH_TEST_WORKER").expect("worker"))
        .canonicalize()
        .expect("extracted worker binary");
    let folder = std::env::temp_dir().join(format!("hacash worker test {}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let mut pending = MinerPendingStuff::easy_for_test(800_000);
    pending.block_intro.meta.difficulty = 0xfffffffeu32.into();
    assert_eq!(x16rs::block_hash_repeat(pending.height), 16);
    let sim = MinerApiSim::start(pending);
    assert!(sim.rpcaddr().starts_with("127.0.0.1:"));
    let config = folder.join("poworker.config.ini");
    std::fs::write(
        &config,
        format!(
            "connect = {}\nsupervene = 1\nnonce_max = 2048\n[efficiency]\ndynamic_supervene = false\n[gpu]\nuse_opencl = false\nuse_cuda = false\n",
            sim.rpcaddr()
        ),
    )
    .unwrap();
    let mut child = Command::new(exe)
        .arg(&config)
        .current_dir(&folder)
        .env("NO_PROXY", "127.0.0.1")
        .env("no_proxy", "127.0.0.1")
        .env_remove("HACASH_REPEAT16_BENCH_SECONDS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .expect("worker starts without GPU libraries");
    let received = sim.wait_for_submit(1, Duration::from_secs(12));
    let _ = child.kill();
    let status = child.wait().unwrap();
    let submission = sim.last_submit();
    drop(sim);
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(
        received,
        "worker never submitted a simulated result, {status}"
    );
    assert_eq!(submission.get("height").map(String::as_str), Some("800000"));
}
