/// The paperwork a neighbor hires the player to do. Stages happen in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errand {
    /// The neighbor has not asked yet.
    NotOffered,
    /// The player agreed to do the paperwork.
    Accepted,
    /// The paperwork is stamped, but the neighbor has not paid yet.
    Stamped,
    /// The player got paid. Nothing else to do.
    Paid,
}
