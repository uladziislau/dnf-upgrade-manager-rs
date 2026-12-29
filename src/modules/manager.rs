use crate::domain::{DnfRunner, Update};

pub struct UpgradeManager<R: DnfRunner> {
    runner: R,
}

impl<R: DnfRunner> UpgradeManager<R> {
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    pub fn check(&self) -> Result<Vec<crate::domain::PendingUpdate>, String> {
        self.runner.pending_updates()
    }

    pub fn apply(&self, updates: &[Update]) -> Result<i32, String> {
        self.runner.apply(updates)
    }
}
EOF
echo done