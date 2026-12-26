use gpui_kit::{
    component::{
        WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputState},
        v_flex,
    },
    *,
};

pub(crate) fn dialog_submit<T: 'static, F>(
    input: &Entity<InputState>,
    window: &mut Window,
    cx: &mut Context<T>,
    submit: F,
) -> impl Fn(&mut Window, &mut App) + Clone + 'static + use<T, F>
where
    F: Fn(&mut T, SharedString, &mut Window, &mut Context<T>) + Clone + 'static,
{
    use gpui_kit::component::input::InputEvent;
    cx.subscribe_in(input, window, {
        let submit = submit.clone();
        move |this, input, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                submit(this, input.read(cx).value(), window, cx);
            }
        }
    })
    .detach();
    let focus = input.focus_handle(cx);
    window.defer(cx, move |window, cx| focus.focus(window, cx));
    let owner = cx.weak_entity();
    let field = input.clone();
    move |window, cx| {
        let value = field.read(cx).value();
        _ = owner.update(cx, |this, cx| submit(this, value, window, cx));
    }
}

pub(crate) fn text_prompt<T: 'static>(
    input: Entity<InputState>,
    title: &'static str,
    label: &'static str,
    action: &'static str,
    window: &mut Window,
    cx: &mut Context<T>,
    submit: impl Fn(&mut T, SharedString, &mut Window, &mut Context<T>) + Clone + 'static,
) {
    let submit = dialog_submit(&input, window, cx, submit);
    window.open_dialog(cx, move |dialog, _, _| {
        let input = input.clone();
        let submit = submit.clone();
        dialog
            .title(title)
            .w(px(360.))
            .content(move |content, _, _| {
                let submit = submit.clone();
                content.child(
                    v_flex()
                        .gap_3()
                        .p_4()
                        .child(Input::new(&input).aria_label(label))
                        .child(
                            h_flex()
                                .justify_end()
                                .gap_2()
                                .child(
                                    Button::new("prompt-cancel")
                                        .outline()
                                        .label("Cancel")
                                        .on_click(|_, window, cx| window.close_dialog(cx)),
                                )
                                .child(
                                    Button::new("prompt-submit")
                                        .primary()
                                        .label(action)
                                        .on_click(move |_, window, cx| submit(window, cx)),
                                ),
                        ),
                )
            })
    });
}
