use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::project::ShellSlotEdge;

#[derive(Debug, Clone)]
pub enum Intent {
    /// A slot header dropped on another slot: `from` closes and `project` lands on `slot` along
    /// `edge`, the request a rail drop of the same project there makes.
    MoveProjectToSlot {
        project: ProjectId,
        from: ShellSlotId,
        slot: ShellSlotId,
        edge: ShellSlotEdge,
    },
}
