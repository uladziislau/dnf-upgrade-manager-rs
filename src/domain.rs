use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version(pub String);

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Major,
    Minor,
    Security,
    Kernel,
    Nvidia,
    External,
    Flatpak,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Update {
    pub pkg: String,
    pub from: Version,
    pub to: Version,
    pub category: Category,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingUpdate {
    pub name: String,
    pub from: Version,
    pub to: Version,
    pub category: Category,
}

// Порты (traits) — абстракции над внешним миром.
pub trait DnfRunner: Send + Sync {
    fn pending_updates(&self) -> Result<Vec<PendingUpdate>, String>;
    fn apply(&self, updates: &[Update]) -> Result<i32, String>;
}

pub trait SystemRunner: Send + Sync {
    fn run(&self, cmd: &str, args: &[&str]) -> Result<i32, String>;
}

pub trait Notifier: Send + Sync {
    fn notify(&self, title: &str, body: &str);
}

pub trait FileStore: Send + Sync {
    fn read(&self, path: &str) -> Result<String, String>;
    fn write(&self, path: &str, content: &str) -> Result<(), String>;
}
