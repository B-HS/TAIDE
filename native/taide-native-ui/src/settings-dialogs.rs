use super::*;
use crate::ui_dialog::{self, AlertChoice, Variant};
pub(super) use crate::ui_dialog::{Focus, Returning, Size, settle};

pub(super) struct Alert {
    pub(super) title: String,
    pub(super) description: String,
    pub(super) action: String,
    pub(super) is_destructive: bool,
    pub(super) size: Size,
    pub(super) alternative: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Cancel,
    Alternative,
    Confirm,
}

/// Draws a Radix-style alert dialog: only Escape or a button closes it, and the action closes it at
/// once.
pub(super) fn alert(
    ui: &Ui,
    id: Id,
    focus: &mut Focus,
    alert: &Alert,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    _output: &mut Output,
) -> Option<Choice> {
    let cancel = alert
        .alternative
        .clone()
        .unwrap_or_else(|| message(locale, "common.cancel", &[]));
    let variant = if alert.is_destructive {
        Variant::Destructive
    } else {
        Variant::Default
    };
    let actions = [(alert.action.as_str(), variant)];
    let shown = ui_dialog::alert(
        ui.ctx(),
        id,
        focus,
        &ui_dialog::Alert {
            title: &alert.title,
            description: &alert.description,
            cancel: &cancel,
            actions: &actions,
            size: alert.size,
        },
        &appearance.tokens,
        ui.is_enabled(),
        |_cancel, _actions| {
            #[cfg(any(test, feature = "inspection"))]
            {
                _output
                    .traces
                    .push(Trace::capture("settings.dialog.cancel", _cancel));
                for confirm in _actions {
                    _output
                        .traces
                        .push(Trace::capture("settings.dialog.confirm", confirm));
                }
            }
        },
    );
    shown.choice.map(|choice| match choice {
        AlertChoice::Cancel if alert.alternative.is_some() => Choice::Alternative,
        AlertChoice::Cancel | AlertChoice::Escape => Choice::Cancel,
        AlertChoice::Action(_) => Choice::Confirm,
    })
}

/// Draws a Radix-style dialog with a corner close button and a footer Close; Escape outside an IME
/// composition and a click outside close it. Returns the content result and whether the dialog
/// closes.
pub(super) fn dialog<R>(
    ui: &Ui,
    id: Id,
    focus: &mut Focus,
    title: &str,
    description: &str,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
    content: impl FnOnce(&mut Ui, &mut Vec<Id>, &mut Output) -> R,
) -> (R, bool) {
    let close_label = message(locale, "common.close", &[]);
    #[cfg(any(test, feature = "inspection"))]
    let mut close_traces = Vec::new();
    let shown = ui_dialog::dialog(
        ui.ctx(),
        id,
        focus,
        ui_dialog::DialogFrame {
            dialog: &ui_dialog::Dialog {
                title,
                description: Some(description),
                close_label: &close_label,
                show_close: true,
                footer_close: true,
                max_width: ui_dialog::DEFAULT_WIDTH,
            },
            tokens: &appearance.tokens,
            enabled: ui.is_enabled(),
        },
        |ui, order| content(ui, order, output),
        |_footer, _corner| {
            #[cfg(any(test, feature = "inspection"))]
            for (key, close) in [
                ("settings.dialog.close", _footer),
                ("settings.dialog.corner", _corner),
            ] {
                close_traces.extend(close.map(|close| Trace::capture(key, close)));
            }
        },
    );
    #[cfg(any(test, feature = "inspection"))]
    output.traces.append(&mut close_traces);
    (shown.inner, shown.close)
}
