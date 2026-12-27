use super::*;
#[test]
fn theme_and_tabs_respond_to_clicks() {
    let ctx = Context::default();
    theme::set(&ctx, false);
    let mut app = App::default();
    let frame = |app: &mut App, events| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(940., 690.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.render(ctx));
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    for pos in [pos2(870., 34.), pos2(640., 158.)] {
        frame(&mut app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                &mut app,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
    }
    assert!(app.dark && ctx.style().visuals.dark_mode);
    assert_eq!(app.tab, 1);
}
