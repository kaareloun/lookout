use std::path::PathBuf;

use crate::procs::SortKey;
use crate::theme::Choice;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    All,
    Mine,
    System,
}

impl Owner {
    fn key(self) -> &'static str {
        match self {
            Owner::All => "all",
            Owner::Mine => "mine",
            Owner::System => "system",
        }
    }

    fn from_key(s: &str) -> Option<Owner> {
        [Owner::All, Owner::Mine, Owner::System].into_iter().find(|o| o.key() == s)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub theme: Choice,
    pub sort: SortKey,
    pub desc: bool,
    pub tree: bool,
    pub kernel: bool,
    pub owner: Owner,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: Choice::System, sort: SortKey::Cpu, desc: true, tree: false, kernel: false, owner: Owner::All }
    }
}

fn path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("lookout").join("settings"))
}

impl Settings {
    pub fn load() -> Settings {
        let text = path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        Settings::parse(&text)
    }

    fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "theme" => s.theme = Choice::from_key(v).unwrap_or(s.theme),
                "sort" => s.sort = SortKey::from_key(v).unwrap_or(s.sort),
                "desc" => s.desc = v == "true",
                "tree" => s.tree = v == "true",
                "kernel" => s.kernel = v == "true",
                "owner" => s.owner = Owner::from_key(v).unwrap_or(s.owner),
                _ => {}
            }
        }
        s
    }

    fn serialize(&self) -> String {
        format!(
            "theme={}\nsort={}\ndesc={}\ntree={}\nkernel={}\nowner={}\n",
            self.theme.key(),
            self.sort.key(),
            self.desc,
            self.tree,
            self.kernel,
            self.owner.key()
        )
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        let write = || -> std::io::Result<()> {
            if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&p, self.serialize())
        };
        if let Err(e) = write() {
            eprintln!("lookout: cannot save settings to {}: {e}", p.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Variant;

    #[test]
    fn settings_round_trip() {
        let s = Settings {
            theme: Choice::Fixed(Variant::Moon),
            sort: SortKey::Mem,
            desc: false,
            tree: true,
            kernel: true,
            owner: Owner::Mine,
        };
        assert_eq!(Settings::parse(&s.serialize()), s);
    }

    #[test]
    fn bad_lines_keep_defaults() {
        assert_eq!(Settings::parse("theme=neon\nnonsense\nsort=cpu"), Settings::default());
    }
}
