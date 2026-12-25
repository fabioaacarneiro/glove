//! The accounts of the Claude Code for the agent panel. Each account is a folder of the Claude
//! Code's own (its `CLAUDE_CONFIG_DIR`: the login, the settings, the history): the main one is
//! the system's (`~/.claude`), the others live in the Glove Code's data folder. The panel's
//! agent runs with the account in use; `claude auth status --json` says who is logged in each.

use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// The folder of the other accounts.
pub fn accounts_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"));
    base.join("glove/code/claude-accounts")
}

/// An account: its folder (None: the system's, `~/.claude`) and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub dir: Option<PathBuf>,
    pub name: String,
}

/// The accounts: the main one first, then the others by name.
pub fn list() -> Vec<Account> {
    let mut v = vec![Account { dir: None, name: String::new() }];
    let mut others: Vec<Account> = std::fs::read_dir(accounts_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| Account { name: e.file_name().to_string_lossy().into_owned(), dir: Some(e.path()) })
        .collect();
    others.sort_by(|a, b| a.name.cmp(&b.name));
    v.extend(others);
    v
}

/// A new account folder, `conta-2`, `conta-3`…
pub fn add() -> std::io::Result<Account> {
    let base = accounts_dir();
    let n = (2..).find(|n| !base.join(format!("conta-{n}")).exists()).unwrap_or(2);
    let dir = base.join(format!("conta-{n}"));
    std::fs::create_dir_all(&dir)?;
    Ok(Account { name: format!("conta-{n}"), dir: Some(dir) })
}

/// Takes an account away (its folder, with its login). The main one stays.
pub fn remove(a: &Account) -> std::io::Result<()> {
    match &a.dir {
        Some(d) if d.starts_with(accounts_dir()) => std::fs::remove_dir_all(d),
        _ => Ok(()),
    }
}

/// The account in use, from the setting `agent_account` (the folder; empty: the main one).
pub fn active(setting: &str) -> Account {
    let l = list();
    l.iter().find(|a| a.dir.as_deref().map(|d| d.display().to_string()).unwrap_or_default() == setting).cloned().unwrap_or_else(|| l[0].clone())
}

/// The setting for an account.
pub fn setting_of(a: &Account) -> String {
    a.dir.as_deref().map(|d| d.display().to_string()).unwrap_or_default()
}

/// The environment for the Claude Code of an account.
pub fn env_of(a: &Account) -> Vec<(String, String)> {
    a.dir.as_deref().map(|d| vec![("CLAUDE_CONFIG_DIR".to_string(), d.display().to_string())]).unwrap_or_default()
}

/// What `claude auth status` says of an account.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub logged_in: bool,
    pub email: String,
    pub plan: String,
    pub org: String,
    pub method: String,
    pub expires: String,
    /// The Claude Code did not answer (missing, or an error).
    pub error: Option<String>,
}

pub fn parse_status(v: &Value) -> Status {
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    Status { logged_in: v["loggedIn"].as_bool().unwrap_or(false), email: s("email"), plan: if s("subscriptionType").is_empty() { s("planTier") } else { s("subscriptionType") }, org: s("orgName"), method: s("authMethod"), expires: s("loginExpiresAt"), error: None }
}

/// The statuses, read in threads (the Claude Code takes a moment to answer).
#[derive(Clone, Default)]
pub struct Statuses(Arc<Mutex<HashMap<String, Option<Status>>>>);

impl Statuses {
    /// The status of an account: None while it is being read (it starts the reading).
    pub fn get(&self, a: &Account) -> Option<Status> {
        let key = setting_of(a);
        let mut m = self.0.lock().unwrap();
        match m.get(&key) {
            Some(s) => s.clone(),
            None => {
                m.insert(key.clone(), None);
                let me = self.0.clone();
                let env = env_of(a);
                std::thread::spawn(move || {
                    let st = read_status(&env);
                    me.lock().unwrap().insert(key, Some(st));
                });
                None
            }
        }
    }

    /// Read them all again (after a login or a logout).
    pub fn refresh(&self) {
        self.0.lock().unwrap().clear();
    }
}

fn read_status(env: &[(String, String)]) -> Status {
    let Some(claude) = crate::core::claudep::claude_program() else {
        return Status { error: Some(glove_config::tr!("O Claude Code não está instalado (claude.ai/install.sh).").to_string()), ..Default::default() };
    };
    let mut c = std::process::Command::new(&claude);
    c.args(["auth", "status", "--json"]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    for (k, v) in env {
        c.env(k, v);
    }
    match c.output() {
        Ok(o) => match serde_json::from_slice::<Value>(&o.stdout) {
            Ok(v) => parse_status(&v),
            Err(_) => Status { error: Some(String::from_utf8_lossy(&o.stdout).trim().chars().take(160).collect()), ..Default::default() },
        },
        Err(e) => Status { error: Some(e.to_string()), ..Default::default() },
    }
}

/// The command line that logs an account in (in a terminal: the browser opens).
pub fn login_command(a: &Account) -> String {
    let claude = crate::core::claudep::claude_program().map(|p| p.display().to_string()).unwrap_or_else(|| "claude".into());
    let q = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    match &a.dir {
        Some(d) => format!("CLAUDE_CONFIG_DIR={} {} auth login", q(&d.display().to_string()), q(&claude)),
        None => format!("{} auth login", q(&claude)),
    }
}

/// Logs an account out (it waits; a thread calls it).
pub fn logout(a: &Account) -> Result<(), String> {
    let claude = crate::core::claudep::claude_program().ok_or_else(|| glove_config::tr!("O Claude Code não está instalado.").to_string())?;
    let mut c = std::process::Command::new(claude);
    c.args(["auth", "logout"]).stdin(std::process::Stdio::null());
    for (k, v) in env_of(a) {
        c.env(k, v);
    }
    let o = c.output().map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

/// The folder an account's Claude Code reads (for the text of the window).
pub fn shown_dir(a: &Account) -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let d = a.dir.clone().unwrap_or_else(|| home.join(".claude"));
    match d.strip_prefix(&home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => d.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_status_of_the_claude_code() {
        let v: Value = serde_json::json!({"loggedIn": true, "authMethod": "claude.ai", "email": "a@b.c", "orgName": "Org", "subscriptionType": "max", "loginExpiresAt": "2027-01-01"});
        let s = parse_status(&v);
        assert!(s.logged_in);
        assert_eq!((s.email.as_str(), s.plan.as_str(), s.org.as_str()), ("a@b.c", "max", "Org"));
        let out = parse_status(&serde_json::json!({"loggedIn": false}));
        assert!(!out.logged_in && out.email.is_empty());
    }

    #[test]
    fn an_account_runs_with_its_folder() {
        let main = Account { dir: None, name: String::new() };
        assert!(env_of(&main).is_empty());
        assert!(login_command(&main).ends_with("auth login"));
        let other = Account { dir: Some(PathBuf::from("/x/conta-2")), name: "conta-2".into() };
        assert_eq!(env_of(&other), vec![("CLAUDE_CONFIG_DIR".to_string(), "/x/conta-2".to_string())]);
        assert!(login_command(&other).starts_with("CLAUDE_CONFIG_DIR='/x/conta-2' "));
    }
}
