use crate::tile::Place;

/// Where the player stands with the neighbor. Stages happen in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errand {
    /// The neighbor has not asked yet.
    NotOffered,
    /// The player agreed to help.
    Accepted,
    /// The job is done, but the neighbor has not paid yet.
    Done,
    /// The player got paid. The neighbor will not ask again for a while.
    Paid,
}

/// Days the neighbor waits after paying before asking again: one day in between.
pub const DAYS_BETWEEN_ERRANDS: u32 = 2;

/// What the neighbor asks for. They take turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    /// Face the clerk at the paperwork window.
    Paperwork,
    /// Pay a bill at the bank.
    Bill,
    /// Fetch a parcel from the apartments.
    Package,
    /// Shop at the supermarket.
    Groceries,
}

impl Task {
    const TURNS: [Task; 4] = [Task::Paperwork, Task::Bill, Task::Package, Task::Groceries];

    /// The task that comes after `completed` errands.
    pub fn number(completed: u32) -> Self {
        Self::TURNS[completed as usize % Self::TURNS.len()]
    }

    /// The door where the task gets done.
    pub fn place(self) -> Place {
        match self {
            Task::Paperwork => Place::PaperworkWindow,
            Task::Bill => Place::Bank,
            Task::Package => Place::Building,
            Task::Groceries => Place::Market,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_neighbor_never_asks_the_same_thing_twice_in_a_row() {
        for completed in 0..12 {
            assert_ne!(Task::number(completed), Task::number(completed + 1));
        }
    }

    #[test]
    fn each_task_has_its_own_door() {
        for (index, task) in Task::TURNS.iter().enumerate() {
            for other in &Task::TURNS[index + 1..] {
                assert_ne!(task.place(), other.place());
            }
        }
    }
}
