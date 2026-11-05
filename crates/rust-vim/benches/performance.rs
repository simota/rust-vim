use criterion::{Criterion, criterion_group, criterion_main};
use std::{path::Path, process::Command, time::Duration};

fn performance(criterion: &mut Criterion) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let binary = Path::new(env!("CARGO_BIN_EXE_rust-vim"));
    let mut metrics = vec![("startup".to_owned(), Vec::new())];
    for profile in ["ascii-lines", "unicode-lines", "long-line"] {
        metrics.push((format!("open/{profile}"), vec!["--profile", profile]));
        for location in ["start", "end"] {
            metrics.push((
                format!("input/{profile}/{location}"),
                vec!["--profile", profile, "--location", location],
            ));
        }
    }
    let mut group = criterion.benchmark_group("pty");
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    for (name, arguments) in metrics {
        group.bench_function(&name, |bench| {
            bench.iter_custom(|iterations| {
                let output = Command::new("python3")
                    .current_dir(&root)
                    .arg("scripts/performance.py")
                    .arg("--binary")
                    .arg(binary)
                    .arg("--mode")
                    .arg(name.split('/').next().expect("metric mode"))
                    .args(&arguments)
                    .arg("--samples")
                    .arg(iterations.to_string())
                    .output()
                    .expect("pty measurement process");
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let result: serde_json::Value =
                    serde_json::from_slice(&output.stdout).expect("measurement JSON");
                let total = result["metrics"][0]["samples_ns"]
                    .as_array()
                    .expect("individual durations")
                    .iter()
                    .map(|value| value.as_u64().expect("nanoseconds"))
                    .sum();
                Duration::from_nanos(total)
            });
        });
    }
    group.finish();
}

criterion_group!(benches, performance);
criterion_main!(benches);
