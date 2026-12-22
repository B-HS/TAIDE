use std::collections::HashMap;

use taide_model::system::SystemUsageProcessKind;
use taide_system::service;

#[test]
fn 앱_프로세스의_cpu는_코어_수로_나눈다() {
    let records = [service::ProcessRecord {
        pid: 1,
        parent_pid: None,
        name: "taide".to_string(),
        cpu_usage: 50.0,
        memory: 100,
        has_previous_cpu_sample: true,
    }];
    let processes = service::build_usage_processes(&records, 1, "TAIDE", &HashMap::new(), 2);
    assert_eq!(processes[0].kind, SystemUsageProcessKind::App);
    assert_eq!(processes[0].cpu_percent, Some(25.0));
}
