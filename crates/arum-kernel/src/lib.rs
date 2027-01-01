#![forbid(unsafe_code)]
//! In-memory business experiment. Fixture identity is NOT authentication.
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Scope { pub tenant: u64, pub company: u64 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role { Seller, Supervisor, Viewer }
#[derive(Debug, Clone, Copy)]
pub struct Context { actor: u64, scope: Scope, role: Role }
/// Test-only identity adapter; never accept role or scope from HTTP input.
pub fn synthetic_context(actor: u64, requested: Scope) -> Result<Context, Error> {
    let (scope, role) = match actor {
        1 => (Scope { tenant: 1, company: 1 }, Role::Seller),
        2 => (Scope { tenant: 1, company: 1 }, Role::Supervisor),
        3 => (Scope { tenant: 1, company: 2 }, Role::Supervisor),
        4 => (Scope { tenant: 2, company: 1 }, Role::Supervisor),
        5 => (Scope { tenant: 1, company: 1 }, Role::Viewer),
        _ => return Err(Error::Denied),
    };
    if scope != requested { return Err(Error::Denied); }
    Ok(Context { actor, scope, role })
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status { Draft, Pending, Approved }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote { pub id: u64, pub scope: Scope, pub total_minor: i64, pub revision: u64, pub status: Status }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order { pub id: u64, pub quote: u64, pub scope: Scope, pub total_minor: i64 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event { pub order_id: u64, pub scope: Scope }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audit { pub actor: u64, pub scope: Scope, pub quote_id: u64, pub order_id: u64 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error { Denied, NotFound, InvalidInput, Overflow, Conflict, InvalidState, InjectedFailure }
#[derive(Debug, Clone, PartialEq, Eq)]
struct Replay { quote: u64, expected_revision: u64, order: Order }
#[derive(Default, Clone)]
pub struct Store {
    quotes: BTreeMap<(Scope, u64), Quote>,
    orders: BTreeMap<(Scope, u64), Order>,
    replay: BTreeMap<(Scope, u64, String), Replay>,
    audit: Vec<Audit>,
    events: Vec<Event>,
}
impl Store {
    pub fn read(&self, ctx: &Context, id: u64) -> Result<Quote, Error> {
        self.quotes.get(&(ctx.scope, id)).cloned().ok_or(Error::NotFound)
    }
    pub fn create(&mut self, ctx: &Context, id: u64, qty: i64, price_minor: i64) -> Result<Quote, Error> {
        if ctx.role != Role::Seller { return Err(Error::Denied); }
        if id == 0 || qty <= 0 || price_minor <= 0 { return Err(Error::InvalidInput); }
        if self.quotes.contains_key(&(ctx.scope, id)) { return Err(Error::Conflict); }
        let total_minor = qty.checked_mul(price_minor).ok_or(Error::Overflow)?;
        let q = Quote { id, scope: ctx.scope, total_minor, revision: 0, status: Status::Draft };
        self.quotes.insert((ctx.scope, id), q.clone());
        Ok(q)
    }
    pub fn submit(&mut self, ctx: &Context, id: u64, revision: u64) -> Result<Quote, Error> {
        if ctx.role != Role::Seller { return Err(Error::Denied); }
        let mut q = self.read(ctx, id)?;
        if q.revision != revision { return Err(Error::Conflict); }
        if q.status != Status::Draft { return Err(Error::InvalidState); }
        q.revision = q.revision.checked_add(1).ok_or(Error::Overflow)?;
        q.status = Status::Pending;
        self.quotes.insert((ctx.scope, id), q.clone());
        Ok(q)
    }
    pub fn approve(&mut self, ctx: &Context, id: u64, revision: u64, key: &str) -> Result<Order, Error> {
        self.approve_inner(ctx, id, revision, key, false)
    }
    fn approve_inner(&mut self, ctx: &Context, id: u64, revision: u64, key: &str, fail: bool) -> Result<Order, Error> {
        if ctx.role != Role::Supervisor { return Err(Error::Denied); }
        if key.is_empty() || key.len() > 128 { return Err(Error::InvalidInput); }
        let mut q = self.read(ctx, id)?; // reauthorize before replay
        let replay_key = (ctx.scope, ctx.actor, key.to_string());
        if let Some(r) = self.replay.get(&replay_key) {
            return if r.quote == id && r.expected_revision == revision { Ok(r.order.clone()) } else { Err(Error::Conflict) };
        }
        if q.revision != revision || self.orders.contains_key(&(ctx.scope, id)) { return Err(Error::Conflict); }
        if q.status != Status::Pending { return Err(Error::InvalidState); }
        q.revision = q.revision.checked_add(1).ok_or(Error::Overflow)?;
        q.status = Status::Approved;
        let o = Order { id, quote: id, scope: q.scope, total_minor: q.total_minor };
        // Copy-on-write simulates atomic commit only. Not a database or concurrency test.
        let mut tx = self.clone();
        tx.quotes.insert((ctx.scope, id), q);
        tx.orders.insert((ctx.scope, id), o.clone());
        if fail { return Err(Error::InjectedFailure); }
        tx.audit.push(Audit { actor: ctx.actor, scope: ctx.scope, quote_id: id, order_id: o.id });
        tx.events.push(Event { order_id: o.id, scope: ctx.scope });
        tx.replay.insert(replay_key, Replay { quote: id, expected_revision: revision, order: o.clone() });
        *self = tx;
        Ok(o)
    }
    /// Scoped counts for the demo; no unfiltered data access.
    pub fn counts(&self, ctx: &Context) -> (usize, usize, usize) {
        (self.orders.values().filter(|r| r.scope == ctx.scope).count(),
         self.audit.iter().filter(|r| r.scope == ctx.scope).count(),
         self.events.iter().filter(|r| r.scope == ctx.scope).count())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Store, Context, Context) {
        let s = Scope { tenant: 1, company: 1 };
        let seller = synthetic_context(1, s).unwrap();
        let supervisor = synthetic_context(2, s).unwrap();
        let mut st = Store::default();
        assert_eq!(st.create(&seller, 7, 2, 1025).unwrap().total_minor, 2050);
        st.submit(&seller, 7, 0).unwrap();
        (st, seller, supervisor)
    }
    #[test] fn exact_amount_and_replay() {
        let (mut st, seller, supervisor) = fixture();
        assert_eq!(st.approve(&seller, 7, 1, "a"), Err(Error::Denied));
        let o = st.approve(&supervisor, 7, 1, "a").unwrap();
        assert_eq!(o.total_minor, 2050);
        assert_eq!(st.approve(&supervisor, 7, 1, "a"), Ok(o));
        assert_eq!(st.approve(&supervisor, 7, 0, "a"), Err(Error::Conflict));
        assert_eq!(st.approve(&supervisor, 7, 1, "b"), Err(Error::Conflict));
        assert_eq!(st.counts(&supervisor), (1, 1, 1));
    }
    #[test] fn isolation() {
        let (mut st, _, _) = fixture();
        for (actor, scope) in [(3, Scope { tenant: 1, company: 2 }), (4, Scope { tenant: 2, company: 1 })] {
            let other = synthetic_context(actor, scope).unwrap();
            assert_eq!(st.read(&other, 7), Err(Error::NotFound));
            assert_eq!(st.approve(&other, 7, 1, "a"), Err(Error::NotFound));
            assert_eq!(st.counts(&other), (0, 0, 0));
        }
        assert!(matches!(synthetic_context(3, Scope { tenant: 1, company: 1 }), Err(Error::Denied)));
    }
    #[test] fn failure_is_atomic_in_memory() {
        let (mut st, _, supervisor) = fixture();
        assert_eq!(st.approve_inner(&supervisor, 7, 1, "a", true), Err(Error::InjectedFailure));
        assert_eq!(st.counts(&supervisor), (0, 0, 0));
        assert_eq!(st.read(&supervisor, 7).unwrap().status, Status::Pending);
        assert!(st.approve(&supervisor, 7, 1, "a").is_ok());
    }
    #[test] fn overflow_and_visibility() {
        let (mut st, seller, supervisor) = fixture();
        assert_eq!(st.create(&seller, 8, i64::MAX, 2), Err(Error::Overflow));
        let viewer = synthetic_context(5, supervisor.scope).unwrap();
        assert_eq!(st.create(&viewer, 8, 1, 1), Err(Error::Denied));
        assert_eq!(st.approve(&viewer, 7, 1, "a"), Err(Error::Denied));
    }
}
