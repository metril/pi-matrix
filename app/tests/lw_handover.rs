//! A converted world takes over only when its tables are built. Its own binary: `ASYNC_INIT` is
//! process-global and the unit tests need it off.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pi_matrix::lw::director::Director;
use pi_matrix::lw::world::ASYNC_INIT;
use pi_matrix::lw::{LwControl, LwInputs, LwMode, LwPlaylist, TimeStatus, Wall};
use pi_matrix::models::LwSettings;
use pi_matrix::pages::LocalTime;
use pi_matrix::render::Frame;

const HOME: LwMode = LwMode::Playlist(LwPlaylist::Home);

/// A converted world's placeholder sky: every row between the overlays is one colour.
fn plain(f: &Frame) -> bool {
    f.px.chunks(128)
        .skip(32)
        .take(18)
        .all(|row| row.iter().all(|p| *p == row[0]))
}

#[test]
fn the_old_world_stays_until_the_converted_one_is_ready() {
    ASYNC_INIT.store(true, Ordering::Relaxed);
    let wall = Wall {
        utc_s: 1_800_000_000.0,
        local: LocalTime {
            year: 2026,
            month: 6,
            day: 17,
            weekday: 3,
            hour: 12,
            minute: 0,
            second: 5,
        },
    };
    let mut inp = LwInputs {
        settings: LwSettings::default(),
        data: Arc::default(),
        rev: 1,
        time: TimeStatus {
            synced: true,
            ..Default::default()
        },
        control: None,
        paused: false,
        paused_until: None,
        show_until: None,
    };
    let (mut d, mut f) = (Director::new(), Frame::blank());
    let t0 = Instant::now();
    d.render(t0, wall, &inp, &HOME, &mut f);
    inp.control = Some((
        1,
        LwControl::Show {
            scene: "weather".into(),
            hold_s: 600,
            world: Some("geyserbasin".into()),
            sky: None,
            tod: None,
        },
    ));
    // Past the dissolve in scene time, long before the build can be done in real time.
    for k in 1..=8 {
        d.render(
            t0 + Duration::from_millis(100 * k),
            wall,
            &inp,
            &HOME,
            &mut f,
        );
        assert!(!plain(&f), "plain sky at frame {k}");
    }
    assert_eq!(d.status().world.as_deref(), Some("skyline"));
    for k in 9.. {
        let now = t0 + Duration::from_millis(100 * k);
        d.render(now, wall, &inp, &HOME, &mut f);
        assert!(!plain(&f), "plain sky at frame {k}");
        if d.status().world.as_deref() == Some("geyserbasin") {
            break;
        }
        assert!(k < 600, "never ready");
        // the director's clock takes 100 ms steps, the build runs in real time
        std::thread::sleep(Duration::from_millis(100));
    }
    for k in 0..10 {
        d.render(t0 + Duration::from_secs(61 + k), wall, &inp, &HOME, &mut f);
        assert!(!plain(&f));
    }
}
