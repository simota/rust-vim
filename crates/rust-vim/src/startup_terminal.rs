use crate::{
    config::Startup,
    input::{RawInput, RawRead},
};
use rv_engine::{BufferId, Editor, Effect, Event, Key, RequestId};
use rv_view::{Cell, Frame};
use std::io::{self, IsTerminal, Write};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

// Native fill_input_buf gives up after 100 consecutive empty reads.
const MAX_EMPTY_READS: usize = 100;

struct StartupQuestionScreen {
    display: Frame,
    body: Frame,
    viewport: (usize, usize),
    buffer: BufferId,
    edit_request: Option<RequestId>,
}

pub(crate) struct StartupOutput {
    pub effects: Vec<Effect>,
    pub input: Option<crate::input::InputState>,
}
impl std::fmt::Debug for StartupOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StartupOutput")
            .field("effects", &self.effects)
            .field("has_input", &self.input.is_some())
            .finish()
    }
}

type RuntimeChannel<'a> = (
    &'a std::sync::mpsc::Sender<io::Result<Event>>,
    &'a std::sync::mpsc::Receiver<io::Result<Event>>,
);

/// The initial question owns its cooked input line before the normal reader starts.
pub(crate) fn poll(
    startup: &mut Startup,
    editor: &mut Editor,
    cols: u16,
    rows: u16,
    channel: RuntimeChannel<'_>,
    journals: &crate::journal::JournalService,
) -> io::Result<StartupOutput> {
    poll_with_input(startup, editor, cols, rows, channel, journals, None)
}

fn poll_with_input(
    startup: &mut Startup,
    editor: &mut Editor,
    mut cols: u16,
    mut rows: u16,
    (sender, receiver): RuntimeChannel<'_>,
    journals: &crate::journal::JournalService,
    mut input: Option<RawInput>,
) -> io::Result<StartupOutput> {
    let mut signals = crate::message_signals::MessageSignals::default();
    signals.sync(true)?;
    let mut effects = startup.poll(editor);
    let expansions = crate::fileio::ExpansionRegistry::default();
    let mut pending_input = None;
    let mut response = std::collections::VecDeque::new();
    let mut response_line_end = None;
    let mut silent_question = false;
    let mut printed_before_question = false;
    let mut confirmation_warning_displayed = false;
    let mut initial_edit_prefix_visible = false;
    let mut previous_question: Option<StartupQuestionScreen> = None;
    loop {
        if !editor.substitution_is_waiting() && signals.take() {
            effects.extend(startup.handle(editor, Event::Interrupt));
        }
        while matches!(
            effects.first(),
            Some(
                Effect::AppendJournal { .. }
                    | Effect::ResetJournal { .. }
                    | Effect::AcceptEditJournal { .. }
            )
        ) {
            journals.submit(effects.remove(0));
        }
        let Some(prompt) = editor.startup_substitution_prompt() else {
            if let Some(Effect::WarnReadonly { request }) = effects.first()
                && io::stdin().is_terminal()
                && let Some(lines) = startup.take_confirmation_warning()
            {
                let request = *request;
                effects.remove(0);
                {
                    let mut out = io::stdout().lock();
                    let row = rows.saturating_sub(1);
                    rv_tui::finish_startup_redraw(&mut out, Some((0, row)), (0, row))?;
                    let report = startup
                        .take_completed_confirmation_report()
                        .or_else(|| startup.take_initial_confirmation_report());
                    if let Some(report) = &report {
                        let line = confirmation_report_line(report);
                        rv_tui::write_startup_output_line(&mut out, line.bytes())?;
                    }
                    if let Some((warning, earlier)) = lines.split_last() {
                        write_startup_lines(&mut out, earlier)?;
                        out.write_all(warning.bytes())?;
                    }
                    out.flush()?;
                }
                let interrupted = signals.take()
                    || crate::readonly_warning::wait(
                        io::stdin(),
                        std::time::Duration::from_millis(1002),
                    )?
                    || signals.take();
                let event = Event::ReadonlyWarningDone {
                    request,
                    interrupted,
                };
                if interrupted {
                    response.clear();
                    {
                        let mut out = io::stdout().lock();
                        out.write_all(b"\r\nInterrupted\r\nInterrupted\r\nInterrupt: Press ENTER or type command to continue")?;
                        out.flush()?;
                    }
                    pending_input = Some(rv_tui::with_raw_input(|| {
                        read_acknowledgement_key(&mut input, editor, &[])
                    })?);
                    effects.extend(editor.handle(event));
                    effects.extend(startup.interrupt_initial_confirmation(editor));
                } else {
                    confirmation_warning_displayed = true;
                    effects.extend(startup.handle(editor, event));
                }
                continue;
            }
            if matches!(effects.first(), Some(Effect::ContinueInput)) {
                effects.remove(0);
                effects.extend(startup.handle(editor, Event::ContinueInput));
                continue;
            }
            if let Some(Effect::WarnReadonly { request }) = effects.first()
                && !startup.preread_warning().is_empty()
                && io::stdin().is_terminal()
            {
                let request = *request;
                effects.remove(0);
                rewind_initial_edit_read_prefix(editor, &mut initial_edit_prefix_visible)?;
                {
                    let mut out = io::stdout().lock();
                    for (index, line) in startup.preread_warning().iter().enumerate() {
                        if index != 0 {
                            out.write_all(b"\r\n")?;
                        }
                        let line = rv_engine::format_native_message(&line.to_bytes(), false);
                        out.write_all(line.bytes())?;
                    }
                    out.flush()?;
                }
                let interrupted = crate::readonly_warning::wait(
                    io::stdin(),
                    std::time::Duration::from_millis(1002),
                )?;
                let event = Event::ReadonlyWarningDone {
                    request,
                    interrupted,
                };
                if interrupted {
                    {
                        let mut out = io::stdout().lock();
                        out.write_all(
                            b"\r\nInterrupted\r\nInterrupt: Press ENTER or type command to continue",
                        )?;
                        out.flush()?;
                    }
                    let acknowledgement = read_acknowledgement(&mut input)?;
                    signals.take();
                    startup.acknowledge_preread_interrupt();
                    effects.extend(editor.handle(event));
                    effects.extend(resume_after_acknowledgement(
                        startup,
                        editor,
                        acknowledgement,
                    ));
                } else {
                    effects.extend(startup.handle(editor, event));
                }
                continue;
            }
            if let Some(request) = effects
                .first()
                .and_then(crate::app::filename_effect_request)
            {
                let effect = effects.remove(0);
                assert!(crate::app::submit_filename(effect, sender, &expansions).is_none());
                if let Some(request) = request {
                    loop {
                        if signals.take() {
                            effects.extend(startup.handle(editor, Event::Interrupt));
                            break;
                        }
                        match receiver.recv_timeout(std::time::Duration::from_millis(10)) {
                            Ok(event) => {
                                let event = event?;
                                let completed = matches!(&event,
                                    Event::OptionExpanded { request: received, .. }
                                    | Event::FilenameResolved { request: received, .. }
                                    | Event::FilenameExpansionSkipped { request: received }
                                    | Event::FilenameExpansionWarned { request: received, .. }
                                    | Event::FilenameCompletionDone { request: received, .. }
                                    | Event::FilenameCompletionWarned { request: received, .. }
                                    if *received == request);
                                effects.extend(startup.handle(editor, event));
                                if completed {
                                    break;
                                }
                            }
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                                return Err(io::Error::new(
                                    io::ErrorKind::BrokenPipe,
                                    "起動ファイル名解決ワーカーが終了しました",
                                ));
                            }
                        }
                    }
                }
                continue;
            }
            if matches!(effects.first(), Some(Effect::SaveFile { .. })) {
                let Effect::SaveFile {
                    request,
                    path,
                    snapshot,
                    options,
                } = effects.remove(0)
                else {
                    unreachable!("startup save effect");
                };
                crate::app::submit_file_save(request, path, snapshot, options, sender);
                loop {
                    let event = receiver.recv().map_err(|_| {
                        io::Error::new(
                            io::ErrorKind::BrokenPipe,
                            "起動ファイル保存ワーカーが終了しました",
                        )
                    })??;
                    let completed = matches!(
                        &event,
                        Event::FileSaved { request: saved, .. }
                        | Event::FileWriteRefused { request: saved, .. }
                        if *saved == request
                    );
                    effects.extend(startup.handle(editor, event));
                    if completed {
                        break;
                    }
                }
                continue;
            }
            let load = effects.first().and_then(|effect| match effect {
                Effect::LoadFile { request, path } => {
                    Some((*request, path.clone(), Default::default()))
                }
                Effect::LoadFileConfigured {
                    request,
                    path,
                    options,
                } => Some((*request, path.clone(), options.clone())),
                _ => None,
            });
            let Some((request, path, options)) = load else {
                rewind_initial_edit_read_prefix(editor, &mut initial_edit_prefix_visible)?;
                if matches!(effects.as_slice(), [Effect::Quit]) {
                    if previous_question.is_some() {
                        rv_tui::finish_startup_confirmation(&mut io::stdout())?;
                    }
                    let reports = startup.take_quit_write_reports();
                    let mut out = io::stdout().lock();
                    write_startup_lines(&mut out, startup.overflow_reports_before_quit())?;
                    for (index, report) in reports.iter().enumerate() {
                        if index > 0 {
                            out.write_all(b"\r\n")?;
                        }
                        let report = rv_engine::format_native_message(&report.to_bytes(), false);
                        out.write_all(report.bytes())?;
                    }
                    if !reports.is_empty() || (previous_question.is_none() && out.is_terminal()) {
                        rv_tui::finish_startup_redraw(&mut out, None, (0, rows.saturating_sub(1)))?;
                    }
                    break;
                }
                if previous_question.is_some() && sync_dimensions(editor, &mut cols, &mut rows) {
                    rv_tui::position_startup_prompt(&mut io::stdout(), rows)?;
                }
                if startup.is_complete() && !response.is_empty() {
                    if !silent_question {
                        startup.require_initial_confirmation_ack();
                    }
                    if let Some(end) = response_line_end {
                        response.push_back(end);
                    }
                }
                let confirmation_ack = startup
                    .is_complete()
                    .then(|| startup.take_initial_confirmation_ack())
                    .flatten();
                let buffered: &[u8] = if response.is_empty() {
                    response_line_end.as_slice()
                } else {
                    response.make_contiguous()
                };
                let output = editor.history_output();
                let output_lines = output.and_then(|output| output.message_lines());
                if startup.is_complete()
                    && (startup.stdout_overflowed() || startup.printed_after_confirmation())
                    && io::stdout().is_terminal()
                    && let Some(output) = output
                    && let Some(lines) = output_lines
                    && !confirmation_warning_displayed
                {
                    let report = confirmation_ack
                        .flatten()
                        .or_else(|| startup.take_completed_confirmation_report());
                    let row = if previous_question.is_some() {
                        rows.saturating_sub(1)
                    } else {
                        0
                    };
                    pending_input = Some(rv_tui::with_raw_input(|| {
                        {
                            let mut out = io::stdout().lock();
                            rv_tui::finish_startup_redraw(&mut out, Some((0, row)), (0, row))?;
                            if let Some(report) = &report {
                                let line = confirmation_report_line(report);
                                rv_tui::write_startup_output_line(&mut out, line.bytes())?;
                            }
                            write_startup_lines(&mut out, lines)?;
                            out.write_all(output.prompt().as_bytes())?;
                            out.flush()?;
                        }
                        read_acknowledgement_key(&mut input, editor, buffered)
                    })?);
                    effects.extend(startup.handle(editor, Event::Key(Key::Enter)));
                } else if startup.is_complete()
                    && confirmation_warning_displayed
                    && pending_input.is_none()
                {
                    pending_input = Some(rv_tui::with_raw_input(|| {
                        {
                            let mut out = io::stdout().lock();
                            out.write_all(b"\r\n")?;
                            write_startup_lines(&mut out, output_lines.unwrap_or_default())?;
                            let prompt = output
                                .map_or("Press ENTER or type command to continue", |output| {
                                    output.prompt()
                                });
                            out.write_all(prompt.as_bytes())?;
                            out.flush()?;
                        }
                        read_acknowledgement_key(&mut input, editor, buffered)
                    })?);
                    if output.is_some() {
                        effects.extend(startup.handle(editor, Event::Key(Key::Enter)));
                    }
                } else if pending_input.is_none()
                    && (confirmation_ack.is_some()
                        || startup.is_complete() && printed_before_question)
                {
                    let report = confirmation_ack.flatten();
                    pending_input = Some(rv_tui::with_raw_input(|| {
                        let text = report.as_ref().map(confirmation_report_line);
                        let new_file = matches!(
                            report,
                            Some(rv_engine::StartupConfirmationReadReport::New(_))
                        );
                        rv_tui::startup_confirmation_ack_bytes(
                            &mut io::stdout(),
                            text.as_ref().map(|line| line.bytes()),
                            new_file,
                        )?;
                        read_acknowledgement_key(&mut input, editor, buffered)
                    })?);
                } else if startup.is_complete()
                    && silent_question
                    && pending_input.is_none()
                    && !buffered.is_empty()
                {
                    if let [end @ (b'\n' | b'\r')] = buffered {
                        let key = if *end == b'\n' {
                            Key::Char('\n')
                        } else {
                            Key::Enter
                        };
                        effects.extend(editor.handle_startup_confirmation_line_end(key));
                    } else {
                        let mut state = crate::input::InputState::default();
                        state.refresh(editor);
                        state.push(buffered);
                        pending_input = Some(state);
                    }
                }
                break;
            };
            effects.remove(0);
            let startup_argument = editor.is_startup_argument_load(request);
            let mut edit_prefix = if io::stdout().is_terminal() {
                editor.startup_edit_read_prefix(request)
            } else {
                None
            };
            if startup_argument
                && previous_question.is_some()
                && let Some(name) = editor.startup_read_name_text(request)
            {
                rv_tui::startup_read_prefix_bytes(
                    &mut io::stdout(),
                    rv_engine::format_native_message(&name.to_bytes(), false).bytes(),
                )?;
            }
            let (read_start, read_started) = edit_prefix
                .as_ref()
                .map(|_| std::sync::mpsc::channel())
                .unzip();
            crate::app::spawn_worker(sender, move || {
                Ok(if startup_argument {
                    crate::fileio::load_startup_argument_event(request, &path, options)
                } else if let Some(read_start) = read_start {
                    crate::fileio::load_file_configured_event_with_read_start(
                        request,
                        &path,
                        options,
                        || {
                            let _ = read_start.send(());
                        },
                    )
                } else {
                    crate::fileio::load_file_configured_event(request, &path, options)
                })
            });
            let read_has_started = || {
                read_started
                    .as_ref()
                    .is_some_and(|notice| notice.try_recv().is_ok())
            };
            let mut reading = false;
            loop {
                if signals.take() {
                    let reading = reading || read_has_started();
                    rewind_initial_edit_read_prefix(editor, &mut initial_edit_prefix_visible)?;
                    effects.extend(interrupt_read(
                        startup, editor, request, reading, &signals, &mut input,
                    )?);
                    break;
                }
                let event = receiver.recv_timeout(std::time::Duration::from_millis(10));
                if read_has_started()
                    && let Some(mut prefix) = edit_prefix.take()
                {
                    reading = true;
                    if sync_dimensions(editor, &mut cols, &mut rows)
                        && let Some(resized_prefix) = editor.startup_edit_read_prefix(request)
                    {
                        prefix = resized_prefix;
                    }
                    let prefix = rv_engine::format_native_message(&prefix.to_bytes(), false);
                    if previous_question.is_some() {
                        rv_tui::startup_edit_read_prefix(&mut io::stdout(), prefix.bytes(), rows)?;
                    } else {
                        rewind_initial_edit_read_prefix(editor, &mut initial_edit_prefix_visible)?;
                        rv_tui::startup_initial_edit_read_prefix(
                            &mut io::stdout(),
                            prefix.bytes(),
                            editor.output_terminal_override(*b"vi"),
                            startup_message_erase(editor),
                        )?;
                        initial_edit_prefix_visible = true;
                    }
                }
                match event {
                    Ok(event) => {
                        let event = event?;
                        let completed = matches!(
                            &event,
                            Event::FileLoaded { request: received, .. }
                                | Event::FileLoadedConfigured { request: received, .. }
                                | Event::FileLoadedDiagnosed { request: received, .. }
                                | Event::StartupFileReadSkipped { request: received, .. }
                                if *received == request
                        );
                        let interrupted = signals.take();
                        if interrupted {
                            rewind_initial_edit_read_prefix(
                                editor,
                                &mut initial_edit_prefix_visible,
                            )?;
                            effects.extend(interrupt_read(
                                startup, editor, request, reading, &signals, &mut input,
                            )?);
                        }
                        effects.extend(startup.handle(editor, event));
                        if completed || interrupted {
                            break;
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        return Err(io::Error::new(
                            io::ErrorKind::BrokenPipe,
                            "起動ファイル読込ワーカーが終了しました",
                        ));
                    }
                }
            }
            continue;
        };
        confirmation_warning_displayed = false;
        sync_dimensions(editor, &mut cols, &mut rows);
        rewind_initial_edit_read_prefix(editor, &mut initial_edit_prefix_visible)?;
        if previous_question.is_some() {
            rv_tui::position_startup_prompt(&mut io::stdout(), rows)?;
        }
        silent_question = editor.substitution_prompt_is_silent();
        let prompt = if silent_question {
            String::new()
        } else {
            truncate_question(&prompt, cols, editor.ambiwidth())
        };
        let mut previous = previous_question.take();
        let buffer = editor
            .window(editor.active_window_id())
            .expect("active window")
            .buffer_id();
        let edit_request = editor.startup_edit_request();
        let opened_buffer = edit_request.is_some()
            && previous
                .as_ref()
                .is_some_and(|screen| screen.edit_request != edit_request);
        let mut frame = Frame::new(cols, rows);
        if let Some(old) = previous.as_ref().map(|screen| &screen.display) {
            for row in 0..rows.min(old.dimensions().1) {
                for col in 0..cols.min(old.dimensions().0) {
                    frame.set_cell(col, row, old.cell(col, row).unwrap().clone());
                }
            }
        }
        for col in 0..cols {
            frame.set_cell(col, rows.saturating_sub(1), Cell::default());
        }
        let mut previous_display = frame.clone();
        let prior_prints = if previous.is_none() {
            startup.take_reports_before_confirmation()
        } else {
            startup.take_reports_between_confirmations()
        };
        printed_before_question |= !prior_prints.is_empty();
        let mut report_bytes = None;
        if let Some(report) = startup.take_initial_confirmation_report() {
            let (report, clear) = match report {
                rv_engine::StartupConfirmationReadReport::Read(text)
                | rv_engine::StartupConfirmationReadReport::Existing(text) => (text, false),
                rv_engine::StartupConfirmationReadReport::New(text) => (text, true),
            };
            let report = rv_engine::format_native_message(&report.to_bytes(), false);
            if previous.is_some() && !opened_buffer {
                rv_tui::startup_read_report_bytes(&mut io::stdout(), report.bytes(), clear)?;
                let mut shifted = Frame::new(cols, rows);
                for row in 0..rows.saturating_sub(1) {
                    for col in 0..cols {
                        shifted.set_cell(col, row, frame.cell(col, row + 1).unwrap().clone());
                    }
                }
                frame = shifted;
            }
            report_bytes = Some(report);
        }
        let (mut col, mut row) = (
            0,
            if previous.is_some() {
                rows.saturating_sub(1)
            } else {
                0
            },
        );
        let mut buffered_body = None;
        let leading_resets = editor.take_startup_terminal_resets();
        let term = std::env::var("TERM");
        let erase = rv_tui::CookedQuestionErase::new(
            editor.output_terminal_override(*b"cd"),
            editor.output_terminal_override(*b"ce"),
        );
        let can_buffer = previous.is_none()
            && io::stdout().is_terminal()
            && term.as_deref().is_ok_and(|term| term.starts_with("xterm"))
            && crate::app::terminal_output(editor).supports_cooked_confirmation(&leading_resets);
        let erase = erase.filter(|_| can_buffer);
        let write_cooked_prompt =
            opened_buffer || !prior_prints.is_empty() || erase.is_some() && report_bytes.is_some();
        let continuing = previous.as_ref().is_some_and(|screen| {
            !opened_buffer
                && screen.buffer == buffer
                && screen.viewport == editor.presentation_viewport()
                && report_bytes.is_none()
        });
        let first_body = (!continuing
            && (write_cooked_prompt || previous.is_none() && edit_request.is_some()))
        .then(|| rv_view::prepare_startup_confirmation(editor))
        .flatten();
        if write_cooked_prompt || erase.is_some() {
            let mut out = io::stdout().lock();
            let mut background = |bytes: &[u8], text: &str| -> io::Result<()> {
                out.write_all(bytes)?;
                paint_cooked_output(&mut frame, text, &mut col, &mut row);
                Ok(())
            };
            let report_here = report_bytes
                .as_ref()
                .filter(|_| previous.is_none() || opened_buffer);
            if let Some(report) = report_here {
                background(report.bytes(), report.display())?;
            }
            for (index, line) in prior_prints.iter().enumerate() {
                if index != 0 || report_here.is_some() {
                    background(b"\r\n", "\r\n")?;
                }
                background(line.bytes(), line.display())?;
            }
            if let Some(erase) = erase {
                let prefix = match (report_here.is_some(), !prior_prints.is_empty()) {
                    (false, false) => rv_tui::CookedQuestionPrefix::None,
                    (false, true) => rv_tui::CookedQuestionPrefix::Print,
                    (true, false) => rv_tui::CookedQuestionPrefix::ReadReport,
                    (true, true) => rv_tui::CookedQuestionPrefix::ReadReportAndPrint,
                };
                let (body, wraps, restored_rows) = rv_view::startup_body(editor);
                let mut output = crate::app::terminal_output(editor);
                if term.as_deref() == Ok("xterm")
                    && editor.output_terminal_override(*b"Co").is_none()
                {
                    output.color_count = Some(8);
                }
                let question: Vec<_> = prompt
                    .graphemes(true)
                    .map(|text| Cell::new(text, UnicodeWidthStr::width(text) as u16))
                    .collect();
                if rv_tui::draw_buffered_startup_question(
                    &mut out,
                    &body,
                    &wraps,
                    restored_rows,
                    &mut frame,
                    rv_tui::CookedQuestion {
                        origin: (col, row),
                        cells: &question,
                        prefix,
                        first_body: first_body
                            .as_ref()
                            .map(|(frame, wraps)| (frame, wraps.as_slice())),
                        number_width: editor.presentation_number_gutter_width(),
                        erase,
                        output,
                        leading_resets: &leading_resets,
                        highlight_search: editor.option("hlsearch")
                            == Some(&rv_engine::OptionValue::Bool(true)),
                    },
                )? {
                    buffered_body = Some(body);
                }
            }
            if buffered_body.is_none() && write_cooked_prompt {
                if opened_buffer && report_here.is_some() && prior_prints.is_empty() {
                    out.write_all(b"\x1b[J")?;
                }
                out.write_all(prompt.as_bytes())?;
                paint_cooked_output(&mut frame, &prompt, &mut col, &mut row);
                if previous.is_some() {
                    out.write_all(b"\x1b[J")?;
                    for y in row..rows {
                        let start = if y == row {
                            col.min(cols.saturating_sub(1))
                        } else {
                            0
                        };
                        for x in start..cols {
                            frame.set_cell(x, y, Cell::default());
                        }
                    }
                }
                out.flush()?;
                frame.clear_terminal_scrolls();
                previous_display = frame.clone();
            }
        }
        if buffered_body.is_none() && !write_cooked_prompt {
            let report = report_bytes
                .as_ref()
                .filter(|_| previous.is_none())
                .map_or("", rv_engine::MessageLine::display);
            let display = format!("{report}{prompt}");
            for text in display.graphemes(true) {
                let width = UnicodeWidthStr::width(text) as u16;
                if col + width > cols {
                    col = 0;
                    row += 1;
                }
                if row >= rows {
                    break;
                }
                frame.set_cell(col, row, Cell::new(text, width));
                for offset in 1..width {
                    frame.set_cell(col + offset, row, Cell::new("", 0));
                }
                col += width;
            }
        }
        if let Some(screen) = previous.as_mut().filter(|_| continuing) {
            let scroll = rv_view::prepare_continued_startup_confirmation(editor);
            if scroll != 0
                && screen.display.dimensions() == (cols, rows)
                && io::stdout().is_terminal()
                && term.as_deref().is_ok_and(|term| term.starts_with("xterm"))
                && [*b"cs", *b"dl", *b"DL", *b"al", *b"AL"]
                    .into_iter()
                    .all(|name| editor.output_terminal_override(name).is_none())
            {
                let height = rows.saturating_sub(1 + editor.status_line_rows());
                rv_tui::scroll_startup_body(&mut io::stdout(), scroll, height, rows)?;
                previous_display.scroll_top_rows(scroll, height);
                frame.scroll_top_rows(scroll, height);
                screen.body.scroll_top_rows(scroll, height);
            }
        }
        let body = if let Some(body) = buffered_body {
            body
        } else {
            let update = rv_view::render_startup_buffer_update(
                editor,
                &mut frame,
                previous.as_ref().map(|screen| &screen.body),
            );
            if previous.is_none() {
                for col in 0..cols {
                    frame.set_cell(col, rows.saturating_sub(1), Cell::default());
                }
            }
            let mut cursor = (
                // Before termcap, Native counts each UTF-8 byte in msg_puts_printf.
                prompt.len().min(usize::from(cols.saturating_sub(1))) as u16,
                rows.saturating_sub(1),
            );
            if previous.is_some() {
                rv_tui::draw_startup_update(
                    &mut io::stdout(),
                    &previous_display,
                    &frame,
                    crate::app::terminal_output(editor),
                    &update,
                )?;
                let clear_from = update.clear_from.map(|(col, row)| {
                    if col == cols {
                        (0, row + 1)
                    } else {
                        (col, row)
                    }
                });
                if clear_from.is_none()
                    && !prior_prints.is_empty()
                    && editor
                        .output_terminal_code(*b"RI")
                        .is_some_and(|code| !code.is_empty())
                {
                    // Vim's relative column move starts at the cooked output cursor
                    // when the logical body did not emit a cursor movement.
                    cursor.0 = col.saturating_add(cursor.0).min(cols.saturating_sub(1));
                }
                rv_tui::finish_startup_redraw(&mut io::stdout(), clear_from, cursor)?;
                frame.set_cursor(Some(cursor));
            } else {
                frame.set_cursor(Some(cursor));
                rv_tui::draw_with_terminal_output(
                    &mut io::stdout(),
                    (!prior_prints.is_empty()).then_some(&previous_display),
                    &frame,
                    crate::app::terminal_output(editor),
                )?;
            }
            update.body
        };
        previous_question = Some(StartupQuestionScreen {
            display: frame,
            body,
            viewport: editor.presentation_viewport(),
            buffer,
            edit_request,
        });
        if input.is_none() {
            input = Some(RawInput::open()?);
        }
        let mut interrupted = false;
        if response.is_empty() {
            let mut empty_reads = 0;
            let mut line = loop {
                interrupted |= signals.take();
                // Linux canonical reads return one complete record (at most 4096 bytes).
                let packet = match input.as_mut().unwrap().read_packet(None, 4096) {
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    result => result?,
                };
                match packet {
                    RawRead::Bytes(bytes) => break bytes,
                    RawRead::Eof => {
                        empty_reads += 1;
                        if empty_reads == MAX_EMPTY_READS {
                            return Err(io::Error::new(
                                io::ErrorKind::UnexpectedEof,
                                "起動時の確認入力が終了しました",
                            ));
                        }
                    }
                    RawRead::Timeout => unreachable!("blocking confirmation input"),
                }
            };
            response_line_end = line
                .last()
                .copied()
                .filter(|byte| matches!(byte, b'\n' | b'\r'));
            if response_line_end.is_some() {
                line.pop();
            }
            startup.prepare_initial_confirmation_response(
                response_line_end.is_some() || silent_question,
            );
            response.extend(line);
        }
        if interrupted || signals.take() {
            response.clear();
            let (source, line) = startup.initial_confirmation_location();
            pending_input = Some(rv_tui::with_raw_input(|| {
                let mut out = io::stdout().lock();
                match editor.substitution_silence() {
                    rv_engine::ExSilence::Inherit => {
                        rv_tui::startup_interrupt(&mut out, source, line)?
                    }
                    silence => {
                        let header = rv_engine::format_native_message(
                            &Startup::source_error_header(source),
                            false,
                        );
                        rv_tui::startup_silent_interrupt(
                            &mut out,
                            header.bytes(),
                            line,
                            silence == rv_engine::ExSilence::MessagesAndErrors,
                        )?;
                    }
                }
                read_acknowledgement_key(&mut input, editor, &[])
            })?);
            signals.take();
            effects.extend(startup.interrupt_initial_confirmation(editor));
            continue;
        }
        if let Some(byte) = response.pop_front() {
            let key = if byte == 27 {
                Key::Escape
            } else {
                Key::Char(char::from(byte))
            };
            effects.extend(startup.handle(editor, Event::Key(key)));
        }
    }
    Ok(StartupOutput {
        effects,
        input: pending_input,
    })
}

fn paint_cooked_output(frame: &mut Frame, text: &str, col: &mut u16, row: &mut u16) {
    let (cols, rows) = frame.dimensions();
    if cols == 0 || rows == 0 {
        return;
    }
    for glyph in text.graphemes(true) {
        let width = UnicodeWidthStr::width(glyph) as u16;
        let newline = glyph.ends_with('\n');
        if newline || col.saturating_add(width) > cols {
            *col = 0;
            if *row == rows - 1 {
                frame.scroll_rows(1);
            } else {
                *row += 1;
            }
        }
        if !newline && width > 0 && width <= cols {
            frame.set_cell(*col, *row, Cell::new(glyph, width));
            for offset in 1..width {
                frame.set_cell(*col + offset, *row, Cell::new("", 0));
            }
            *col += width;
        }
    }
}

fn write_startup_lines(out: &mut impl Write, lines: &[rv_engine::MessageLine]) -> io::Result<()> {
    for line in lines {
        rv_tui::write_startup_output_line(out, line.bytes())?;
    }
    Ok(())
}

fn confirmation_report_line(
    report: &rv_engine::StartupConfirmationReadReport,
) -> rv_engine::MessageLine {
    let (rv_engine::StartupConfirmationReadReport::Read(text)
    | rv_engine::StartupConfirmationReadReport::Existing(text)
    | rv_engine::StartupConfirmationReadReport::New(text)) = report;
    rv_engine::format_native_message(&text.to_bytes(), false)
}

fn startup_message_erase(editor: &Editor) -> &[u8] {
    let display = editor.output_terminal_override(*b"cd").unwrap_or(b"\x1b[J");
    if display.is_empty() {
        editor.output_terminal_override(*b"ce").unwrap_or(b"\x1b[K")
    } else {
        display
    }
}

fn rewind_initial_edit_read_prefix(editor: &Editor, visible: &mut bool) -> io::Result<()> {
    if std::mem::take(visible) {
        rv_tui::clear_initial_edit_read_prefix(&mut io::stdout(), startup_message_erase(editor))?;
    }
    Ok(())
}

fn sync_dimensions(editor: &mut Editor, cols: &mut u16, rows: &mut u16) -> bool {
    let Ok((new_cols, new_rows)) = rv_tui::size() else {
        return false;
    };
    if (*cols, *rows) == (new_cols, new_rows) {
        return false;
    }
    *cols = new_cols;
    *rows = new_rows;
    editor.handle(Event::Resize {
        cols: *cols,
        rows: *rows,
    });
    true
}

fn truncate_question(prompt: &str, cols: u16, ambiwidth: rv_engine::Ambiwidth) -> String {
    let room = usize::from(cols.saturating_sub(1));
    if ambiwidth.width(prompt) <= room || room < 3 {
        return prompt.to_owned();
    }
    let room = room - 3;
    let mut used = 0;
    let mut prefix = 0;
    for (byte, glyph) in prompt.grapheme_indices(true) {
        let width = ambiwidth.width(glyph);
        if used + width > room / 2 {
            break;
        }
        used += width;
        prefix = byte + glyph.len();
    }
    let mut suffix = prompt.len();
    for (byte, glyph) in prompt.grapheme_indices(true).rev() {
        let width = ambiwidth.width(glyph);
        if used + width > room {
            break;
        }
        used += width;
        suffix = byte;
    }
    format!("{}...{}", &prompt[..prefix], &prompt[suffix..])
}

fn read_acknowledgement_key(
    input: &mut Option<RawInput>,
    editor: &Editor,
    buffered: &[u8],
) -> io::Result<crate::input::InputState> {
    if input.is_none() {
        *input = Some(RawInput::open()?);
    }
    let mut state = crate::input::InputState::default();
    state.refresh(editor);
    state.push(buffered);
    let mut deadline = None;
    let mut empty_reads = 0;
    loop {
        while let Some(decoded) = state.peek() {
            match crate::app::decoded_key(decoded.clone()) {
                Some(Key::Enter | Key::Char(' ' | '\n' | '\r' | '\x03') | Key::Control('c')) => {
                    state.pop();
                    return Ok(state);
                }
                Some(Key::Up | Key::Char('b' | 'k' | 'u' | 'g')) | None => {
                    state.pop();
                }
                Some(_) => return Ok(state),
            }
        }
        if deadline.is_none() && state.needs_timeout() {
            deadline = editor
                .terminal_input_timeout()
                .map(|wait| std::time::Instant::now() + wait);
        }
        let wait = deadline.map(|end| end.saturating_duration_since(std::time::Instant::now()));
        match input.as_mut().unwrap().read_packet(wait, 1) {
            Ok(RawRead::Bytes(bytes)) => {
                empty_reads = 0;
                state.push(&bytes);
                deadline = None;
            }
            Ok(RawRead::Timeout) => {
                state.expire_pending();
                deadline = None;
            }
            Ok(RawRead::Eof) => {
                empty_reads += 1;
                if empty_reads == MAX_EMPTY_READS {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "起動ACKの入力が終了しました",
                    ));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}

fn read_acknowledgement(input: &mut Option<RawInput>) -> io::Result<Vec<u8>> {
    if input.is_none() {
        *input = Some(RawInput::open()?);
    }
    let mut acknowledgement = Vec::new();
    let mut empty_reads = 0;
    loop {
        match input.as_mut().unwrap().read_packet(None, 1) {
            Ok(RawRead::Bytes(bytes)) if bytes == b"\n" || bytes == b"\r" => {
                return Ok(acknowledgement);
            }
            Ok(RawRead::Bytes(bytes)) => {
                empty_reads = 0;
                acknowledgement.extend(bytes);
            }
            Ok(RawRead::Eof) => {
                empty_reads += 1;
                if empty_reads == MAX_EMPTY_READS {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "起動診断の確認入力が終了しました",
                    ));
                }
            }
            Ok(RawRead::Timeout) => unreachable!("blocking diagnostic input"),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}
fn resume_after_acknowledgement(
    startup: &mut Startup,
    editor: &mut Editor,
    acknowledgement: Vec<u8>,
) -> Vec<Effect> {
    let mut effects = startup.interrupt_initial_confirmation(editor);
    effects.extend(apply_acknowledgement(startup, editor, acknowledgement));
    effects
}
fn apply_acknowledgement(
    startup: &mut Startup,
    editor: &mut Editor,
    mut acknowledgement: Vec<u8>,
) -> Vec<Effect> {
    let mut effects = Vec::new();
    if !acknowledgement.is_empty() {
        acknowledgement.push(b'\r');
        let mut decoder = crate::input::InputState::default();
        decoder.refresh(editor);
        decoder.push(&acknowledgement);
        decoder.finish();
        while let Some(decoded) = decoder.pop() {
            if let Some(event) = crate::app::decoded_event(decoded) {
                effects.extend(startup.handle(editor, event));
            }
        }
    }
    effects
}
fn interrupt_read(
    startup: &mut Startup,
    editor: &mut Editor,
    request: rv_engine::RequestId,
    reading: bool,
    signals: &crate::message_signals::MessageSignals,
    input: &mut Option<RawInput>,
) -> io::Result<Vec<Effect>> {
    let location = startup
        .initial_read_location()
        .map(|(source, line)| (source.to_path_buf(), line));
    let name = editor.startup_edit_read_name_text(request);
    editor.cancel_startup_file_read(request);
    if let (Some((source, line)), Some(name)) = (location, name) {
        rv_tui::startup_read_interrupt_at_stage(
            &mut io::stdout(),
            rv_engine::format_native_message(&name.to_bytes(), false).bytes(),
            &source,
            line,
            reading,
        )?;
        let acknowledgement = read_acknowledgement(input)?;
        signals.take();
        Ok(resume_after_acknowledgement(
            startup,
            editor,
            acknowledgement,
        ))
    } else {
        Ok(startup.handle(editor, Event::Interrupt))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn recursive_startup_input_accepts_a_real_sigint() {
        const CHILD: &str = "RV_STARTUP_RECURSION_SIGNAL_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "startup_terminal::tests::recursive_startup_input_accepts_a_real_sigint",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        // Only this isolated test process owns SIGINT and runs the recursive source.
        let mut before: libc::sigaction = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut before) },
            0
        );
        let previous_handler = before.sa_sigaction;
        let interrupter = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                let mut current: libc::sigaction = unsafe { std::mem::zeroed() };
                assert_eq!(
                    unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut current) },
                    0
                );
                if current.sa_sigaction != previous_handler {
                    break;
                }
                if std::time::Instant::now() >= deadline {
                    unsafe { libc::_exit(71) };
                }
                std::thread::yield_now();
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            assert_eq!(unsafe { libc::kill(libc::getpid(), libc::SIGINT) }, 0);
        });
        let mut editor = rv_engine::Editor::with_text("abc".into())
            .with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
        editor.set_register(
            rv_engine::RegisterName::new('a').unwrap(),
            rv_engine::Register {
                text: "@a".into(),
                kind: rv_engine::RegisterKind::Charwise,
            },
        );
        let mut startup = crate::config::Startup::new(
            "init.vim".into(),
            crate::config::parse_config(b"normal! @a\nset ic\n"),
            None,
        );
        let (sender, receiver) = std::sync::mpsc::channel();
        super::poll(
            &mut startup,
            &mut editor,
            80,
            24,
            (&sender, &receiver),
            &crate::journal::JournalService::new(sender.clone()),
        )
        .unwrap();
        interrupter.join().unwrap();
        assert!(startup.is_complete());
        assert_eq!(editor.buffer().text(), "abc");
        assert_eq!(
            editor.option("ic"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        assert_eq!(editor.queued_keys().count(), 0);
        let mut restored: libc::sigaction = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut restored) },
            0
        );
        assert_eq!(restored.sa_sigaction, previous_handler);
    }
}

#[cfg(test)]
mod io_interrupt_tests {
    #[test]
    fn a_blocked_startup_read_can_be_interrupted_before_its_producer_finishes() {
        run_fifo_case(false);
    }
    #[test]
    fn an_unrelated_response_does_not_end_the_interruptible_read_wait() {
        run_fifo_case(true);
    }
    fn run_fifo_case(unrelated: bool) {
        const CHILD: &str = "RV_STARTUP_FIFO_SIGNAL_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", if unrelated { "startup_terminal::io_interrupt_tests::an_unrelated_response_does_not_end_the_interruptible_read_wait" } else { "startup_terminal::io_interrupt_tests::a_blocked_startup_read_can_be_interrupted_before_its_producer_finishes" }])
                .env(CHILD, "1").output().unwrap();
            assert!(
                output.status.success(),
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        use std::{
            io::{Seek, Write},
            os::unix::fs::OpenOptionsExt,
            sync::{
                Arc,
                atomic::{AtomicBool, Ordering},
            },
        };
        let directory = tempfile::tempdir().unwrap();
        let fifo = directory.path().join("waiting");
        let cpath = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
        // This isolated process owns the signal disposition and its private FIFO.
        assert_eq!(unsafe { libc::mkfifo(cpath.as_ptr(), 0o600) }, 0);
        let mut before: libc::sigaction = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut before) },
            0
        );
        let previous_handler = before.sa_sigaction;
        let released = Arc::new(AtomicBool::new(false));
        let produced = released.clone();
        let pipe = fifo.clone();
        let producer = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                let mut disposition: libc::sigaction = unsafe { std::mem::zeroed() };
                assert_eq!(
                    unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut disposition) },
                    0
                );
                let blocked = std::fs::read_dir(format!("/proc/{}/task", std::process::id()))
                    .unwrap()
                    .filter_map(Result::ok)
                    .any(|entry| {
                        std::fs::read_to_string(entry.path().join("wchan"))
                            .is_ok_and(|state| state.trim() == "wait_for_partner")
                    });
                if disposition.sa_sigaction != previous_handler && blocked {
                    break;
                }
                if std::time::Instant::now() >= deadline {
                    unsafe { libc::_exit(73) };
                }
                std::thread::yield_now();
            }
            assert_eq!(unsafe { libc::kill(libc::getpid(), libc::SIGINT) }, 0);
            std::thread::sleep(std::time::Duration::from_millis(200));
            let mut writer = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(pipe)
                .unwrap();
            produced.store(true, Ordering::Release);
            writer.write_all(b"worker tail\n").unwrap();
        });
        let mut editor =
            rv_engine::Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
        let config = format!("edit! {}\nset ic\n", fifo.display());
        let mut startup = crate::config::Startup::new(
            "init.vim".into(),
            crate::config::parse_config(config.as_bytes()),
            None,
        );
        let (sender, receiver) = std::sync::mpsc::channel();
        if unrelated {
            sender
                .send(Ok(rv_engine::Event::FileLoaded {
                    request: rv_engine::RequestId(0),
                    result: Ok(rv_core::Loaded {
                        text: "unrelated".into(),
                        options: rv_core::FileOptions::default(),
                        readonly: false,
                        recovery: None,
                        roundtrip_warning: false,
                        meta: None,
                    }),
                }))
                .unwrap();
        }
        let mut acknowledgement = tempfile::tempfile().unwrap();
        acknowledgement.write_all(b"\n").unwrap();
        acknowledgement.rewind().unwrap();
        let input = crate::input::RawInput::from_fd(&acknowledgement).unwrap();
        super::poll_with_input(
            &mut startup,
            &mut editor,
            80,
            24,
            (&sender, &receiver),
            &crate::journal::JournalService::new(sender.clone()),
            Some(input),
        )
        .unwrap();
        assert!(
            !released.load(Ordering::Acquire),
            "startup waited for the producer after SIGINT"
        );
        assert!(startup.is_complete());
        assert_eq!(editor.buffer().text(), "");
        assert_eq!(
            editor.option("ic"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        assert_eq!(editor.ex_filename('%'), Some(fifo.as_path()));
        producer.join().unwrap();
        let late = receiver
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap()
            .unwrap();
        editor.handle(late);
        assert_eq!(editor.buffer().text(), "");
        assert_eq!(
            editor.option("ic"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}

#[cfg(test)]
mod eof_tests {
    fn isolated(name: &str, marker: &str) -> bool {
        if std::env::var_os(marker).is_some() {
            return false;
        }
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name])
            .env(marker, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        true
    }
    #[test]
    fn a_permanently_closed_initial_input_returns_without_running_the_source_tail() {
        if isolated(
            "startup_terminal::eof_tests::a_permanently_closed_initial_input_returns_without_running_the_source_tail",
            "RV_INITIAL_EOF_CHILD",
        ) {
            return;
        }
        let (done, finished) = std::sync::mpsc::channel();
        let watchdog = std::thread::spawn(move || {
            if finished
                .recv_timeout(std::time::Duration::from_secs(10))
                .is_err()
            {
                std::process::exit(74);
            }
        });
        let file = tempfile::tempfile().unwrap();
        let input = crate::input::RawInput::from_fd(&file).unwrap();
        let mut editor =
            rv_engine::Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
        let mut startup = crate::config::Startup::new(
            "init.vim".into(),
            crate::config::parse_config(b"s/^/Z/c\nset ic\n"),
            None,
        );
        let (sender, receiver) = std::sync::mpsc::channel();
        let error = super::poll_with_input(
            &mut startup,
            &mut editor,
            80,
            24,
            (&sender, &receiver),
            &crate::journal::JournalService::new(sender.clone()),
            Some(input),
        )
        .unwrap_err();
        done.send(()).unwrap();
        watchdog.join().unwrap();
        assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
        assert_eq!(editor.buffer().text(), "");
        assert_eq!(
            editor.option("ic"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        assert!(!startup.is_complete());
    }
    #[test]
    fn initial_raw_input_restores_the_tty_after_success_error_and_panic() {
        if isolated(
            "startup_terminal::eof_tests::initial_raw_input_restores_the_tty_after_success_error_and_panic",
            "RV_INITIAL_RAW_RESTORE_CHILD",
        ) {
            return;
        }
        use std::os::fd::{AsRawFd, FromRawFd};
        let (mut master, mut slave) = (-1, -1);
        // The isolated child owns stdin and both private PTY descriptors.
        assert_eq!(
            unsafe {
                libc::openpty(
                    &mut master,
                    &mut slave,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                )
            },
            0
        );
        let _master = unsafe { std::fs::File::from_raw_fd(master) };
        let slave = unsafe { std::fs::File::from_raw_fd(slave) };
        assert_eq!(unsafe { libc::dup2(slave.as_raw_fd(), 0) }, 0);
        let control_codes = || {
            let mut attributes = std::mem::MaybeUninit::<libc::termios>::uninit();
            assert_eq!(unsafe { libc::tcgetattr(0, attributes.as_mut_ptr()) }, 0);
            unsafe { attributes.assume_init() }.c_cc
        };
        let before_codes = control_codes();
        let before = rustix::termios::tcgetattr(std::io::stdin()).unwrap();
        assert!(
            before
                .local_modes
                .contains(rustix::termios::LocalModes::ICANON)
        );
        for mode in 0..3 {
            if mode == 2 {
                let panic = std::panic::catch_unwind(|| {
                    let _ = rv_tui::with_raw_input(|| -> std::io::Result<()> {
                        panic!("injected ACK panic")
                    });
                });
                assert!(panic.is_err());
            } else {
                let result = rv_tui::with_raw_input(|| {
                    let raw = rustix::termios::tcgetattr(std::io::stdin())?;
                    assert!(!raw.local_modes.intersects(
                        rustix::termios::LocalModes::ICANON | rustix::termios::LocalModes::ECHO
                    ));
                    if mode == 1 {
                        Err(std::io::Error::other("injected ACK error"))
                    } else {
                        Ok(42)
                    }
                });
                if mode == 1 {
                    assert_eq!(result.unwrap_err().to_string(), "injected ACK error");
                } else {
                    assert_eq!(result.unwrap(), 42);
                }
            }
            let after = rustix::termios::tcgetattr(std::io::stdin()).unwrap();
            assert_eq!(before.input_modes, after.input_modes);
            assert_eq!(before.output_modes, after.output_modes);
            assert_eq!(before.control_modes, after.control_modes);
            assert_eq!(before.local_modes, after.local_modes);
            assert_eq!(before_codes, control_codes());
            assert_eq!(before.line_discipline, after.line_discipline);
            assert_eq!(before.input_speed(), after.input_speed());
            assert_eq!(before.output_speed(), after.output_speed());
        }
    }
}
