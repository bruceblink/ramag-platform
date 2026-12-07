//! SQL error feedback uses a bounded scrolling detail region and fixed actions.

use super::*;
use gpui_kit::{ScrollDelta, ScrollEvent, TouchPhase, point};

#[gpui_kit::test]
fn long_sql_error_scrolls_without_moving_retry_or_copy(cx: &mut TestAppContext) {
    cx.update(gpui_kit::component::init);
    let service = Arc::new(ConnectionService::new(
        HashMap::new(),
        Arc::new(NoopStorage),
    ));
    let (tab, cx) = cx.add_window_view(|window, cx| {
        QueryTab::new(
            service,
            "SQL error feedback",
            None,
            SchemaCache::new_shared(),
            ramag_ui::ResultMemoryBudget::default(),
            window,
            cx,
        )
    });

    let message = "数据库查询失败，请检查当前连接和查询上下文。\n".repeat(180);
    for (mode, width, height) in [
        (ramag_ui::Mode::Light, 1024.0, 768.0),
        (ramag_ui::Mode::Dark, 1440.0, 900.0),
    ] {
        cx.update(|_, app| ramag_ui::apply_theme(mode, app));
        cx.simulate_resize(size(px(width), px(height)));
        tab.update(cx, |tab, cx| {
            tab.result.update(cx, |panel, cx| {
                panel.set_state(ResultState::Error(message.clone()), cx);
            });
            cx.notify();
        });
        cx.run_until_parked();

        let error = cx.debug_bounds("sql-result-error").unwrap();
        let actions = cx.debug_bounds("sql-result-error-actions").unwrap();
        let retry = cx.debug_bounds("sql-result-retry").unwrap();
        let copy = cx.debug_bounds("sql-result-copy-error").unwrap();
        let viewport = cx.debug_bounds("sql-result-error-scroll").unwrap();
        let notice = cx.debug_bounds("sql-result-error-notice").unwrap();
        assert!(viewport.size.height > px(0.0));
        assert!(viewport.bottom() <= error.bottom());
        assert!(viewport.right() <= error.right());
        assert!(actions.bottom() <= viewport.origin.y);
        assert!(retry.bottom() <= actions.bottom());
        assert!(copy.bottom() <= actions.bottom());
        assert!(
            notice.size.height > viewport.size.height,
            "long error must exceed the bounded viewport"
        );

        cx.simulate_mouse_move(viewport.center(), None, Modifiers::default());
        cx.run_until_parked();
        cx.simulate_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-240.0))),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        });
        cx.run_until_parked();
        let scrolled = cx.debug_bounds("sql-result-error-notice").unwrap();
        assert!(
            scrolled.origin.y < notice.origin.y,
            "error details must scroll"
        );
        assert_eq!(cx.debug_bounds("sql-result-retry").unwrap(), retry);
        assert_eq!(cx.debug_bounds("sql-result-copy-error").unwrap(), copy);
        tab.read_with(cx, |tab, cx| {
            assert!(matches!(
                tab.result.read(cx).state(),
                ResultState::Error(current) if current == &message
            ));
        });

        // Unmount the error viewport before the next theme/state.
        tab.update(cx, |tab, cx| {
            tab.result.update(cx, |panel, cx| {
                panel.set_state(ResultState::Running, cx);
            });
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("sql-result-error").is_none());
    }
}
