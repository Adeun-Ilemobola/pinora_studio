//! Portable integration tests for the supervised `--studio-worker` job runner.
//! Uses Cargo's `CARGO_BIN_EXE_pinora_studio` rather than a hardcoded build path.

#![cfg(windows)]

use pinora_studio_lib::{
    config::display_path,
    models::{JobRequest, Operation},
    services::jobs::{Jobs, WorkerRequest, LOG_LIMIT},
    store::Store,
};
use std::{
    fs,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("pinora-studio-int-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn store(&self) -> Store {
        Store::new(self.0.join("studio.json"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn runner(s: &Scratch) -> (Arc<Jobs>, Arc<Store>) {
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_pinora_studio"));
    assert!(exe.is_file(), "Compiled pinora_studio worker missing");
    (Arc::new(Jobs::with_worker_path(exe)), Arc::new(s.store()))
}

fn run_script(s: &Scratch, jobs: &Arc<Jobs>, store: Arc<Store>, script: &str) -> Operation {
    let file = s.0.join(format!("fake-{}.ps1", uuid::Uuid::new_v4()));
    fs::write(&file, script).unwrap();
    let worker = WorkerRequest {
        executable: PathBuf::from("C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe"),
        args: vec![
            "-NoProfile".into(),
            "-ExecutionPolicy".into(),
            "Bypass".into(),
            "-File".into(),
            display_path(&file),
        ],
        cwd: s.0.clone(),
    };
    jobs.start(
        worker,
        JobRequest {
            action: "test".into(),
            project_key: None,
            name: None,
            parent: None,
            template: None,
            reference: None,
        },
        None,
        store,
    )
    .unwrap()
}

fn wait(jobs: &Jobs, id: &str) -> Operation {
    let start = Instant::now();
    while jobs.busy() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "Operation did not finish"
        );
        std::thread::sleep(Duration::from_millis(30));
    }
    jobs.snapshot()
        .unwrap()
        .into_iter()
        .find(|o| o.id == id)
        .unwrap()
}

#[test]
fn process_drains_large_stderr_and_bounds_logs_exit_beats_finished() {
    let s = Scratch::new();
    let (jobs, store) = runner(&s);
    let op = run_script(
        &s,
        &jobs,
        store.clone(),
        r#"
[Console]::Out.WriteLine('{"task":"test","stage":"Started","message":"prepare","detail":null,"step":0,"total":0}')
[Console]::Out.WriteLine('malformed {json')
for ($i=0;$i -lt 1100;$i++) { [Console]::Error.WriteLine(('diagnostic-'+$i+' '+('x'*500))) }
[Console]::Out.WriteLine('{"task":"test","stage":"Finished","message":"seems done","detail":null,"step":2,"total":2}')
[Console]::Error.WriteLine('late stderr')
exit 7
"#,
    );
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "failed");
    assert_eq!(result.exit_code, Some(7));
    assert_eq!(result.logs.len(), LOG_LIMIT);
    assert!(result.dropped > 0);
    assert!(result.logs.iter().any(|l| l.text == "late stderr"));
    assert_eq!(result.progress.unwrap().stage, "Finished");

    let persisted = store.read().unwrap();
    assert_eq!(persisted.history[0].status, "failed");
    assert!(persisted.history[0].logs.is_empty());
}

#[test]
fn process_without_terminal_event_succeeds_only_on_exit_and_spawn_failure_fails() {
    let s = Scratch::new();
    let (jobs, store) = runner(&s);
    let op = run_script(
        &s,
        &jobs,
        store.clone(),
        "[Console]::Out.WriteLine('raw output'); exit 0",
    );
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "succeeded");
    assert!(result.progress.is_none());

    let worker = WorkerRequest {
        executable: s.0.join("missing.exe"),
        args: vec![],
        cwd: s.0.clone(),
    };
    let op = jobs
        .start(
            worker,
            JobRequest {
                action: "test".into(),
                project_key: None,
                name: None,
                parent: None,
                template: None,
                reference: None,
            },
            None,
            store,
        )
        .unwrap();
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "failed");
    assert!(result
        .logs
        .iter()
        .any(|l| l.text.contains("Cannot start CLI")));
}

#[test]
fn cancellation_owns_descendants_and_duplicate_starts_are_rejected() {
    let s = Scratch::new();
    let (jobs, store) = runner(&s);
    let marker = s.0.join("descendant-started.txt");
    let script = format!(
        r#"Start-Process -FilePath 'C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe' -ArgumentList '-NoProfile','-Command',"[IO.File]::WriteAllText('{}','started'); Start-Sleep -Seconds 60" -WindowStyle Hidden
[Console]::Out.WriteLine('waiting')
Start-Sleep -Seconds 60
"#,
        marker.display()
    );
    let op = run_script(&s, &jobs, store.clone(), &script);
    let start = Instant::now();
    while !marker.is_file() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(30));
    }

    let worker = WorkerRequest {
        executable: PathBuf::from("missing.exe"),
        args: vec![],
        cwd: s.0.clone(),
    };
    assert!(jobs
        .start(
            worker,
            JobRequest {
                action: "test".into(),
                project_key: None,
                name: None,
                parent: None,
                template: None,
                reference: None,
            },
            None,
            store.clone()
        )
        .is_err());

    let (other_instance, _) = runner(&s);
    let worker = WorkerRequest {
        executable: PathBuf::from("missing.exe"),
        args: vec![],
        cwd: s.0.clone(),
    };
    assert!(other_instance
        .start(
            worker,
            JobRequest {
                action: "test".into(),
                project_key: None,
                name: None,
                parent: None,
                template: None,
                reference: None,
            },
            None,
            store
        )
        .is_err());

    let stopping = jobs.stop(&op.id).unwrap();
    assert_eq!(stopping.status, "stopping");
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "cancelled");
}
