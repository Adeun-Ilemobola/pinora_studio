use crate::{
    config::{display_path, validate_project_name},
    models::*,
    services::{discovery, process_tree::ProcessTree, tools},
    store::Store,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    io::{BufRead, Read, Write},
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::Emitter;

pub const LOG_LIMIT: usize = 400;
const RUN_HISTORY_LIMIT: usize = 50;
const LIVE_RUNS_LIMIT: usize = 20;
const TREE_SETTLE_TIMEOUT: Duration = Duration::from_secs(10);

struct RunnerLease(PathBuf);

impl RunnerLease {
    fn acquire(store: &Store) -> Result<Self, String> {
        let path = store.path.with_extension("runner.lock");
        std::fs::create_dir_all(path.parent().ok_or("Runner lock has no parent")?)
            .map_err(|e| e.to_string())?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| {
                format!(
                    "Cannot acquire Studio runner {}: {e}. Another Studio may own a job. Inspect retained locks and processes before recovery.",
                    path.display()
                )
            })?;
        let guard = Self(path);
        writeln!(file, "pid={}", std::process::id()).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        Ok(guard)
    }
}

impl Drop for RunnerLease {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub struct Jobs {
    pub runs: Mutex<VecDeque<Operation>>,
    active: Mutex<Option<String>>,
    tree: Mutex<Option<Arc<ProcessTree>>>,
    stopping: AtomicBool,
    worker_path: Option<PathBuf>,
}

impl Default for Jobs {
    fn default() -> Self {
        Self {
            runs: Mutex::new(VecDeque::new()),
            active: Mutex::new(None),
            tree: Mutex::new(None),
            stopping: AtomicBool::new(false),
            worker_path: None,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct WorkerRequest {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

/// Worker subprocess entrypoint reached before Tauri initialization in the same binary.
pub fn worker_main() -> i32 {
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line).is_err() {
        return 127;
    }
    let request: WorkerRequest = match serde_json::from_str(&line) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Worker request unavailable: {e}");
            return 127;
        }
    };
    match tools::command(request.executable)
        .args(request.args)
        .current_dir(request.cwd)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status.code().unwrap_or(1),
        Err(e) => {
            eprintln!("Cannot start CLI: {e}");
            127
        }
    }
}

pub fn prepare(
    request: &JobRequest,
    settings: &Settings,
    workspace: &Workspace,
) -> Result<WorkerRequest, String> {
    let executable = tools::cli_path(settings)?;
    let (args, cwd) = if request.action == "create" {
        prepare_create(request, workspace)?
    } else {
        prepare_workflow(request, workspace)?
    };
    Ok(WorkerRequest {
        executable,
        args,
        cwd,
    })
}

fn prepare_create(
    request: &JobRequest,
    workspace: &Workspace,
) -> Result<(Vec<String>, PathBuf), String> {
    let name = request.name.as_deref().ok_or("Project name required")?;
    if let Some(error) = validate_project_name(name) {
        return Err(error.into());
    }
    if workspace.registry_error.is_some() {
        return Err(
            "Repair the registry error before creating a project. Studio has not changed it."
                .into(),
        );
    }
    let parent = std::fs::canonicalize(
        request
            .parent
            .as_deref()
            .ok_or("Select an existing parent directory")?,
    )
    .map_err(|e| format!("Cannot resolve parent: {e}"))?;
    if !parent.is_dir() {
        return Err("Parent is not a directory".into());
    }
    if parent.join(name).try_exists().map_err(|e| e.to_string())? {
        return Err(
            "Destination already exists. Open the existing folder to recover a partial creation or choose a new name."
                .into(),
        );
    }

    let mut args = vec![
        "create".into(),
        name.into(),
        "--path".into(),
        display_path(&parent),
    ];

    let template = request.template.as_deref().filter(|s| !s.is_empty());
    let reference = request.reference.as_deref().filter(|s| !s.is_empty());
    if template.is_some() && reference.is_some() {
        return Err("Local template and remote reference are mutually exclusive".into());
    }
    if let Some(template) = template {
        let source = std::fs::canonicalize(template)
            .map_err(|e| format!("Local template unavailable: {e}"))?;
        if !source.is_dir() || parent.starts_with(&source) {
            return Err("Choose a directory template and a destination outside its tree".into());
        }
        args.extend(["--template".into(), display_path(&source)]);
    }
    if let Some(reference) = reference {
        if reference.starts_with('-') || reference.len() > 200 {
            return Err("Invalid branch/tag reference".into());
        }
        args.extend(["--ref".into(), reference.into()]);
    }
    Ok((args, parent))
}

fn prepare_workflow(
    request: &JobRequest,
    workspace: &Workspace,
) -> Result<(Vec<String>, PathBuf), String> {
    if !["build", "check", "test", "dev"].contains(&request.action.as_str()) {
        return Err("Unsupported Studio workflow".into());
    }
    let project = workspace
        .projects
        .iter()
        .find(|p| Some(&p.key) == request.project_key.as_ref())
        .ok_or("Project association changed; refresh before running")?;
    if !project.workflows.contains(&request.action)
        || !["ready", "duplicate"].contains(&project.status.as_str())
    {
        return Err(format!("Workflow unavailable: {}", project.diagnostic));
    }
    // Re-read local identity at launch, independent of the displayed snapshot.
    let config = discovery::read_project_config(Path::new(&project.root))?;
    if config.id != project.id {
        return Err("Project identity changed; refresh before running".into());
    }
    Ok((vec![request.action.clone()], PathBuf::from(&project.root)))
}

impl Jobs {
    /// Creates a job runner configured with an explicit worker executable path
    /// (used by integration tests via `CARGO_BIN_EXE_pinora_studio`).
    pub fn with_worker_path(worker_path: PathBuf) -> Self {
        Self {
            worker_path: Some(worker_path),
            ..Self::default()
        }
    }

    pub fn busy(&self) -> bool {
        self.active.lock().map(|g| g.is_some()).unwrap_or(true)
    }

    pub fn snapshot(&self) -> Result<Vec<Operation>, String> {
        Ok(self
            .runs
            .lock()
            .map_err(|e| e.to_string())?
            .iter()
            .cloned()
            .collect())
    }

    pub fn list_with_history(&self, store: &Store) -> Result<Vec<Operation>, String> {
        let mut runs = store.read()?.history;
        for current in self.snapshot()? {
            runs.retain(|r| r.id != current.id);
            runs.push(current);
        }
        runs.sort_by_key(|r| std::cmp::Reverse(r.started));
        runs.truncate(RUN_HISTORY_LIMIT);
        Ok(runs)
    }

    pub fn stop(&self, id: &str) -> Result<(), String> {
        let active = self.active.lock().map_err(|e| e.to_string())?;
        if active.as_deref() != Some(id) {
            return Err("This operation is no longer active".into());
        }
        let tree = self.tree.lock().map_err(|e| e.to_string())?;
        let tree = tree
            .as_ref()
            .ok_or("Process is still starting; retry in a moment")?;
        self.stopping.store(true, Ordering::SeqCst);
        if let Err(e) = tree.terminate() {
            self.stopping.store(false, Ordering::SeqCst);
            return Err(e);
        }
        drop(active);
        self.edit(id, |op| {
            op.status = "stopping".into();
            op.message =
                "Stopping the owned process tree; waiting for all output and processes.".into();
        });
        Ok(())
    }

    fn edit(&self, id: &str, change: impl FnOnce(&mut Operation)) {
        if let Ok(mut runs) = self.runs.lock() {
            if let Some(run) = runs.iter_mut().find(|r| r.id == id) {
                change(run);
            }
        }
    }

    pub fn start(
        self: &Arc<Self>,
        worker: WorkerRequest,
        request: JobRequest,
        app: Option<tauri::AppHandle>,
        store: Arc<Store>,
    ) -> Result<Operation, String> {
        let mut active = self.active.lock().map_err(|e| e.to_string())?;
        if active.is_some() {
            return Err(
                "Another operation owns the runner. Finish or stop it before starting another workflow."
                    .into(),
            );
        }
        let lease = RunnerLease::acquire(&store)?;
        let op = Operation {
            id: uuid::Uuid::new_v4().to_string(),
            project_key: request.project_key,
            label: if request.action == "create" {
                format!("Create {}", request.name.unwrap_or_default())
            } else {
                request.action
            },
            command: format!(
                "{} {}",
                display_path(&worker.executable),
                worker.args.join(" ")
            ),
            cwd: display_path(&worker.cwd),
            status: "running".into(),
            started: now(),
            ended: None,
            exit_code: None,
            message: "Starting CLI process…".into(),
            progress: None,
            logs: vec![],
            dropped: 0,
        };

        // Durable running marker becomes interrupted on restart, never fake success.
        persist(&store, &op)?;
        *active = Some(op.id.clone());
        self.stopping.store(false, Ordering::SeqCst);
        {
            let mut runs = self.runs.lock().map_err(|e| e.to_string())?;
            runs.push_front(op.clone());
            runs.truncate(LIVE_RUNS_LIMIT);
        }

        let jobs = Arc::clone(self);
        let id = op.id.clone();
        let created_root = (worker.args.first().map(String::as_str) == Some("create"))
            .then(|| worker.cwd.join(&worker.args[1]));

        std::thread::spawn(move || {
            let outcome = jobs.execute(&id, worker, app.as_ref());
            jobs.edit(&id, |op| {
                op.ended = Some(now());
                if let Some(root) = &created_root {
                    if discovery::read_project_config(root).is_ok() {
                        op.project_key = Some(discovery::inspect_project(root, "", true).key);
                    }
                }
                apply_outcome(op, outcome);
            });
            if let Ok(mut tree) = jobs.tree.lock() {
                *tree = None;
            }
            if let Ok(runs) = jobs.runs.lock() {
                if let Some(op) = runs.iter().find(|r| r.id == id) {
                    if let Err(e) = persist(&store, op) {
                        drop(runs);
                        jobs.edit(&id, |op| {
                            op.message.push_str(&format!(" History save failed: {e}"));
                        });
                    }
                }
            }
            drop(lease);
            if let Ok(mut active) = jobs.active.lock() {
                *active = None;
            }
            if let Some(app) = app {
                let _ = app.emit("studio-operation", &id);
            }
        });

        Ok(op)
    }

    fn execute(
        &self,
        id: &str,
        request: WorkerRequest,
        app: Option<&tauri::AppHandle>,
    ) -> Result<(Option<i32>, bool, bool), String> {
        let exe = match &self.worker_path {
            Some(path) => path.clone(),
            None => std::env::current_exe().map_err(|e| e.to_string())?,
        };
        let mut child = tools::command(exe)
            .arg("--studio-worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Cannot start process worker: {e}"))?;

        let tree = match ProcessTree::attach(&child) {
            Ok(tree) => Arc::new(tree),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Cannot supervise process tree; CLI was not started: {e}"
                ));
            }
        };

        let mut input = child.stdin.take().ok_or("Worker stdin unavailable")?;
        // Keep tree unavailable to cancellation until handshake has been sent.
        let payload = serde_json::to_vec(&request).map_err(|e| e.to_string())?;
        if let Err(e) = input
            .write_all(&payload)
            .and_then(|_| input.write_all(b"\n"))
        {
            let _ = tree.terminate();
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("Cannot initialize worker: {e}"));
        }
        drop(input);
        *self.tree.lock().map_err(|e| e.to_string())? = Some(Arc::clone(&tree));

        let (tx, rx) = mpsc::sync_channel(128);
        let stdout = child.stdout.take().ok_or("Worker stdout unavailable")?;
        let stderr = child.stderr.take().ok_or("Worker stderr unavailable")?;
        let out = reader(stdout, "stdout", tx.clone());
        let err = reader(stderr, "stderr", tx.clone());
        drop(tx);

        let mut exit = None;
        let mut sequence = 0;
        let mut last_emit = Instant::now();
        let mut orphaned = false;
        let mut log_ring: VecDeque<LogLine> = VecDeque::with_capacity(LOG_LIMIT);

        loop {
            match rx.recv_timeout(Duration::from_millis(30)) {
                Ok((stream, text)) => {
                    sequence += 1;
                    let progress = if stream == "stdout" {
                        parse_progress(&text)
                    } else {
                        None
                    };
                    if log_ring.len() >= LOG_LIMIT {
                        log_ring.pop_front();
                    }
                    log_ring.push_back(LogLine {
                        sequence,
                        time: now(),
                        stream,
                        text,
                        progress: progress.clone(),
                    });
                    self.edit(id, |op| {
                        if let Some(p) = &progress {
                            op.progress = Some(p.clone());
                            op.message = p.message.clone();
                        }
                        if sequence > LOG_LIMIT as u64 {
                            op.dropped = sequence - LOG_LIMIT as u64;
                        }
                        op.logs = log_ring.iter().cloned().collect();
                    });
                    if last_emit.elapsed() >= Duration::from_millis(150) {
                        if let Some(app) = app {
                            let _ = app.emit("studio-operation", id);
                        }
                        last_emit = Instant::now();
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    if exit.is_some() {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
            if exit.is_none() {
                if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                    exit = Some(status);
                    #[cfg(windows)]
                    {
                        // Job accounting can lag root termination briefly (including
                        // console teardown). Allow it to settle before classifying
                        // remaining members as orphaned descendants.
                        let settled = Instant::now();
                        while tree.active()? > 0 && settled.elapsed() < Duration::from_millis(300) {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        if tree.active()? > 0 {
                            orphaned = !self.stopping.load(Ordering::SeqCst);
                            tree.terminate()?;
                        }
                    }
                }
            }
        }

        out.join().map_err(|_| "stdout reader failed")?;
        err.join().map_err(|_| "stderr reader failed")?;

        #[cfg(windows)]
        {
            // Wait for kernel Job Object accounting to reach zero active processes,
            // with a generous safety cap so an external handle cannot deadlock teardown.
            let teardown_start = Instant::now();
            while tree.active()? > 0 && teardown_start.elapsed() < TREE_SETTLE_TIMEOUT {
                std::thread::sleep(Duration::from_millis(10));
            }
        }

        Ok((
            exit.and_then(|s| s.code()),
            self.stopping.load(Ordering::SeqCst),
            orphaned,
        ))
    }
}

fn apply_outcome(op: &mut Operation, outcome: Result<(Option<i32>, bool, bool), String>) {
    match outcome {
        Ok((code, stopped, orphaned)) => {
            op.exit_code = code;
            op.status = if stopped {
                "cancelled"
            } else if code == Some(0) && !orphaned {
                "succeeded"
            } else {
                "failed"
            }
            .into();
            op.message = if stopped {
                "Owned process tree stopped. Inspect retained project locks/staging before retrying."
                    .into()
            } else if orphaned {
                "CLI exited leaving descendants. Studio stopped the remaining tree; inspect logs before retrying."
                    .into()
            } else if code == Some(0) {
                "Process exited successfully. Project discovery is refreshed separately.".into()
            } else {
                format!(
                    "Process exited {}. Inspect stderr and any retained destination before retrying.",
                    code.map(|c| c.to_string())
                        .unwrap_or_else(|| "without a code".into())
                )
            };
        }
        Err(error) => {
            op.status = "failed".into();
            op.message = error;
        }
    }
}

pub fn format_operation_export(op: &Operation) -> String {
    let mut text = format!(
        "{}\n{}\n{}\nStatus: {}\n{}\nEarlier lines omitted: {}\n\n",
        op.label, op.command, op.cwd, op.status, op.message, op.dropped
    );
    if op.logs.is_empty() {
        text.push_str("Raw logs are kept only for this session; this is a persisted summary.\n");
    }
    for line in &op.logs {
        text.push_str(&format!(
            "[{} {} {}] {}\n",
            line.sequence, line.time, line.stream, line.text
        ));
    }
    text
}

pub fn parse_progress(text: &str) -> Option<Progress> {
    let p: Progress = serde_json::from_str(text).ok()?;
    ["Started", "Step", "Finished", "Failed", "Complete"]
        .contains(&p.stage.as_str())
        .then_some(p)
}

fn reader(
    mut stream: impl Read + Send + 'static,
    label: &'static str,
    tx: mpsc::SyncSender<(String, String)>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut pending = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    for byte in &buf[..n] {
                        if *byte == b'\n' || pending.len() >= 4096 {
                            let text = String::from_utf8_lossy(&pending)
                                .trim_end_matches('\r')
                                .to_string();
                            pending.clear();
                            if tx.send((label.into(), text)).is_err() {
                                return;
                            }
                        }
                        if *byte != b'\n' {
                            pending.push(*byte);
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(("stderr".into(), format!("{label} capture failed: {e}")));
                    break;
                }
            }
        }
        if !pending.is_empty() {
            let _ = tx.send((label.into(), String::from_utf8_lossy(&pending).into()));
        }
    })
}

fn persist(store: &Store, operation: &Operation) -> Result<(), String> {
    let mut summary = operation.clone();
    summary.logs.clear();
    store.update(|data| {
        data.history.retain(|r| r.id != summary.id);
        data.history.insert(0, summary);
        data.history.truncate(RUN_HISTORY_LIMIT);
        Ok(())
    })
}
