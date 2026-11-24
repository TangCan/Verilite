pub struct RssSampler {
    system: sysinfo::System,
    pid: sysinfo::Pid,
}

impl RssSampler {
    pub fn new() -> Self {
        Self {
            system: sysinfo::System::new(),
            pid: sysinfo::Pid::from_u32(std::process::id()),
        }
    }

    pub fn sample_bytes(&mut self) -> u64 {
        self.system
            .refresh_processes(sysinfo::ProcessesToUpdate::Some(&[self.pid]), true);
        self.system
            .process(self.pid)
            .expect("current process")
            .memory()
    }
}

impl Default for RssSampler {
    fn default() -> Self {
        Self::new()
    }
}
