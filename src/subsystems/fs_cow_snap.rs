use core::time::Duration;

#[derive(Copy, Clone)]
struct Snapshot {
    id: u8,
    root_lba: u64,
    timestamp: Duration,
    create: bool,
    find: bool,
}

impl Snapshot {
    const fn new(id: u8, root_lba: u64, create: bool, find: bool) -> Self {
        Snapshot {
            id,
            root_lba,
            timestamp: Duration::new(0, 0),
            create,
            find,
        }
    }
}

const SNAPSHOT_COUNT: usize = 8;
static mut SNAPSHOT_TABLE: [Snapshot; SNAPSHOT_COUNT] = [Snapshot::new(0, 0, false, false); SNAPSHOT_COUNT];

fn create_snapshot(id: u8, root_lba: u64) {
    unsafe {
        for snap in SNAPSHOT_TABLE.iter_mut() {
            if !snap.create {
                snap.id = id;
                snap.root_lba = root_lba;
                snap.timestamp = Duration::new(0, 0);
                snap.create = true;
                snap.find = true;
                return;
            }
        }
    }
}

fn find_snapshot(id: u8) -> Option<&'static Snapshot> {
    unsafe {
        SNAPSHOT_TABLE.iter().find(|snap| snap.id == id && snap.find)
    }
}
