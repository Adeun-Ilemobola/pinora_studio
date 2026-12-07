use crate::{
    config::display_path,
    error::{StudioError, StudioResult},
    models::*,
    project_models::ProbedCliCapabilities,
    services::{
        discovery, process_tree::ProcessTree, projects::operations::build_validated_create_args,
        tools,
    },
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
    fn acquire(store: &Store) -> StudioResult<Self> {
        let path = store.path.with_extension("runner.lock");
        let parent = path
            .parent()
            .ok_or_else(|| StudioError::invalid_path("Runner lock has no parent directory"))?;
        std::fs::create_dir_all(parent).map_err(|e| {
            StudioError::io(format!("Cannot create runner lock directory: {e}")).with_detail(e)
        })?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| {
                StudioError::busy(format!(
                    "Cannot acquire Studio runner {}: {e}. Another Studio may own a job. Inspect retained locks and processes before recovery.",
                    path.display()
                ))
                .with_detail(e)
            })?;
        let guard = Self(path);
        writeln!(file, "pid={}", std::process::id()).map_err(|e| {
            StudioError::io(format!("Cannot write runner lock: {e}")).with_detail(e)
        })?;
        file.sync_all().map_err(|e| {
            StudioError::io(format!("Cannot flush runner lock: {e}")).with_detail(e)
        })?;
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

#[derive(Debug, Serialize, Deserialize)]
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
) -> StudioResult<WorkerRequest> {
    prepare_with_capabilities(request, settings, workspace, None)
}

pub fn prepare_with_capabilities(
    request: &JobRequest,
    settings: &Settings,
    workspace: &Workspace,
    caps: Option<&ProbedCliCapabilities>,
) -> StudioResult<WorkerRequest> {
    let executable = tools::cli_path(settings)?;
    let (args, cwd) = if request.action == "create" {
        build_validated_create_args(request, workspace, settings, caps)?
    } else {
        prepare_workflow(request, workspace, caps)?
    };
    Ok(WorkerRequest {
        executable,
        args,
        cwd,
    })
}

fn prepare_workflow(
    request: &JobRequest,
    workspace: &Workspace,
    caps: Option<&ProbedCliCapabilities>,
) -> StudioResult<(Vec<String>, PathBuf)> {
    let is_workflow = ["build", "check", "test", "dev"].contains(&request.action.as_str());
    let is_inspect = ["info", "status", "doctor"].contains(&request.action.as_str());
    if !is_workflow && !is_inspect {
        return Err(StudioError::unsupported("Unsupported Studio workflow"));
    }
    let project = workspace
        .projects
        .iter()
        .find(|p| Some(&p.key) == request.project_key.as_ref())
        .ok_or_else(|| {
            StudioError::not_found("Project association changed; refresh before running")
        })?;

    if is_inspect {
        if let Some(c) = caps {
            if !c.supports_inspect_commands {
                return Err(StudioError::unsupported(format!(
                    "Installed Pinora CLI does not support `{}` inspection.",
                    request.action
                )));
            }
        }
        if project.kind != "pinora" {
            return Err(StudioError::unsupported(
                "CLI inspection commands require a valid Pinora project.",
            ));
        }
        let config = discovery::read_project_config(Path::new(&project.root))?;
        if config.id != project.id {
            return Err(StudioError::discovery(
                "Project identity changed; refresh before running",
            ));
        }
        return Ok((vec![request.action.clone()], PathBuf::from(&project.root)));
    }

    let target = request
        .target
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if let Some(t) = target {
        if !["firmware", "ui", "protocol", "all"].contains(&t) {
            return Err(StudioError::invalid_argument(format!(
                "Unsupported workflow target '{t}'"
            )));
        }
        if request.action == "dev" && t != "ui" {
            return Err(StudioError::unsupported(
                "`pinora dev` only supports the `ui` component target.",
            ));
        }
        if let Some(c) = caps {
            if !c.supports_component_targets {
                return Err(StudioError::unsupported(
                    "Installed Pinora CLI does not support component-targeted workflow flags (`--firmware`, `--ui`, `--protocol`, `--all`).",
                ));
            }
        }
    }

    let is_v2 = project.schema_version == Some(2)
        || project.workflow_engine.as_deref() == Some("providers-v1");
    if is_v2 {
        if let Some(c) = caps {
            if !c.supports_component_targets {
                return Err(StudioError::unsupported(
                    "Schema-v2 providers-v1 workflows require a modern Pinora CLI (0.2.0+).",
                ));
            }
        }
    }

    if target.is_none()
        && (!project.workflows.contains(&request.action)
            || !["ready", "duplicate"].contains(&project.status.as_str()))
    {
        return Err(StudioError::unsupported(format!(
            "Workflow unavailable: {}",
            project.diagnostic
        )));
    }
    if target.is_some() && !["ready", "duplicate"].contains(&project.status.as_str()) {
        return Err(StudioError::unsupported(format!(
            "Workflow unavailable: {}",
            project.diagnostic
        )));
    }

    // Re-read local identity at launch, independent of the displayed snapshot (supports v1 & v2).
    let config = discovery::read_project_config(Path::new(&project.root))?;
    if config.id != project.id {
        return Err(StudioError::discovery(
            "Project identity changed; refresh before running",
        ));
    }

    let mut args = vec![request.action.clone()];
    if let Some(t) = target {
        args.push(format!("--{t}"));
    }
    Ok((args, PathBuf::from(&project.root)))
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

    pub fn snapshot(&self) -> StudioResult<Vec<Operation>> {
        Ok(self
            .runs
            .lock()
            .map_err(|e| StudioError::internal("Runs lock poisoned").with_detail(e))?
            .iter()
            .cloned()
            .collect())
    }

    pub fn list_with_history(&self, store: &Store) -> StudioResult<Vec<Operation>> {
        let mut runs = store.read()?.history;
        for current in self.snapshot()? {
            runs.retain(|r| r.id != current.id);
            runs.push(current);
        }
        runs.sort_by_key(|r| std::cmp::Reverse(r.started));
        runs.truncate(RUN_HISTORY_LIMIT);
        Ok(runs)
    }

    pub fn stop(&self, id: &str) -> StudioResult<Operation> {
        let active = self
            .active
            .lock()
            .map_err(|e| StudioError::internal("Active job lock poisoned").with_detail(e))?;
        if active.as_deref() != Some(id) {
            return Err(StudioError::not_found("This operation is no longer active"));
        }
        let tree = self
            .tree
            .lock()
            .map_err(|e| StudioError::internal("Process tree lock poisoned").with_detail(e))?;
        let tree = tree
            .as_ref()
            .ok_or_else(|| StudioError::busy("Process is still starting; retry in a moment"))?;
        self.stopping.store(true, Ordering::SeqCst);
        if let Err(e) = tree.terminate() {
            self.stopping.store(false, Ordering::SeqCst);
            return Err(e);
        }
        drop(active);
        let updated = self
            .edit_and_clone(id, |op| {
                op.status = "stopping".into();
                op.message =
                    "Stopping the owned process tree; waiting for all output and processes.".into();
            })
            .ok_or_else(|| StudioError::not_found("This operation is no longer active"))?;
        Ok(updated)
    }

    fn edit(&self, id: &str, change: impl FnOnce(&mut Operation)) {
        if let Ok(mut runs) = self.runs.lock() {
            if let Some(run) = runs.iter_mut().find(|r| r.id == id) {
                change(run);
            }
        }
    }

    fn edit_and_clone(&self, id: &str, change: impl FnOnce(&mut Operation)) -> Option<Operation> {
        let mut runs = self.runs.lock().ok()?;
        let run = runs.iter_mut().find(|r| r.id == id)?;
        change(run);
        Some(run.clone())
    }

    fn find_run(&self, id: &str) -> Option<Operation> {
        self.runs
            .lock()
            .ok()
            .and_then(|runs| runs.iter().find(|r| r.id == id).cloned())
    }

    pub fn start(
        self: &Arc<Self>,
        worker: WorkerRequest,
        request: JobRequest,
        app: Option<tauri::AppHandle>,
        store: Arc<Store>,
    ) -> StudioResult<Operation> {
        let mut active = self
            .active
            .lock()
            .map_err(|e| StudioError::internal("Active job lock poisoned").with_detail(e))?;
        if active.is_some() {
            return Err(StudioError::busy(
                "Another operation owns the runner. Finish or stop it before starting another workflow.",
            ));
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
            let mut runs = self
                .runs
                .lock()
                .map_err(|e| StudioError::internal("Runs lock poisoned").with_detail(e))?;
            runs.push_front(op.clone());
            runs.truncate(LIVE_RUNS_LIMIT);
        }

        if let Some(app_ref) = app.as_ref() {
            emit_operation_event(app_ref, OperationEventKind::Created, &op);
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
            if let Some(snapshot) = jobs.find_run(&id) {
                if let Err(e) = persist(&store, &snapshot) {
                    jobs.edit(&id, |op| {
                        op.message.push_str(&format!(" History save failed: {e}"));
                    });
                }
            }
            drop(lease);
            if let Ok(mut active) = jobs.active.lock() {
                *active = None;
            }
            if let Some(app) = app {
                if let Some(final_op) = jobs.find_run(&id) {
                    let kind = match final_op.status.as_str() {
                        "succeeded" => OperationEventKind::Completed,
                        "cancelled" => OperationEventKind::Cancelled,
                        _ => OperationEventKind::Failed,
                    };
                    emit_operation_event(&app, kind, &final_op);
                    emit_workspace_changed(
                        &app,
                        WorkspaceChangeReason::OperationFinished,
                        final_op.project_key.clone(),
                    );
                } else if let Err(e) = app.emit(EVENT_OPERATION_LEGACY, &id) {
                    tauri_plugin_log::log::warn!("Failed to emit legacy operation event: {e}");
                }
            }
        });

        Ok(op)
    }

    fn execute(
        &self,
        id: &str,
        request: WorkerRequest,
        app: Option<&tauri::AppHandle>,
    ) -> StudioResult<(Option<i32>, bool, bool)> {
        let exe = match &self.worker_path {
            Some(path) => path.clone(),
            None => std::env::current_exe().map_err(|e| {
                StudioError::process(format!("Cannot locate Studio executable: {e}")).with_detail(e)
            })?,
        };
        let mut child = tools::command(exe)
            .arg("--studio-worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                StudioError::process(format!("Cannot start process worker: {e}")).with_detail(e)
            })?;

        let tree = match ProcessTree::attach(&child) {
            Ok(tree) => Arc::new(tree),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(StudioError::process(format!(
                    "Cannot supervise process tree; CLI was not started: {e}"
                ))
                .with_detail(e));
            }
        };

        let mut input = child
            .stdin
            .take()
            .ok_or_else(|| StudioError::process("Worker stdin unavailable"))?;
        // Keep tree unavailable to cancellation until handshake has been sent.
        let payload = serde_json::to_vec(&request).map_err(|e| {
            StudioError::serialization(format!("Cannot serialize worker request: {e}"))
                .with_detail(e)
        })?;
        if let Err(e) = input
            .write_all(&payload)
            .and_then(|_| input.write_all(b"\n"))
        {
            let _ = tree.terminate();
            let _ = child.kill();
            let _ = child.wait();
            return Err(
                StudioError::process(format!("Cannot initialize worker: {e}")).with_detail(e),
            );
        }
        drop(input);
        *self
            .tree
            .lock()
            .map_err(|e| StudioError::internal("Process tree lock poisoned").with_detail(e))? =
            Some(Arc::clone(&tree));

        let (tx, rx) = mpsc::sync_channel(128);
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| StudioError::process("Worker stdout unavailable"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| StudioError::process("Worker stderr unavailable"))?;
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
                            if let Some(snapshot) = self.find_run(id) {
                                emit_operation_event(app, OperationEventKind::Progress, &snapshot);
                            }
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
                if let Some(status) = child.try_wait().map_err(|e| {
                    StudioError::process(format!("Cannot poll worker exit status: {e}"))
                        .with_detail(e)
                })? {
                    exit = Some(status);
                    #[cfg(windows)]
                    {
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

        out.join()
            .map_err(|_| StudioError::process("stdout reader thread panicked"))?;
        err.join()
            .map_err(|_| StudioError::process("stderr reader thread panicked"))?;

        #[cfg(windows)]
        {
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

fn apply_outcome(op: &mut Operation, outcome: StudioResult<(Option<i32>, bool, bool)>) {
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
            op.message = error.to_string();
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

pub fn emit_operation_event(app: &tauri::AppHandle, kind: OperationEventKind, op: &Operation) {
    let payload = OperationEventPayload {
        kind,
        operation: op.clone(),
    };
    if let Err(e) = app.emit(EVENT_OPERATION_UPDATED, &payload) {
        tauri_plugin_log::log::warn!("Failed to emit {EVENT_OPERATION_UPDATED}: {e}");
    }
    if let Err(e) = app.emit(EVENT_OPERATION_LEGACY, &op.id) {
        tauri_plugin_log::log::warn!("Failed to emit {EVENT_OPERATION_LEGACY}: {e}");
    }
}

pub fn emit_workspace_changed(
    app: &tauri::AppHandle,
    reason: WorkspaceChangeReason,
    project_key: Option<String>,
) {
    let payload = WorkspaceChangedPayload {
        reason,
        project_key,
    };
    if let Err(e) = app.emit(EVENT_WORKSPACE_CHANGED, &payload) {
        tauri_plugin_log::log::warn!("Failed to emit {EVENT_WORKSPACE_CHANGED}: {e}");
    }
}

fn persist(store: &Store, operation: &Operation) -> StudioResult<()> {
    let mut summary = operation.clone();
    summary.logs.clear();
    store.update(|data| {
        data.history.retain(|r| r.id != summary.id);
        data.history.insert(0, summary);
        data.history.truncate(RUN_HISTORY_LIMIT);
        Ok(())
    })
}
