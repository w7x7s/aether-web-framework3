//! Stub scheduling module used when the `scheduler` Cargo feature is off.
//! All types and constants exist so every call site compiles, but no real
//! admission, memory budgeting, or scheduling work happens.

/// Dummy job id type. Zero when the scheduler is off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobId(u64);

impl From<u64> for JobId {
    fn from(v: u64) -> Self {
        JobId(v)
    }
}

impl JobId {
    pub fn as_u64(self) -> u64 {
        self.0
    }
}

/// Dummy job spec.
pub struct NewJob;

impl NewJob {
    pub fn connection(_bytes: u64) -> Self {
        NewJob
    }
    pub fn handler(_bytes: u64) -> Self {
        NewJob
    }
}

/// Dummy configuration.
#[derive(Debug, Clone, Copy, Default)]
pub struct SchedulingConfig;

/// Dummy resources.
#[derive(Debug, Clone, Copy, Default)]
pub struct ResourceConfig {
    pub memory_budget_bytes: u64,
}

/// Dummy resource snapshot.
#[derive(Debug, Default)]
pub struct ResourceSnapshot {
    pub registered_memory_bytes: u64,
}

/// Dummy connection-memory charge. Zero because no scheduler is present.
pub const CONN_BASE_MEMORY: u64 = 0;

/// Dummy initial connection buffer capacity.
pub const CONN_BUF_INITIAL_CAPACITY: usize = 0;

/// Dummy initial write buffer capacity.
pub const WRITE_BUF_INITIAL_CAPACITY: usize = 0;

/// Dummy extension memory entry.
pub const EXTENSION_ENTRY_MEMORY: u64 = 0;

/// Why admission did not produce a running job. No scheduler => always none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmitFailure {
    QueueFull,
    MemoryBudget,
    TimedOut,
}

/// Diagnostic snapshot for a queue. Zero when the scheduler is off.
#[derive(Debug, Clone, Copy, Default)]
pub struct QueueDiag;

/// Dummy scheduler layer. Every admission fails and memory is never registered.
pub struct SchedulingLayer;

impl SchedulingLayer {
    pub fn new(_cfg: SchedulingConfig, _rcfg: ResourceConfig) -> std::sync::Arc<Self> {
        std::sync::Arc::new(SchedulingLayer)
    }

    pub async fn admit(&self, _job: NewJob) -> Result<AdmissionGuard, AdmitFailure> {
        Err(AdmitFailure::TimedOut)
    }

    pub fn adjust_memory(&self, _job: JobId, _delta: i64) -> bool {
        false
    }

    pub fn resources(&self) -> ResourceSnapshot {
        ResourceSnapshot::default()
    }
}

/// Dummy admission guard. Always reports zero memory and a zero id.
pub struct AdmissionGuard;

impl AdmissionGuard {
    pub fn id(&self) -> JobId {
        JobId(0)
    }

    pub fn complete(&self) {
        // Nothing to release when the scheduler is off.
    }

    pub fn adjust_memory(&self, _delta: i64) -> bool {
        false
    }
}
