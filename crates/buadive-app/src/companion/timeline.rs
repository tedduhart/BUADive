use super::*;

pub(super) fn composer(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let mic_skin = if s.voice_ui.listening {
        ButtonSkin::for_variant(k, ButtonVariant::Neutral)
            .fill(success_color().alpha(0.12)).ink(success_color()).icon(success_color())
    } else {
        ButtonSkin::for_variant(k, ButtonVariant::GhostMuted).icon(text_muted()).ink(text_muted())
    };

    let input = TextInput::new(&s.goal_edit)
        .width(None)
        .height(38.).plain().text_style(inter_style(15., 440.).lh(22.))
        .placeholder(buadive_core::es::tr(if s.live_status.running { "Add a correction…" } else { "Describe a task…" }))
        .on_edit(|s: &mut CompanionState| &mut s.goal_edit)
        .on_change(|s: &mut CompanionState, _| s.handle_goal_changed())
        .on_submit(|s: &mut CompanionState, _| s.submit_goal())
        .label(buadive_core::es::tr("Command prompt"))
        .build(k);

    let action = if s.live_status.running { "Send" } else { "Run" };
    let run_btn = IconButton::new(&ICON_RUN)
        .control_size(ControlSize::ExtraLarge)
        .side(38.)
        .skin(ButtonSkin::for_variant(k, ButtonVariant::Contrast).icon(k.c.icon_contrast))
        .label(action)
        .help(action)
        .on_press(|s: &mut CompanionState| s.submit_goal())
        .build(k)
        .radius(19.)
        .key("btn-run");

    let voice = if s.voice_ui.listening { "Listening" } else { "Voice" };
    let mic_btn = if stack {
        IconButton::new(&ICON_MIC)
            .control_size(ControlSize::ExtraLarge)
            .side(38.)
            .skin(mic_skin)
            .label(voice)
            .help(voice)
            .on_press(|s: &mut CompanionState| s.toggle_voice())
            .build(k)
            .radius(19.)
    } else {
        Button::new(voice)
            .icon(&ICON_MIC)
            .control_size(ControlSize::Large)
            .skin(mic_skin)
            .on_press(|s: &mut CompanionState| s.toggle_voice())
            .build(k)
            .radius(14.)
    }.key("btn-voice");

    let (run_btn, mic_btn) = (run_btn.press_scale(0.96), mic_btn.press_scale(0.96));
    let mut top_row = row()
        .w_full()
        .gap(8.0)
        .items_center();
    let field = if stack && s.live_status.running {
        top_row = top_row.child(el().grow(1.));
        Some(input)
    } else {
        top_row = top_row.child(el().grow(1.).shrink().min_w(0.).child(input));
        None
    };
    top_row = top_row.child(mic_btn).child(run_btn);

    if s.live_status.running {
        let stop_btn = Button::new("Stop")
            .icon(&ICON_STOP)
            .skin(ButtonSkin::for_variant(k, ButtonVariant::Neutral)
                .fill(warning_color().alpha(0.12)).ink(warning_color()).icon(warning_color()))
            .control_size(ControlSize::Large)
            .on_press(|s: &mut CompanionState| s.stop_active())
            .build(k)
            .key("btn-stop");
        top_row = top_row.child(stop_btn);
    }

    // The harness may retain its cold-start label after the first token.
    // Only the selected provider's live startup guard owns that notification.
    let message = if s.live_status.running {
        let status = &s.live_status.status_text;
        let startup = ProviderKind::all_byos().iter()
            .filter_map(buadive_providers::ProviderEngine::cli_startup_label)
            .any(|label| label == status.as_str());
        (!startup).then_some(status)
    }
        else if s.cfg_snapshot.voice.show_transcript && !s.voice_ui.partial_transcript.is_empty() { Some(&s.voice_ui.partial_transcript) }
        else { s.toast.as_ref() };
    let mut panel = col().w_full().px(28.).pb(26.).pt(14.).gap(10.).fill(bg_void());
    if let Some(ref net_msg) = s.live_status.network_prompt {
        let badge = s
            .live_status
            .network_badge
            .as_deref()
            .unwrap_or("Network notice");
        panel = panel.child(
            row()
                .w_full()
                .px(12.)
                .py(8.)
                .gap(8.)
                .items_center()
                .fill(bg_surface())
                .radius(10.)
                .border(1., border_strong())
                .child(
                    text(badge.to_string())
                        .font(inter_style(11.5, 650.))
                        .color(notice_color()),
                )
                .child(
                    text(net_msg.clone())
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .font(inter_style(12., 450.))
                        .color(text_muted())
                        .truncate(),
                ),
        );
    }
    if let Some(ref lens_label) = s.active_lens_label {
        panel = panel.child(
            row()
                .w_full()
                .px(12.)
                .py(7.)
                .gap(8.)
                .items_center()
                .justify_between()
                .fill(bg_surface())
                .radius(10.)
                .border(1., border_strong())
                .child(
                    text(lens_label.clone())
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .font(inter_style(11.8, 550.))
                        .color(text_muted())
                        .truncate(),
                )
                .child(
                    Button::new("Clear")
                        .variant(ButtonVariant::GhostMuted)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut CompanionState| s.clear_lens())
                        .build(k)
                        .key("btn-clear-lens"),
                ),
        );
    }
    if s.live_status.running && !s.live_status.thinking_text.is_empty()
        && !s.live_status.thinking_text.starts_with("First-time CLI startup · ") {
        panel = panel.child(text(format!("Thinking  ·  {}", s.live_status.thinking_text))
            .font(inter_style(13., 500.)).color(text_primary()).truncate());
    }
    if let Some(msg) = message {
        panel = panel.child(text(msg.clone()).font(inter_style(13., 440.).lh(18.)).color(text_muted()).truncate().help(msg.clone()));
    }
    if stack {
        panel = panel.px(12.).pb(12.);
    }
    if let Some(input) = field {
        top_row = col().w_full().gap(8.).child(input).child(top_row);
    }
    let frame = top_row.key("composer-frame").pl(16.).pr(9.).py(9.)
        .fill(bg_elevated()).radius(28.)
        .border(1., if s.goal_edit.focused { accent().alpha(0.8) } else { border_strong() });
    panel.child(frame)
}

pub(super) fn build_timeline_pane(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let selected = s
        .selected_run_id
        .as_deref()
        .and_then(|id| s.runs.iter().find(|r| r.run_id == id))
        .or_else(|| s.runs.last());

    let Some(run) = selected else { return el() };

    let run_id = run.run_id.clone();
    let json_id = run_id.clone();
    let state = match run.success { Some(true) => "Completed", Some(false) => "Stopped", None => "Running" };
    let is_latest = s.runs.last().is_some_and(|l| l.run_id == run.run_id);
    let shown_model = if is_latest && run.model != s.cfg_snapshot.model {
        format!("{} (next: {})", short_model(&run.model), s.cfg_snapshot.model_display_name())
    } else {
        short_model(&run.model)
    };
    let inset = if stack { 16. } else { 32. };
    let duration = run.total_ms.map(|ms| format!("  ·  {:.2} s", ms as f64 / 1000.)).unwrap_or_default();
    let description = col().grow(1.).shrink().min_w(0.).gap(9.)
        .child(text(run.goal.clone()).font(inter_style(24., 590.).lh(30.)).color(text_primary())
            .truncate().help(run.goal.clone()))
        .child(row().w_full().gap(8.).items_center()
            .child(el().size(7., 7.).radius(4.).fill(run_color(run.success)))
            .child(text(state).font(inter_style(13., 500.)).color(run_color(run.success)))
            .child(text(format!("·  {shown_model}{duration}")).truncate().grow(1.).shrink().min_w(0.)
                .font(inter_style(13., 430.)).color(text_dim())));
    let actions = row().gap(5.).items_center().flex_wrap()
        .child(Button::new(if s.details {"Summary"} else {"Details"})
            .variant(ButtonVariant::Neutral).on_press(|s: &mut CompanionState| s.details = !s.details).build(k).key("details"))
        .child(Button::new("Copy run").help(buadive_core::es::tr("Copy run as Markdown")).icon(&ICON_COPY).variant(ButtonVariant::GhostMuted)
            .on_press(move |s: &mut CompanionState| {
                if let Some(r) = s.runs.iter().find(|r| r.run_id == run_id) { s.copy_text(&r.to_markdown(), "Markdown"); }
            }).build(k).key("copy-md"))
        .child(Button::new("Copy data").help(buadive_core::es::tr("Copy run as JSON")).variant(ButtonVariant::GhostMuted)
            .on_press(move |s: &mut CompanionState| {
                if let Some(r) = s.runs.iter().find(|r| r.run_id == json_id) { s.copy_text(&r.to_json_pretty(), "run data"); }
            }).build(k).key("copy-json"));

    let header = if stack {
        col().gap(12.).child(description.w_full()).child(actions.w_full())
    } else {
        row().gap(16.).items_center().child(description).child(actions)
    }.w_full().px(inset).pt(14.).pb(22.);

    let mut feed = col().w_full().px(inset).pb(14.).gap(if s.details { 12. } else { 0. });
    for (idx, ev) in run.events.iter().enumerate().rev() {
        if !s.details {
            let (label, body) = match ev.kind {
                TraceEventKind::RunStarted => ("You", ev.content.trim_start_matches("Goal: ")),
                TraceEventKind::ContextHandoff => ("Handoff", ev.content.as_str()),
                TraceEventKind::WordSteer => ("Update", ev.content.split(" | New:").next()
                    .unwrap_or_default().trim_start_matches("Full: ").trim_matches('"')),
                TraceEventKind::ModelThought if ev.title == "Plan Thought" => ("Thinking", ev.content.as_str()),
                TraceEventKind::ToolResult => ("Action", ev.content.as_str()),
                TraceEventKind::Error => ("Error", ev.content.as_str()),
                TraceEventKind::RunCompleted => ("Done", ev.content.as_str()),
                TraceEventKind::RunCancelled => ("Stopped", ev.content.as_str()),
                _ => continue,
            };
            let tone = match ev.kind {
                TraceEventKind::RunCompleted => success_color(),
                TraceEventKind::RunCancelled | TraceEventKind::Error => warning_color(),
                TraceEventKind::WordSteer | TraceEventKind::RunStarted => accent(),
                _ => text_muted(),
            };
            let mut title = row().w_full().items_center().gap(10.)
                .child(text(label).font(inter_style(13., 530.).lh(18.)).color(tone));
            if let Some(ms) = ev.duration_ms {
                title = title.child(text(format!("{ms} ms")).font(inter_style(12., 420.)).color(text_dim()));
            }
            let marker = col().w(14.).items_center().gap(5.).pt(3.)
                .child(el().size(12., 12.).radius(6.).fill(tone.alpha(0.13)).center()
                    .child(el().size(6., 6.).radius(3.).fill(tone)))
                .child(el().w(1.).grow(1.).fill(border_strong()));
            feed = feed.child(row().key(format!("event-{}", ev.id)).w_full()
                .gap(14.).items_stretch().child(marker)
                .child(col().grow(1.).shrink().min_w(0.).gap(5.).pb(23.)
                    .child(title)
                    .child(text(body.to_owned()).w_full().wrap()
                        .font(inter_style(15., 420.).lh(22.)).color(text_primary()))));
            continue;
        }
        let (tone, tag) = match ev.kind {
            TraceEventKind::ContextHandoff => (text_primary(), "Handoff"),
            TraceEventKind::ReadinessCheck => (text_muted(), "Ready"),
            TraceEventKind::LocalDecision => (text_primary(), "Local"),
            TraceEventKind::WordSteer | TraceEventKind::UserUtterance => (text_primary(), "Voice or text"),
            TraceEventKind::DomChangeSteer => (text_primary(), "Screen change"),
            TraceEventKind::DomSnapshot => (text_muted(), "Screen snapshot"),
            TraceEventKind::ModelThought => (text_primary(), "Thought"),
            TraceEventKind::StreamAction => (text_primary(), "Stream"),
            TraceEventKind::ToolCall => (text_primary(), "Tool call"),
            TraceEventKind::ToolResult => (text_primary(), "Result"),
            TraceEventKind::Verification => (text_primary(), "Verification"),
            TraceEventKind::LensSelection => (text_primary(), "Lens"),
            TraceEventKind::Error => (warning_color(), "Error"),
            TraceEventKind::RunCompleted => (success_color(), "Completed"),
            TraceEventKind::RunCancelled => (warning_color(), "Cancelled"),
            _ => (text_muted(), "Info"),
        };

        let event_id = ev.id.clone();
        let copy_lbl = format!("Step {} {}", ev.step, tag);
        let time_str = ev.timestamp.format("%H:%M:%S%.3f").to_string();

        let mut card_inner = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .px(16.)
            .py(14.)
            .gap(10.)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .flex_wrap()
                    .child(pill_badge(&format!("Step {} · {}", ev.step, tag), tone))
                    .child(if stack {
                        el().grow(1.)
                    } else {
                        text(ev.title.clone()).help(ev.title.clone())
                            .font(inter_style(13., 550.).lh(17.)).color(text_primary())
                            .truncate().grow(1.).shrink().min_w(0.)
                    })
                    .child(
                        text(match ev.duration_ms {
                            Some(ms) => format!("{} ms  ·  {}", ms, time_str),
                            None => time_str,
                        })
                        .font(inter_style(11.0, 400.0).lh(14.0))
                        .color(text_dim()),
                    )
                    .child(
                        Button::new("Copy")
                            .variant(ButtonVariant::GhostMuted)
                            .control_size(ControlSize::Small)
                            .on_press(move |s: &mut CompanionState| {
                                if let Some(ev) = s.runs.iter().flat_map(|r| &r.events).find(|e| e.id == event_id) {
                                    s.copy_text(&ev.to_markdown(), &copy_lbl);
                                }
                            })
                            .build(k)
                            .key(format!("copy-ev-{idx}")),
                    ),
            );

        if stack {
            card_inner = card_inner.child(text(ev.title.clone()).w_full().wrap()
                .font(inter_style(14., 550.).lh(19.)).color(text_primary()));
        }
        if let Some(ref args) = ev.tool_args {
            let pretty = serde_json::to_string_pretty(args).unwrap_or_default();
            card_inner = card_inner.child(code_block(&pretty, text_primary()));
        }

        if !ev.content.trim().is_empty() {
            let is_code = matches!(
                ev.kind,
                TraceEventKind::DomSnapshot | TraceEventKind::DomChangeSteer
            );
            if is_code {
                card_inner = card_inner.child(code_block(ev.content.trim(), text_muted()));
            } else {
                card_inner = card_inner.child(
                    text(ev.content.trim().to_string())
                        .font(inter_style(14., 420.).lh(20.))
                        .color(text_primary().alpha(0.9))
                        .wrap(),
                );
            }
        }

        let card = row()
            .key(format!("ev-card-{}", ev.id))
            .w_full()
            .radius(13.)
            .fill(bg_surface())
            .border(1., border_subtle())
            .child(card_inner);

        feed = feed.child(card);
    }

    col()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .w_full()
        .child(header)
        .child(
            feed.key(format!("feed-{}-{}", run.run_id, s.details)).grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default()).clip_rounded(0.),
        )
}
