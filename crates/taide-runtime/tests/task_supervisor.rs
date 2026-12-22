use std::future::pending;
use std::time::Duration;

use taide_agent::store::{AgentHooksStore, HooksServerInfo};
use taide_ide::store::IdeStore;
use taide_runtime::TaskSupervisor;
use tokio::sync::oneshot;

#[tokio::test]
async fn 장기_작업은_이름별로_한_번만_등록되고_종료시_취소된다() {
    let supervisor = TaskSupervisor::new(tokio::runtime::Handle::current());
    let (sender, receiver) = oneshot::channel::<()>();

    assert!(supervisor.spawn("agent-poll", async move {
        let _sender = sender;
        pending::<()>().await;
    }));
    assert!(!supervisor.spawn("agent-poll", async {}));
    assert_eq!(supervisor.tracked_count(), 1);

    supervisor.stop_all();

    assert_eq!(supervisor.tracked_count(), 1);
    assert!(tokio::time::timeout(Duration::from_secs(1), receiver).await.unwrap().is_err());
    assert_eq!(supervisor.tracked_count(), 0);
    assert!(!supervisor.spawn("agent-poll", async {}));
    supervisor.stop_all();
}

#[tokio::test]
async fn 완료된_이름별_작업은_같은_이름으로_다시_등록할_수_있다() {
    let supervisor = TaskSupervisor::new(tokio::runtime::Handle::current());
    let (sender, receiver) = oneshot::channel::<()>();

    assert!(supervisor.spawn("boot", async move {
        sender.send(()).expect("완료 신호");
    }));
    receiver.await.expect("첫 작업 완료");
    tokio::time::timeout(Duration::from_secs(1), async {
        while supervisor.tracked_count() > 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("완료 항목 회수");
    assert!(supervisor.spawn("boot", pending()));
    supervisor.stop_all();
}

#[tokio::test]
async fn 반복_작업은_같은_이름으로_각각_추적하고_종료시_취소한다() {
    let supervisor = TaskSupervisor::new(tokio::runtime::Handle::current());
    let (first_sender, first_receiver) = oneshot::channel::<()>();
    let (second_sender, second_receiver) = oneshot::channel::<()>();

    assert!(supervisor.spawn_transient("menu-open-recent", async move {
        let _sender = first_sender;
        pending::<()>().await;
    }));
    assert!(supervisor.spawn_transient("menu-open-recent", async move {
        let _sender = second_sender;
        pending::<()>().await;
    }));
    assert_eq!(supervisor.tracked_count(), 2);

    supervisor.stop_all();
    assert_eq!(supervisor.tracked_count(), 2);
    assert!(tokio::time::timeout(Duration::from_secs(1), first_receiver).await.unwrap().is_err());
    assert!(tokio::time::timeout(Duration::from_secs(1), second_receiver)
        .await
        .unwrap()
        .is_err());
    assert_eq!(supervisor.tracked_count(), 0);
    assert!(!supervisor.spawn_transient("menu-open-recent", async {}));
}

#[tokio::test]
async fn 완료된_반복_작업은_추적_목록에서_회수된다() {
    let supervisor = TaskSupervisor::new(tokio::runtime::Handle::current());
    let (sender, receiver) = oneshot::channel::<()>();

    assert!(supervisor.spawn_transient("menu-clear-recent", async move {
        sender.send(()).expect("완료 신호");
    }));
    receiver.await.expect("반복 작업 완료");
    tokio::time::timeout(Duration::from_secs(1), async {
        while supervisor.tracked_count() > 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("반복 작업 회수");
}

#[tokio::test]
async fn 반환된_작업_핸들은_감독자_종료에_함께_취소된다() {
    let supervisor = TaskSupervisor::new(tokio::runtime::Handle::current());
    let (sender, receiver) = oneshot::channel::<()>();
    let handle = supervisor
        .spawn_transient_handle("server", async move {
            let _sender = sender;
            pending::<()>().await;
        })
        .expect("작업 핸들");

    assert_eq!(supervisor.tracked_count(), 1);
    supervisor.stop_all();

    assert!(handle.await.unwrap_err().is_cancelled());
    assert!(receiver.await.is_err());
    assert!(supervisor.spawn_transient_handle("server", async {}).is_none());
}

#[tokio::test]
async fn 반환된_작업_핸들의_완료와_직접_취소는_추적에서_회수된다() {
    let supervisor = TaskSupervisor::new(tokio::runtime::Handle::current());
    let completed = supervisor.spawn_transient_handle("server", async {}).expect("완료 작업 핸들");

    completed.await.expect("작업 완료");
    assert_eq!(supervisor.tracked_count(), 0);

    let pending = supervisor.spawn_transient_handle("server", pending()).expect("대기 작업 핸들");
    pending.abort();
    assert!(pending.await.unwrap_err().is_cancelled());
    assert_eq!(supervisor.tracked_count(), 0);
}

#[test]
fn 종료_drain은_작업_설치_프로세스_터미널_순서로_기다린_뒤_완료를_알린다() {
    let coordinator = include_str!("../src/exit_drain.rs");
    let direct = coordinator.split_once("pub async fn wait_for_direct_exit(").unwrap().1;
    assert!(direct.contains("Self::wait_for_owned_resources("));
    let tasks = coordinator.find("tasks.shutdown().await").unwrap();
    let slots = coordinator.find("installs.wait_for_idle().await").unwrap();
    let processes = coordinator.find("processes.wait_for_idle().await").unwrap();
    let terminals = coordinator.find("terminals.wait_for_idle().await").unwrap();
    let ready = coordinator.find("ready.store(true, Ordering::Release)").unwrap();
    let exit = coordinator.find("on_ready();").unwrap();
    assert!(tasks < slots && slots < processes && processes < terminals && terminals < ready && ready < exit);
}

#[tokio::test]
async fn hook_서버_중복_시작은_먼저_등록한_핸들을_유지한다() {
    let store = AgentHooksStore::default();
    let (first_sender, first_receiver) = oneshot::channel::<()>();
    let (second_sender, second_receiver) = oneshot::channel::<()>();
    let first_handle = tokio::spawn(async move {
        let _sender = first_sender;
        pending::<()>().await;
    });
    let second_handle = tokio::spawn(async move {
        let _sender = second_sender;
        pending::<()>().await;
    });

    let first = store.set_server(
        HooksServerInfo {
            port: 1,
            token: "first".to_string(),
        },
        first_handle,
    );
    let second = store.set_server(
        HooksServerInfo {
            port: 1,
            token: "second".to_string(),
        },
        second_handle,
    );

    assert_eq!(first.token, "first");
    assert_eq!(second.token, "first");
    assert_eq!(store.server_info().expect("기존 서버 정보").token, "first");
    assert!(tokio::time::timeout(Duration::from_secs(1), second_receiver)
        .await
        .unwrap()
        .is_err());
    store.take_server().expect("기존 서버 핸들").abort();
    assert!(tokio::time::timeout(Duration::from_secs(1), first_receiver).await.unwrap().is_err());
}

#[tokio::test]
async fn ide_서버_중복_시작은_기존_핸들과_lockfile_상태를_유지한다() {
    const FIRST_PORT: u32 = 1;
    const SECOND_PORT: u32 = 2;

    let store = IdeStore::default();
    let (first_sender, first_receiver) = oneshot::channel::<()>();
    let (second_sender, second_receiver) = oneshot::channel::<()>();
    let first_handle = tokio::spawn(async move {
        let _sender = first_sender;
        pending::<()>().await;
    });
    let second_handle = tokio::spawn(async move {
        let _sender = second_sender;
        pending::<()>().await;
    });
    let dir = std::path::PathBuf::from("/tmp/ide");

    assert!(store
        .mark_started(FIRST_PORT, "first".to_string(), dir.clone(), first_handle)
        .is_some());
    assert!(store
        .mark_started(SECOND_PORT, "second".to_string(), dir.clone(), second_handle)
        .is_none());
    assert_eq!(store.status().port, FIRST_PORT);
    assert_eq!(store.lockfile_context(), Some((FIRST_PORT, "first".to_string(), dir)));
    assert!(tokio::time::timeout(Duration::from_secs(1), second_receiver)
        .await
        .unwrap()
        .is_err());

    store
        .take_shutdown_state()
        .expect("기존 서버 상태")
        .server_handle
        .expect("기존 서버 핸들")
        .abort();
    assert!(tokio::time::timeout(Duration::from_secs(1), first_receiver).await.unwrap().is_err());
}

#[tokio::test]
async fn ide_저장소는_종료_후_연결_등록을_취소한다() {
    const IDE_PORT: u32 = 1;

    let store = IdeStore::default();
    assert!(store
        .mark_started(
            IDE_PORT,
            "token".to_string(),
            std::path::PathBuf::from("/tmp/ide"),
            tokio::spawn(async {}),
        )
        .is_some());
    let (active_sender, active_receiver) = oneshot::channel::<()>();
    let active_handle = tokio::spawn(async move {
        let _sender = active_sender;
        pending::<()>().await;
    });
    assert!(store.register_connection(active_handle));

    let shutdown = store.take_shutdown_state().expect("IDE 서버 상태");
    for handle in shutdown.connection_handles {
        handle.abort();
    }
    assert!(tokio::time::timeout(Duration::from_secs(1), active_receiver)
        .await
        .unwrap()
        .is_err());

    let (sender, receiver) = oneshot::channel::<()>();
    let handle = tokio::spawn(async move {
        let _sender = sender;
        pending::<()>().await;
    });

    assert!(!store.register_connection(handle));
    assert!(tokio::time::timeout(Duration::from_secs(1), receiver).await.unwrap().is_err());
}
