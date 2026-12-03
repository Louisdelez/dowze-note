//! Instance unique dans un même processus : deux ouvertures du verrou se comportent comme
//! deux processus (verrous `flock` / `LockFileEx` par descripteur).

use std::time::Duration;

use dowze_note_sys::instance::{acquire_with, Instance, InstanceConfig};
use dowze_note_sys::launch::{LaunchItem, LaunchSource};
use dowze_note_sys::{EventSink, SysEvent};

#[test]
fn second_launch_forwards_args_to_primary() {
    let config = InstanceConfig {
        name: format!("dowze-note-sys-test-{}", std::process::id()),
        dir: std::env::temp_dir(),
        url_scheme: "dowze-note".into(),
    };
    let Instance::Primary(primary) = acquire_with(&config, &[]).unwrap() else { panic!("première instance attendue") };
    let (sink, rx) = EventSink::channel();
    let guard = primary.listen(sink);

    let args = vec!["dowze-note://note/0123456789abcdefgh".to_string(), "--opened-at-login".to_string()];
    assert!(matches!(acquire_with(&config, &args).unwrap(), Instance::Secondary));
    let SysEvent::Launch(req) = rx.recv_timeout(Duration::from_secs(5)).unwrap() else { panic!() };
    assert_eq!(req.source, LaunchSource::SecondInstance);
    assert!(req.opened_at_login);
    assert!(matches!(&req.items[..], [LaunchItem::Note(n)] if n.id == "0123456789abcdefgh"));

    // Activation seule (aucun argument).
    assert!(matches!(acquire_with(&config, &[]).unwrap(), Instance::Secondary));
    let SysEvent::Launch(req) = rx.recv_timeout(Duration::from_secs(5)).unwrap() else { panic!() };
    assert!(req.is_activation_only());

    // L'instance principale partie, la suivante prend la place (socket orpheline récupérée).
    drop(guard);
    let last = acquire_with(&config, &[]).unwrap();
    assert!(matches!(last, Instance::Primary(_)));
    drop(last);
    let _ = std::fs::remove_file(config.dir.join(format!("{}.lock", config.name)));
    let _ = std::fs::remove_file(config.dir.join(format!("{}.sock", config.name)));
}
