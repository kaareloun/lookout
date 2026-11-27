use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::sampler::Proc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKey {
    Pid,
    User,
    Cpu,
    Mem,
    Threads,
    State,
    Time,
    Command,
}

impl SortKey {
    pub fn key(self) -> &'static str {
        match self {
            SortKey::Pid => "pid",
            SortKey::User => "user",
            SortKey::Cpu => "cpu",
            SortKey::Mem => "mem",
            SortKey::Threads => "threads",
            SortKey::State => "state",
            SortKey::Time => "time",
            SortKey::Command => "command",
        }
    }

    pub fn from_key(s: &str) -> Option<SortKey> {
        [
            SortKey::Pid,
            SortKey::User,
            SortKey::Cpu,
            SortKey::Mem,
            SortKey::Threads,
            SortKey::State,
            SortKey::Time,
            SortKey::Command,
        ]
        .into_iter()
        .find(|k| k.key() == s.trim())
    }

    /// Numbers start with the largest value first. Text starts from A.
    pub fn default_desc(self) -> bool {
        matches!(self, SortKey::Cpu | SortKey::Mem | SortKey::Threads | SortKey::Time)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UidFilter {
    Any,
    Only(u32),
    Not(u32),
}

impl UidFilter {
    pub fn allows(self, uid: u32) -> bool {
        match self {
            UidFilter::Any => true,
            UidFilter::Only(u) => uid == u,
            UidFilter::Not(u) => uid != u,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub sort: SortKey,
    pub desc: bool,
    pub tree: bool,
    pub kernel: bool,
    pub uids: UidFilter,
    pub filter: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub idx: usize,
    /// Tree guide lines before the command, like `│  └─ `. Empty in the flat view.
    pub prefix: String,
}

fn compare(a: &Proc, b: &Proc, key: SortKey) -> Ordering {
    let o = match key {
        SortKey::Pid => a.pid.cmp(&b.pid),
        SortKey::User => a.user.cmp(&b.user),
        SortKey::Cpu => a.cpu.total_cmp(&b.cpu),
        SortKey::Mem => a.mem.cmp(&b.mem),
        SortKey::Threads => a.threads.cmp(&b.threads),
        SortKey::State => a.state.cmp(&b.state),
        SortKey::Time => a.cpu_time_ms.cmp(&b.cpu_time_ms),
        SortKey::Command => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    };
    o.then(a.pid.cmp(&b.pid))
}

fn matches(p: &Proc, needle: &str) -> bool {
    needle.is_empty()
        || p.pid.to_string() == needle
        || p.name.to_lowercase().contains(needle)
        || p.cmd.to_lowercase().contains(needle)
        || p.user.to_lowercase().contains(needle)
}

pub fn rows(procs: &[Proc], view: &View) -> Vec<Row> {
    let needle = view.filter.trim().to_lowercase();
    let mut visible: Vec<usize> = (0..procs.len())
        .filter(|&i| {
            let p = &procs[i];
            (view.kernel || !p.kernel) && view.uids.allows(p.uid) && matches(p, &needle)
        })
        .collect();
    let cmp = |a: &usize, b: &usize| {
        let o = compare(&procs[*a], &procs[*b], view.sort);
        if view.desc { o.reverse() } else { o }
    };
    visible.sort_by(cmp);
    if !view.tree {
        return visible.into_iter().map(|idx| Row { idx, prefix: String::new() }).collect();
    }

    // A process whose parent is hidden becomes a root, so a filter still shows every match.
    let shown: HashSet<u32> = visible.iter().map(|&i| procs[i].pid).collect();
    let mut children: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for &i in &visible {
        match procs[i].ppid.filter(|pp| shown.contains(pp) && *pp != procs[i].pid) {
            Some(pp) => children.entry(pp).or_default().push(i),
            None => roots.push(i),
        }
    }

    let mut out = Vec::with_capacity(visible.len());
    // Each stack entry: process index, guide lines of its ancestors, whether it is the last sibling.
    let mut stack: Vec<(usize, String, bool, bool)> =
        roots.iter().rev().map(|&i| (i, String::new(), false, true)).collect();
    while let Some((idx, guides, last, is_root)) = stack.pop() {
        let prefix = if is_root { String::new() } else { format!("{guides}{}", if last { "└─ " } else { "├─ " }) };
        out.push(Row { idx, prefix });
        if let Some(kids) = children.get(&procs[idx].pid) {
            let next = if is_root { String::new() } else { format!("{guides}{}", if last { "   " } else { "│  " }) };
            for (n, &k) in kids.iter().enumerate().rev() {
                stack.push((k, next.clone(), n == kids.len() - 1, false));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn p(pid: u32, ppid: Option<u32>, name: &str, cpu: f32) -> Proc {
        Proc {
            pid,
            ppid,
            uid: 1000,
            user: Arc::from("me"),
            cpu,
            mem: pid as u64,
            threads: 1,
            state: 'S',
            cpu_time_ms: 0,
            name: name.into(),
            cmd: format!("/usr/bin/{name} --flag"),
            kernel: false,
        }
    }

    fn view() -> View {
        View { sort: SortKey::Cpu, desc: true, tree: false, kernel: true, uids: UidFilter::Any, filter: String::new() }
    }

    #[test]
    fn flat_view_sorts_by_cpu() {
        let procs = vec![p(1, None, "init", 0.1), p(2, Some(1), "firefox", 40.0), p(3, Some(1), "kitty", 2.0)];
        let order: Vec<u32> = rows(&procs, &view()).iter().map(|r| procs[r.idx].pid).collect();
        assert_eq!(order, vec![2, 3, 1]);
    }

    #[test]
    fn filter_matches_name_command_and_pid() {
        let procs = vec![p(1, None, "init", 0.0), p(42, Some(1), "firefox", 0.0)];
        let mut v = view();
        v.filter = "FIRE".into();
        assert_eq!(rows(&procs, &v).len(), 1);
        v.filter = "42".into();
        assert_eq!(procs[rows(&procs, &v)[0].idx].pid, 42);
        v.filter = "--flag".into();
        assert_eq!(rows(&procs, &v).len(), 2);
    }

    #[test]
    fn tree_view_nests_children_with_guides() {
        let procs = vec![
            p(1, None, "init", 0.0),
            p(2, Some(1), "a", 5.0),
            p(3, Some(2), "a-child", 0.0),
            p(4, Some(1), "b", 1.0),
        ];
        let mut v = view();
        v.tree = true;
        let out: Vec<(u32, String)> = rows(&procs, &v).iter().map(|r| (procs[r.idx].pid, r.prefix.clone())).collect();
        assert_eq!(
            out,
            vec![(1, "".into()), (2, "├─ ".into()), (3, "│  └─ ".into()), (4, "└─ ".into())]
        );
    }

    #[test]
    fn tree_view_keeps_matches_whose_parent_is_filtered_out() {
        let procs = vec![p(1, None, "init", 0.0), p(2, Some(1), "firefox", 0.0)];
        let mut v = view();
        v.tree = true;
        v.filter = "firefox".into();
        let out = rows(&procs, &v);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].prefix, "");
    }

    #[test]
    fn kernel_threads_hide_when_off() {
        let mut k = p(2, None, "kworker", 0.0);
        k.kernel = true;
        let procs = vec![p(1, None, "init", 0.0), k];
        let mut v = view();
        v.kernel = false;
        assert_eq!(rows(&procs, &v).len(), 1);
    }
}
