use std::env;
use std::path::PathBuf;

pub struct Paths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
    pub claude_dir: PathBuf,
}

impl Paths {
    pub fn resolve() -> Result<Self, crate::Error> {
        let home = home_dir()?;

        let config = xdg_dir("XDG_CONFIG_HOME", &home, ".config").join("godchat");
        let data = xdg_dir("XDG_DATA_HOME", &home, ".local/share").join("godchat");
        let cache = xdg_dir("XDG_CACHE_HOME", &home, ".cache").join("godchat");
        let claude_dir = home.join(".claude");

        Ok(Self { config, data, cache, claude_dir })
    }

    pub fn rooted(base: &std::path::Path) -> Self {
        Self {
            config: base.join(".config/godchat"),
            data: base.join(".local/share/godchat"),
            cache: base.join(".cache/godchat"),
            claude_dir: base.join(".claude"),
        }
    }

    pub fn claude_md(&self) -> PathBuf {
        self.claude_dir.join("CLAUDE.md")
    }

    pub fn mcp_json(&self) -> PathBuf {
        self.claude_dir.join(".mcp.json")
    }

    pub fn skills_link(&self) -> PathBuf {
        self.claude_dir.join("skills").join("godchat")
    }

    pub fn directives_file(&self) -> PathBuf {
        self.config.join("claude-directives.md")
    }

    pub fn skills_dir(&self) -> PathBuf {
        self.config.join("skills")
    }

    pub fn db_file(&self) -> PathBuf {
        self.data.join("godchat.db")
    }

    pub fn import_line(&self) -> String {
        format!("@{}", self.directives_file().display())
    }
}

fn home_dir() -> Result<PathBuf, crate::Error> {
    env::var("HOME")
        .map(PathBuf::from)
        .map_err(|_| crate::Error::NoHomeDir)
}

fn xdg_dir(env_var: &str, home: &PathBuf, fallback: &str) -> PathBuf {
    env::var(env_var)
        .map(PathBuf::from)
        .unwrap_or_else(|_| home.join(fallback))
}
