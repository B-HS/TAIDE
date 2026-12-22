use std::collections::HashSet;

use taide_model::ids::{ProjectId, ShellSlotId};
use taide_project::{groups, shell_slots};

#[test]
fn 프로젝트_그룹_열기와_슬롯_나열은_같은_멤버를_가리킨다() {
    let members = vec![ProjectId::from("project-a".to_string())];
    let plan = groups::plan_open(&members, &HashSet::new(), |_| Some("/repo".to_string()));
    assert_eq!(plan.steps.len(), 1);
    assert!(plan.steps[0].activate);

    let tree = shell_slots::leaf(members[0].clone());
    let slots: Vec<(ShellSlotId, ProjectId)> = shell_slots::leaves(&tree);
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].1, members[0]);
}
