use emuweave_core::lab::{Lab, SEED};
use std::{fs, io};

#[test]
fn two_seeded_devices_and_an_empty_remote() -> io::Result<()> {
    let lab = Lab::new()?;
    for dir in [&lab.device_a, &lab.device_b, &lab.remote] {
        assert!(dir.starts_with(lab.root.path()));
    }
    assert_eq!(fs::read(lab.device_a.join("slot.txt"))?, SEED);
    assert_eq!(fs::read(lab.device_b.join("slot.txt"))?, SEED);
    assert!(fs::read_dir(lab.remote)?.next().is_none());
    Ok(())
}

#[test]
fn writes_and_cleanup_are_isolated() -> io::Result<()> {
    let first = Lab::new()?;
    let second = Lab::new()?;
    let root = first.root.path().to_owned();
    assert_ne!(root, second.root.path());

    fs::write(first.device_a.join("slot.txt"), b"checkpoint 2")?;
    fs::write(first.remote.join("object"), b"remote only")?;
    assert_eq!(fs::read(first.device_b.join("slot.txt"))?, SEED);
    assert!(!first.device_a.join("object").try_exists()?);
    assert!(!second.remote.join("object").try_exists()?);

    drop(first);
    assert!(!root.try_exists()?);
    assert_eq!(fs::read(second.device_a.join("slot.txt"))?, SEED);
    Ok(())
}
