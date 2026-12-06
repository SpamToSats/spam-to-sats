use hash_atlas::{attack, data::*, game::*};

const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");
const T: i64 = 1_800_000_000_000;

fn farm(name: &str) -> Game {
    let dir =
        std::env::temp_dir().join(format!("spam-attack-custom-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::open(dir.to_str().unwrap(), "en", WASM, T).unwrap();
    g.s.hw[6] = 300;
    g.s.power = POWER.len() - 1;
    g.enter_era(era_index("segwit").unwrap(), T);
    g.s.ms_done.push("attack51".into());
    g.era_card_seen = true;
    g.away = None;
    g.page = Page::Attack;
    g.s.wallet = 100_000 * 100_000_000;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g.apply_params();
    g
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= expected.abs().max(1.0) * 1e-10,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn custom_allocation_drives_bch_and_reduces_bitcoin_by_the_same_amount() {
    let mut g = farm("allocation");
    let whole_farm = g.rig_rate();
    let honest = attack::honest_hs(&mut g);
    assert!(attack::select_slider(
        &mut g,
        attack::slider_position(0.037)
    ));
    close(g.attack.f, 0.037);
    assert!(attack::start(&mut g, 0, T));
    close(g.attack.hs.0, whole_farm * 0.037);
    close(g.attack.hs.1, honest);
    close(
        g.attack.q,
        whole_farm * 0.037 / (whole_farm * 0.037 + honest),
    );
    close(g.rig_rate(), whole_farm * 0.963);
    assert!(g.attack.forgone_per_s > 0.0);

    attack::abort(&mut g, T + 1);
    close(g.rig_rate(), whole_farm);
    attack::press(&mut g, "atk:again", T + 2);
    close(g.attack.f, 0.037);
    for (i, fraction) in attack::REDIRECT.iter().copied().enumerate() {
        attack::press(&mut g, &format!("atk:f:{i}"), T + 3);
        close(g.attack.f, fraction);
    }
}

#[test]
fn slider_handles_tiny_allocations_bounds_and_running_lock() {
    let mut g = farm("slider");
    assert!(attack::select_slider(
        &mut g,
        attack::slider_position(0.00005)
    ));
    close(g.attack.f, 0.00005);
    let before = g.attack.f;
    for position in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!attack::select_slider(&mut g, position));
        close(g.attack.f, before);
    }
    assert!(attack::select_slider(&mut g, -1.0));
    close(g.attack.f, 0.0);
    assert!(
        !attack::start(&mut g, 0, T),
        "zero allocation cannot attack"
    );
    assert!(attack::select_slider(&mut g, 2.0));
    close(g.attack.f, 1.0);

    let wallet = g.s.wallet;
    for fraction in [-0.1, 0.0, 1.01, f64::NAN, f64::INFINITY] {
        g.attack.f = fraction;
        assert!(!attack::start(&mut g, 0, T));
        assert_eq!(
            g.s.wallet, wallet,
            "invalid allocation must not spend the deposit"
        );
        assert_eq!(g.s.attack_stake, 0);
    }
    g.attack.f = 0.234;
    assert!(attack::start(&mut g, 0, T));
    assert!(!attack::select_slider(&mut g, 0.8));
    for id in ["atk:f:0", "atk:f:3", "atk:minority", "atk:less", "atk:more"] {
        attack::press(&mut g, id, T + 1);
        close(g.attack.f, 0.234);
    }
}

#[test]
fn minority_shortcut_targets_bch_share_instead_of_farm_share() {
    let mut g = farm("minority-target");
    attack::press(&mut g, "atk:minority", T);
    let fraction = g.attack.f;
    assert!(
        (fraction - 0.4).abs() > 0.01,
        "fixture must distinguish the two percentages"
    );
    close(attack::share_on_bch(&mut g, fraction), 0.4);
    assert!(attack::start(&mut g, 0, T));
    close(g.attack.q, 0.4);

    let mut small = farm("minority-unreachable");
    small.s.hw[6] = 1;
    small.apply_params();
    assert!(attack::share_on_bch(&mut small, 1.0) < 0.4);
    let before = small.attack.f;
    assert_eq!(attack::press(&mut small, "atk:minority", T), "deny");
    close(small.attack.f, before);
}

#[test]
fn minority_achievement_uses_peak_effective_hashrate_including_boost() {
    for (name, share, eligible) in [("minority-40", 0.4, true), ("majority-boost", 0.49, false)] {
        let mut g = farm(name);
        let honest = attack::honest_hs(&mut g);
        g.attack.f = share * honest / ((1.0 - share) * g.rig_rate());
        assert!(attack::start(&mut g, 0, T));
        for _ in 0..10 {
            attack::press(&mut g, "atk:tap", T);
        }
        attack::tick(&mut g, T + 1);
        assert_eq!(g.attack.peak_q < 0.5, eligible);

        // Fix the block-finding sequence to test the award, not random luck.
        let need = g.attack.need;
        let net = g.attack.net.as_mut().unwrap();
        net.set_rates(&[0.0; 4]);
        for _ in 0..need {
            net.mine(1);
        }
        for _ in 0..need + 2 {
            net.mine(0);
        }
        g.attack.public = need;
        g.attack.secret = need + 2;
        g.attack.credited = true;
        assert!(attack::publish(&mut g, T + 1));
        attack::tick(&mut g, T + 5_001);
        attack::tick(&mut g, T + 10_001);
        assert_eq!(g.attack.phase, attack::Phase::Won);
        assert_eq!(
            g.s.attack_flags.iter().any(|id| id == "minority"),
            eligible,
            "starting below 50% is insufficient if the boost crossed it"
        );
    }
}
