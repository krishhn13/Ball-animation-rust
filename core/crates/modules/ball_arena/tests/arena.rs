use ball_arena::{
    arena_load, arena_pause, arena_reset, arena_resume, arena_set_max_balls, arena_start, arena_tick, history_views, ArenaStore,
    BenchmarksStore, benchmarks_clear_history, benchmarks_compare, benchmarks_select_left, benchmarks_select_preset,
    benchmarks_select_right, benchmarks_set_duration, benchmarks_set_seed, benchmarks_start, benchmarks_tick,
};

#[test]
fn default_load_is_idle_with_one_hundred_balls() {
    let state = arena_load(None);
    assert_eq!(state.status, "idle");
    assert_eq!(state.initialBalls, 100);
    assert_eq!(state.activeBalls, 100);
    assert_eq!(state.maxBalls, 10_000);
    assert!(state.trails);
}

#[test]
fn invalid_stored_config_falls_back_to_defaults() {
    let state = arena_load(Some("{".into()));
    assert!(state.configError);
    assert_eq!(state.initialBalls, 100);
}

#[test]
fn start_pause_resume_reset_lifecycle() {
    let mut store = ArenaStore::new(None);
    store.dispatch(arena_start());
    assert_eq!(store.state().status, "running");
    for _ in 0..30 {
        store.dispatch(arena_tick(16.0, 16.0));
    }
    let runtime = store.state().runtimeMs;
    assert!(runtime > 0.0);
    store.dispatch(arena_pause());
    store.dispatch(arena_tick(16.0, 16.0));
    assert_eq!(store.state().status, "paused");
    assert_eq!(store.state().runtimeMs, runtime);
    store.dispatch(arena_resume());
    store.dispatch(arena_tick(16.0, 16.0));
    assert!(store.state().runtimeMs > runtime);
    store.dispatch(arena_reset());
    assert_eq!(store.state().status, "idle");
    assert_eq!(store.state().activeBalls, 100);
    assert_eq!(store.state().wallCollisions, 0);
}

#[test]
fn invalid_max_balls_are_rejected() {
    let mut store = ArenaStore::new(None);
    store.dispatch(arena_set_max_balls(50_000));
    assert!(store.state().configError);
    assert_eq!(store.state().maxBalls, 10_000);
}

#[test]
fn wall_duplication_increases_ball_count() {
    let mut store = ArenaStore::new(None);
    store.dispatch(arena_start());
    for _ in 0..240 {
        store.dispatch(arena_tick(16.0, 16.0));
    }
    assert!(store.state().wallCollisions > 0);
    assert!(store.state().activeBalls > 100);
    assert!(store.state().totalCreated > 100);
}

#[test]
fn same_seed_replays_the_same_run() {
    let mut a = ArenaStore::new(None);
    let mut b = ArenaStore::new(None);
    a.dispatch(arena_start());
    b.dispatch(arena_start());
    for _ in 0..60 {
        a.dispatch(arena_tick(16.0, 16.0));
        b.dispatch(arena_tick(16.0, 16.0));
    }
    assert_eq!(a.state().activeBalls, b.state().activeBalls);
    assert_eq!(a.state().wallCollisions, b.state().wallCollisions);
    assert_eq!(a.state().totalCreated, b.state().totalCreated);
}

#[test]
fn present_frame_is_packed() {
    let mut store = ArenaStore::new(None);
    let effects = store.dispatch(arena_tick(16.0, 16.0));
    let packed = effects.iter().find_map(|effect| match effect {
        ball_arena::ArenaEffect::PresentFrame { packed } => Some(packed),
        _ => None,
    });
    let packed: Vec<f64> = serde_json::from_str(packed.expect("frame")).expect("json");
    assert!(packed.len() >= 7);
    assert_eq!(packed[0] as i32, 100);
}

#[test]
fn load_cases_step_without_panicking() {
    for count in [100, 500, 1_000, 5_000, 10_000] {
        let json = format!(
            "{{\"initialBalls\":{count},\"ballSpeed\":180.0,\"ballRadius\":6.0,\"maxBalls\":10000,\"duplication\":0,\"trails\":false,\"glow\":false,\"ballCollisions\":false,\"wallDuplication\":false,\"seed\":1}}"
        );
        let mut store = ArenaStore::new(Some(json));
        store.dispatch(arena_start());
        store.dispatch(arena_tick(16.0, 16.0));
        assert_eq!(store.state().activeBalls, count);
    }
}

#[test]
fn invalid_benchmark_duration_is_rejected() {
    let mut store = BenchmarksStore::new(None);
    store.dispatch(benchmarks_set_duration(1.0));
    assert!(store.state().configError);
}

#[test]
fn light_benchmark_completes_and_records_history() {
    let mut store = BenchmarksStore::new(None);
    store.dispatch(benchmarks_select_preset("light".into()));
    store.dispatch(benchmarks_set_duration(3.0));
    store.dispatch(benchmarks_start());
    for _ in 0..200 {
        store.dispatch(benchmarks_tick(16.0, 16.0));
        if store.state().status == "idle" && store.state().history != "[]" {
            break;
        }
    }
    let history = history_views(&store.state().history);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].initialBalls, 100);
}

#[test]
fn history_round_trips_through_stored_json() {
    let encoded = {
        let mut again = BenchmarksStore::new(None);
        again.dispatch(benchmarks_select_preset("light".into()));
        again.dispatch(benchmarks_set_duration(3.0));
        again.dispatch(benchmarks_start());
        let mut saved = None;
        for _ in 0..200 {
            let effects = again.dispatch(benchmarks_tick(16.0, 16.0));
            for effect in effects {
                if let ball_arena::BenchmarkEffect::PersistHistory { json } = effect {
                    saved = Some(json);
                }
            }
            if saved.is_some() {
                break;
            }
        }
        saved.expect("history json")
    };
    let restored = BenchmarksStore::new(Some(encoded));
    assert_eq!(history_views(&restored.state().history).len(), 1);
    assert!(restored.state().reportJson.contains("peakBalls"));
    assert!(restored.state().reportJson.contains("avgFps"));
}

#[test]
fn matching_runs_compare_and_mismatched_seeds_do_not() {
    let mut store = BenchmarksStore::new(None);
    store.dispatch(benchmarks_select_preset("light".into()));
    store.dispatch(benchmarks_set_duration(3.0));
    store.dispatch(benchmarks_start());
    for _ in 0..200 {
        store.dispatch(benchmarks_tick(16.0, 16.0));
        if history_views(&store.state().history).len() == 1 && store.state().status == "idle" {
            break;
        }
    }
    store.dispatch(benchmarks_start());
    for _ in 0..200 {
        store.dispatch(benchmarks_tick(16.0, 16.0));
        if history_views(&store.state().history).len() == 2 && store.state().status == "idle" {
            break;
        }
    }
    let history = history_views(&store.state().history);
    store.dispatch(benchmarks_select_left(history[1].id.clone()));
    store.dispatch(benchmarks_select_right(history[0].id.clone()));
    store.dispatch(benchmarks_compare());
    assert!(store.state().comparable);

    store.dispatch(benchmarks_set_seed(99));
    store.dispatch(benchmarks_start());
    for _ in 0..200 {
        store.dispatch(benchmarks_tick(16.0, 16.0));
        if history_views(&store.state().history).len() == 3 && store.state().status == "idle" {
            break;
        }
    }
    let history = history_views(&store.state().history);
    store.dispatch(benchmarks_select_left(history[1].id.clone()));
    store.dispatch(benchmarks_select_right(history[0].id.clone()));
    store.dispatch(benchmarks_compare());
    assert!(!store.state().comparable);
}

#[test]
fn clear_history_empties_the_list() {
    let mut store = BenchmarksStore::new(None);
    store.dispatch(benchmarks_select_preset("light".into()));
    store.dispatch(benchmarks_set_duration(3.0));
    store.dispatch(benchmarks_start());
    for _ in 0..200 {
        store.dispatch(benchmarks_tick(16.0, 16.0));
        if store.state().history != "[]" {
            break;
        }
    }
    store.dispatch(benchmarks_clear_history());
    assert_eq!(store.state().history, "[]");
}
