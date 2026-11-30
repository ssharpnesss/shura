use crate::claude::PeekReason;

/// Pending self-expand requests. Keeps only the latest request of each kind.
#[derive(Default)]
pub struct PeekQueue {
    items: Vec<PeekReason>,
}

impl PeekQueue {
    pub fn push(&mut self, _r: PeekReason) {
        unimplemented!()
    }

    pub fn pop_ready(
        &mut self,
        _fullscreen: bool,
        _still_valid: impl Fn(&PeekReason) -> bool,
    ) -> Option<PeekReason> {
        unimplemented!()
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
