use hash_atlas::sim;

// Android's embedded module and the linked web core must make the same
// decisions: device throughput must never become extra mining power.
#[test]
fn interpreted_and_linked_cores_find_the_same_blocks_and_resume() {
    let mut embedded = sim::Core::new(include_bytes!("../android/assets/core.wasm")).unwrap();
    let mut params = [0.0; sim::PARAM_COUNT];
    params[sim::P_PLAYER_HS] = 0.48e15;
    params[sim::P_NET_BASE_HS] = 0.52e15;
    params[sim::P_TARGET_S] = 600.0;
    params[sim::P_WINDOW] = 2016.0;
    params[sim::P_SUBSIDY_ON] = 1.0;
    params[sim::P_FEE_BONUS] = 1.0;
    params[sim::P_LAT_ME] = 2.0;
    params[sim::P_LAT_POOL] = 2.0;
    embedded.reset(12345);
    atlas_core::reset(12345, 0);
    for (i, v) in params.iter().enumerate() {
        embedded.set_param(i, *v);
    }
    embedded.flush_params();
    unsafe { std::ptr::copy_nonoverlapping(params.as_ptr(), atlas_core::params_ptr(), params.len()); }
    let difficulty = 1e15 * 600.0 / sim::TWO_32;
    embedded.set_chain(209_900, difficulty, 0.0);
    atlas_core::set_chain(209_900.0, difficulty, 0.0);
    for dt in [0.016, 17.0, 600.0, 60_000.0, 60_000.0] {
        assert_eq!(embedded.advance(dt), atlas_core::advance(dt));
        for field in [1, 3, 4, 5, 6, 7, 8, 10] {
            assert_eq!(embedded.get(field), atlas_core::get(field), "field {field}");
        }
        let saved = embedded.state_bytes();
        assert!(embedded.load_state(&saved));
        assert_eq!(embedded.state_bytes(), saved, "reload must not rescale the attempt clock again");
    }
    assert!(embedded.height() > 210_000);
}
