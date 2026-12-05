use crate::claude::PeekReason;

#[derive(Default)]
pub struct PeekQueue {
    items: Vec<PeekReason>,
}

impl PeekQueue {
    pub fn push(&mut self, r: PeekReason) {
        let k = key(&r);
        self.items.retain(|x| key(x) != k);
        self.items.push(r);
    }

    pub fn pop_ready(
        &mut self,
        fullscreen: bool,
        still_valid: impl Fn(&PeekReason) -> bool,
    ) -> Option<PeekReason> {
        if fullscreen {
            return None;
        }
        while !self.items.is_empty() {
            let r = self.items.remove(0);
            if still_valid(&r) {
                return Some(r);
            }
        }
        None
    }
}

fn key(r: &PeekReason) -> &str {
    match r {
        PeekReason::SessionDone(id) | PeekReason::SessionPermission(id) => id,
        PeekReason::Limit => "\0limit",
        PeekReason::Track => "\0track",
        PeekReason::Heat => "\0heat",
        PeekReason::Update => "\0update",
        PeekReason::Module(id) => id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_while_fullscreen() {
        let mut q = PeekQueue::default();
        q.push(PeekReason::Limit);
        assert_eq!(q.pop_ready(true, |_| true), None);
    }

    #[test]
    fn released_after_fullscreen() {
        let mut q = PeekQueue::default();
        q.push(PeekReason::Limit);
        q.pop_ready(true, |_| true);
        assert_eq!(q.pop_ready(false, |_| true), Some(PeekReason::Limit));
        assert_eq!(q.pop_ready(false, |_| true), None);
    }

    #[test]
    fn stale_dropped() {
        let mut q = PeekQueue::default();
        q.push(PeekReason::SessionDone("a".into()));
        q.push(PeekReason::Track);
        assert_eq!(
            q.pop_ready(false, |r| matches!(r, PeekReason::Track)),
            Some(PeekReason::Track)
        );
        assert_eq!(q.pop_ready(false, |_| true), None);
    }

    #[test]
    fn update_dedup() {
        let mut q = PeekQueue::default();
        q.push(PeekReason::Update);
        q.push(PeekReason::Update);
        assert_eq!(q.pop_ready(false, |_| true), Some(PeekReason::Update));
        assert_eq!(q.pop_ready(false, |_| true), None);
    }

    #[test]
    fn track_dedup() {
        let mut q = PeekQueue::default();
        q.push(PeekReason::Track);
        q.push(PeekReason::Track);
        assert_eq!(q.pop_ready(false, |_| true), Some(PeekReason::Track));
        assert_eq!(q.pop_ready(false, |_| true), None);
    }

    #[test]
    fn sessions_keyed_by_id() {
        let mut q = PeekQueue::default();
        q.push(PeekReason::SessionDone("a".into()));
        q.push(PeekReason::SessionDone("b".into()));
        q.push(PeekReason::SessionPermission("a".into()));
        let mut got = vec![];
        while let Some(r) = q.pop_ready(false, |_| true) {
            got.push(r);
        }
        assert_eq!(
            got,
            vec![PeekReason::SessionDone("b".into()), PeekReason::SessionPermission("a".into())]
        );
    }
}
