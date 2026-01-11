use std::time::{SystemTime, UNIX_EPOCH};

mod model;

pub use model::*;

fn simple_random() -> u16 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Get sys time error");
    let sec = duration.as_secs();

    (sec % 65535) as u16
}
