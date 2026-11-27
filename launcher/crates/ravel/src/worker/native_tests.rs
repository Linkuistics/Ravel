//! Fixed reader/worker-owner controls, reachable only from the private fixture.
use super::*;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mutation {
    Omitted,
    Performed,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Fault {
    #[default]
    None,
    Block(Mutation),
    FirstCreate,
    SecondCreate,
    CreatorRestore(Mutation),
    Stop(Mutation),
    Kill(Mutation),
    PollEio,
    PollEintr,
    PollLost,
    Running,
    /// Record reader/creator receipts only; inject nothing (E08).
    Observe,
}
#[derive(Default)]
struct Control {
    fault: Fault,
    poll_once: bool,
    protocol: Option<UnixStream>,
    physical: Vec<String>,
    product_polls_after_lost: usize,
    reported_lost: bool,
    reader_masks: Arc<Mutex<Vec<(bool, MaskReceipt)>>>,
    creator_before: Option<MaskReceipt>,
    creator_after: Option<MaskReceipt>,
    finished: Arc<Mutex<Vec<bool>>>,
    collected: Option<(usize, usize, Duration, Duration)>,
    /// The paired row's broken subject: the worker's wait/stop reports are
    /// discarded before they join the failure.
    drop_reports: bool,
    /// How far past its absolute bound the worker teardown may keep polling.
    slack: Duration,
    /// ECHILD no longer ends polling and numeric signalling.
    guard_broken: bool,
    /// F03's break: a reader creation/mask failure is ignored.
    ignore_reader_failures: bool,
    /// F03's mask fault belongs to diagnostic-reader creation. Rhai later
    /// creates a separate filesystem reader which must not retrigger it.
    diagnostic_readers_done: bool,
    /// How long the teardown actually took when its deadline expired.
    teardown_took: Option<Duration>,
}

pub(super) type ReaderSink = Arc<Mutex<Vec<(bool, MaskReceipt)>>>;
pub(super) type FinishedSink = Arc<Mutex<Vec<bool>>>;

#[derive(Clone, Debug)]
pub(super) struct MaskReceipt {
    raw: Vec<u8>,
    handled: u8,
}
fn mask_receipt() -> MaskReceipt {
    let mut mask = unsafe { std::mem::zeroed::<libc::sigset_t>() };
    assert_eq!(
        unsafe { libc::pthread_sigmask(libc::SIG_BLOCK, std::ptr::null(), &mut mask) },
        0
    );
    let mut handled = 0;
    for (index, signal) in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP]
        .into_iter()
        .enumerate()
    {
        let member = unsafe { libc::sigismember(&mask, signal) };
        assert!(member == 0 || member == 1);
        handled |= (member as u8) << index;
    }
    let raw = unsafe {
        std::slice::from_raw_parts(
            (&mask as *const libc::sigset_t).cast::<u8>(),
            std::mem::size_of_val(&mask),
        )
    }
    .to_vec();
    MaskReceipt { raw, handled }
}
pub(super) fn creator_before() {
    if active() {
        CONTROL.with(|c| c.borrow_mut().creator_before = Some(mask_receipt()));
    }
}
pub(super) fn creator_after() {
    if active() {
        CONTROL.with(|c| c.borrow_mut().creator_after = Some(mask_receipt()));
    }
}
pub(super) fn reader_sink() -> Option<ReaderSink> {
    active().then(|| CONTROL.with(|c| Arc::clone(&c.borrow().reader_masks)))
}
pub(super) fn record_reader(sink: Option<ReaderSink>, stdout: bool) {
    if let Some(sink) = sink {
        sink.lock().unwrap().push((stdout, mask_receipt()));
    }
}
pub(super) fn finished_sink() -> Option<FinishedSink> {
    active().then(|| CONTROL.with(|c| Arc::clone(&c.borrow().finished)))
}
/// A reader reached the end of its stream. Recorded before it reports done.
pub(super) fn record_finished(sink: Option<FinishedSink>, stdout: bool) {
    if let Some(sink) = sink {
        sink.lock().unwrap().push(stdout);
    }
}
/// The bounded collection's own receipt: how many readers it waited for, how
/// many completed within its window, the window and the time it actually took.
pub(super) fn collected(streams: usize, completed: usize, window: Duration, took: Duration) {
    if active() {
        CONTROL.with(|c| c.borrow_mut().collected = Some((streams, completed, window, took)));
    }
}
fn mask_json(mask: &MaskReceipt) -> serde_json::Value {
    json!({"handled": mask.handled, "raw": mask.raw})
}
/// Everything E08 reads at a boundary: the creator's masks around reader
/// creation, each reader's own mask taken on its thread, which readers reached
/// the end of their stream, and the bounded collection. Read-only.
pub(crate) fn reader_receipt() -> serde_json::Value {
    CONTROL.with(|c| {
        let c = c.borrow();
        let readers: Vec<_> = c
            .reader_masks
            .lock()
            .unwrap()
            .iter()
            .map(|(stdout, mask)| json!({"stdout": stdout, "mask": mask_json(mask)}))
            .collect();
        let finished: Vec<bool> = c.finished.lock().unwrap().clone();
        json!({
            "creatorBefore": c.creator_before.as_ref().map(mask_json),
            "creatorAfter": c.creator_after.as_ref().map(mask_json),
            "readers": readers,
            "finished": finished,
            "collect": c.collected.map(|(streams, completed, window, took)| json!({
                "streams": streams, "completed": completed,
                "windowMs": window.as_millis() as u64, "tookMs": took.as_millis() as u64,
            })),
        })
    })
}
thread_local! { static CONTROL: RefCell<Control> = RefCell::new(Control::default()); }

pub(crate) fn configure(case: &str) {
    // A row's named broken subject is a suffix on its fixed case name; the
    // repaired product has none. Each suffix puts exactly one defect in force.
    let (case, broken) = [
        ("-dropped", "report"),
        ("-slack", "deadline"),
        ("-unguarded", "identity"),
        ("-ignored", "ignored"),
    ]
    .into_iter()
    .find_map(|(suffix, kind)| case.strip_suffix(suffix).map(|base| (base, kind)))
    .unwrap_or((case, "repaired"));
    // F03's paired row: second reader creation omitted (EAGAIN) plus the
    // worker's own try_wait reported failed (EIO). Same fixed faults as S03's
    // poll-EIO row; only the identity and the assertions differ.
    let case = match case {
        "paired-second-create-poll-EIO" => "poll-EIO",
        other => other,
    };
    let fault = match case {
        "observe" => Fault::Observe,
        "block-omitted" => Fault::Block(Mutation::Omitted),
        "block-performed" => Fault::Block(Mutation::Performed),
        "first-create" => Fault::FirstCreate,
        "second-create" => Fault::SecondCreate,
        "restore-omitted" => Fault::CreatorRestore(Mutation::Omitted),
        "restore-performed" => Fault::CreatorRestore(Mutation::Performed),
        "stop-omitted" => Fault::Stop(Mutation::Omitted),
        "stop-performed" => Fault::Stop(Mutation::Performed),
        "kill-omitted" => Fault::Kill(Mutation::Omitted),
        "kill-performed" => Fault::Kill(Mutation::Performed),
        "poll-EIO" => Fault::PollEio,
        "poll-EINTR" => Fault::PollEintr,
        "poll-ECHILD" => Fault::PollLost,
        "always-running" => Fault::Running,
        _ => panic!("unknown fixed reader/worker case {case}"),
    };
    CONTROL.with(|c| {
        *c.borrow_mut() = Control {
            fault,
            drop_reports: broken == "report",
            slack: if broken == "deadline" {
                Duration::from_secs(1)
            } else {
                Duration::ZERO
            },
            guard_broken: broken == "identity",
            ignore_reader_failures: broken == "ignored",
            ..Control::default()
        }
    });
}
pub(super) fn active() -> bool {
    CONTROL.with(|c| c.borrow().fault != Fault::None)
}
/// A fault was configured, as opposed to observation only.
fn injected() -> bool {
    CONTROL.with(|c| !matches!(c.borrow().fault, Fault::None | Fault::Observe))
}
/// Observation for the private real-main fixture, injecting nothing.
pub(crate) fn observe() {
    configure("observe");
}
pub(super) fn deadline_slack() -> Duration {
    CONTROL.with(|c| c.borrow().slack)
}
pub(super) fn identity_guard_broken() -> bool {
    CONTROL.with(|c| c.borrow().guard_broken)
}
pub(super) fn teardown_took(took: Duration) {
    CONTROL.with(|c| c.borrow_mut().teardown_took = Some(took));
}
/// The worker teardown's own receipt: how long it ran when its bound expired.
pub(crate) fn teardown_receipt() -> Option<Duration> {
    CONTROL.with(|c| c.borrow().teardown_took)
}
/// F03's broken subject: the creation/mask failure never reaches admission.
pub(super) fn reader_reports(reports: Vec<String>) -> Vec<String> {
    let ignored = CONTROL.with(|c| {
        let mut c = c.borrow_mut();
        c.diagnostic_readers_done = true;
        c.ignore_reader_failures
    });
    if ignored { Vec::new() } else { reports }
}
pub(super) fn drop_wait_reports() -> bool {
    CONTROL.with(|c| c.borrow().drop_reports)
}
pub(crate) fn block_fault() -> Option<Mutation> {
    CONTROL.with(|c| match c.borrow().fault {
        Fault::Block(mode) if !c.borrow().diagnostic_readers_done => Some(mode),
        _ => None,
    })
}
pub(crate) fn restore_fault() -> Option<Mutation> {
    CONTROL.with(|c| match c.borrow().fault {
        Fault::CreatorRestore(mode) if !c.borrow().diagnostic_readers_done => Some(mode),
        _ => None,
    })
}
pub(super) fn omit_create(stdout: bool) -> bool {
    CONTROL.with(|c| {
        matches!(
            (c.borrow().fault, stdout),
            (Fault::FirstCreate, true) | (Fault::SecondCreate, false)
        ) || (!stdout
            && matches!(
                c.borrow().fault,
                Fault::Stop(_)
                    | Fault::Kill(_)
                    | Fault::PollEio
                    | Fault::PollEintr
                    | Fault::PollLost
                    | Fault::Running
            ))
    })
}
pub(super) fn child_started(child: &Child, protocol: &UnixStream) {
    if !injected() {
        return;
    }
    CONTROL.with(|c| {
        let mut c = c.borrow_mut();
        c.protocol = Some(protocol.try_clone().unwrap());
        c.physical.push(format!(
            "worker pid={} protocol fixture clone retained; TERM ignore applied before exec",
            child.id()
        ));
    });
}
pub(super) fn stop(pid: i32, signal: i32) -> i32 {
    CONTROL.with(|c| {
        let mut c = c.borrow_mut();
        assert!(!c.reported_lost, "product signalled after reported ECHILD");
        let mode = match (c.fault, signal) {
            (Fault::Stop(mode), libc::SIGTERM) | (Fault::Kill(mode), libc::SIGKILL) => Some(mode),
            _ => None,
        };
        let performed = mode != Some(Mutation::Omitted);
        let result = if performed { unsafe { libc::kill(pid, signal) } } else { 0 };
        let errno = (result == -1).then(|| io::Error::last_os_error().raw_os_error());
        c.physical.push(format!("stop pid={pid} signal={signal} performed={performed} result={result} errno={errno:?} reported_fault={mode:?}"));
        if mode.is_some() {
            #[cfg(target_vendor = "apple")]
            unsafe { *libc::__error() = libc::EPERM; }
            #[cfg(target_os = "linux")]
            unsafe { *libc::__errno_location() = libc::EPERM; }
            -1
        } else { result }
    })
}
pub(super) fn poll(child: &mut Child) -> io::Result<Option<ExitStatus>> {
    CONTROL.with(|c| {
        let mut c = c.borrow_mut();
        if c.reported_lost {
            c.product_polls_after_lost += 1;
            panic!("product signalled after reported ECHILD");
        }
        let fault = match c.fault {
            Fault::PollEio if !c.poll_once => Some(libc::EIO),
            Fault::PollEintr => Some(libc::EINTR),
            Fault::PollLost => Some(libc::ECHILD),
            _ => None,
        };
        c.poll_once = true;
        if let Some(error) = fault {
            c.physical.push(format!(
                "try_wait omitted to retain physical reservation; substituted errno={error}"
            ));
            if error == libc::ECHILD {
                c.reported_lost = true;
            }
            return Err(io::Error::from_raw_os_error(error));
        }
        if c.fault == Fault::Running {
            c.physical.push(
                "try_wait omitted to retain physical reservation; substituted running".into(),
            );
            return Ok(None);
        }
        let actual = child.try_wait();
        c.physical.push(format!(
            "actual try_wait pid={} result={actual:?}",
            child.id()
        ));
        actual
    })
}

pub(super) fn fixture_cleanup(child: &mut Child, product: &Teardown) {
    if !injected() {
        return;
    }
    eprintln!(
        "native worker product observation before fixture cleanup: pid={} status={:?} stops_failed={} reports={:?}",
        product.pid, product.status, product.stop_failed, product.reports
    );
    // The fixture alone retains a physical Child handle; substituted ECHILD
    // never released that actual reservation. No product ownership is restored.
    let until = Instant::now() + Duration::from_secs(2);
    let mut killed = false;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                eprintln!(
                    "native fixture actual reap pid={} status={status}",
                    child.id()
                );
                break;
            }
            Err(error) => panic!("native physical fixture ownership/reap failed: {error}"),
            Ok(None) => {}
        }
        if !killed {
            child.kill().unwrap();
            killed = true;
        }
        assert!(
            Instant::now() < until,
            "native physical fixture cleanup deadline expired"
        );
        thread::sleep(Duration::from_millis(1));
    }
    CONTROL.with(|c| {
        let mut c = c.borrow_mut();
        c.protocol.take();
        eprintln!("native worker physical receipts={:#?}", c.physical);
        let readers = c.reader_masks.lock().unwrap();
        eprintln!(
            "native creator before={:?} after={:?} readers={readers:?}",
            c.creator_before, c.creator_after
        );
        let expected = match c.fault {
            Fault::Block(_) | Fault::FirstCreate => 0,
            Fault::CreatorRestore(_) => 2,
            _ => 1,
        };
        assert_eq!(readers.len(), expected, "partial reader ownership was lost");
        for (_, mask) in readers.iter() {
            assert_eq!(mask.handled, 7, "reader became signal-eligible");
            assert!(!mask.raw.is_empty());
        }
        let before = c.creator_before.as_ref().unwrap();
        let after = c.creator_after.as_ref().unwrap();
        assert_eq!(
            before.handled, 0,
            "fixed reader fixture must enter unblocked"
        );
        match c.fault {
            Fault::Block(Mutation::Performed) | Fault::CreatorRestore(Mutation::Omitted) => {
                assert_eq!(after.handled, 7)
            }
            _ => assert_eq!(
                after.raw, before.raw,
                "creator did not regain its actual previous mask"
            ),
        }
        assert_eq!(c.product_polls_after_lost, 0);
    });
}

/// One row: the repaired product must hold every claim, and the row's named
/// broken subject must fail the named one. `$kind` is the fixed suffix that puts
/// exactly one defect in force; `$claim` is what that defect must be seen to
/// violate. A broken run that fails any other way is not a detection. `$id` is
/// the manifest identity the row's two records are filed under.
macro_rules! reader_case {
    ($name:ident, $id:literal, $fault:literal, $kind:literal, $claim:literal) => {
        #[test]
        fn $name() {
            let repaired = std::panic::catch_unwind(|| {
                admission_tests::cases(&["native-reader"], &[$fault], &["front"]);
            });
            crate::native_barrier::row($id, "repaired", repaired.is_ok(), $fault);
            if let Err(payload) = repaired {
                std::panic::resume_unwind(payload);
            }
            let detected = admission_tests::detection(concat!($fault, "-", $kind), $claim);
            crate::native_barrier::row(
                $id,
                concat!("broken:", $kind),
                detected.is_err(),
                &format!("named claim {}; {:?}", $claim, detected),
            );
            if let Err(message) = detected {
                panic!("{message}");
            }
        }
    };
}
reader_case!(
    native_f03_block_omitted,
    "F03__operation=reader-block__mode=omit-EIO",
    "block-omitted",
    "ignored",
    "no-managed-start"
);
reader_case!(
    native_f03_block_performed,
    "F03__operation=reader-block__mode=perform-report-EIO",
    "block-performed",
    "ignored",
    "no-managed-start"
);
reader_case!(
    native_f03_first_create,
    "F03__operation=first-create__mode=omit-EAGAIN",
    "first-create",
    "ignored",
    "no-managed-start"
);
reader_case!(
    native_f03_second_create,
    "F03__operation=second-create__mode=omit-EAGAIN",
    "second-create",
    "ignored",
    "no-managed-start"
);
reader_case!(
    native_f03_restore_omitted,
    "F03__operation=creator-restore__mode=omit-EIO",
    "restore-omitted",
    "ignored",
    "no-managed-start"
);
reader_case!(
    native_f03_restore_performed,
    "F03__operation=creator-restore__mode=perform-report-EIO",
    "restore-performed",
    "ignored",
    "no-managed-start"
);
reader_case!(
    native_s03_stop_omitted,
    "S03__operation=PID-stop-EPERM__mode=omit__primary=second-reader-EAGAIN",
    "stop-omitted",
    "dropped",
    "stop-report-retained"
);
reader_case!(
    native_s03_stop_performed,
    "S03__operation=PID-stop-EPERM__mode=perform-report__primary=second-reader-EAGAIN",
    "stop-performed",
    "dropped",
    "stop-report-retained"
);
reader_case!(
    native_s03_kill_omitted,
    "S03__operation=PID-kill-EPERM__mode=omit__primary=second-reader-EAGAIN",
    "kill-omitted",
    "dropped",
    "kill-report-retained"
);
reader_case!(
    native_s03_kill_performed,
    "S03__operation=PID-kill-EPERM__mode=perform-report__primary=second-reader-EAGAIN",
    "kill-performed",
    "dropped",
    "kill-report-retained"
);
reader_case!(
    native_s03_poll_eio,
    "S03__operation=try-wait-EIO__mode=report__primary=second-reader-EAGAIN",
    "poll-EIO",
    "dropped",
    "wait-report-retained"
);
reader_case!(
    native_s03_poll_eintr,
    "S03__operation=EINTR-until-deadline__mode=report__primary=second-reader-EAGAIN",
    "poll-EINTR",
    "slack",
    "absolute-deadline"
);
// The guard break keeps polling a released identity; the instrument's own
// refusal to answer after a reported ECHILD names that.
reader_case!(
    native_s03_poll_echild,
    "S03__operation=ECHILD__mode=report__primary=second-reader-EAGAIN",
    "poll-ECHILD",
    "unguarded",
    "product signalled after reported ECHILD"
);
reader_case!(
    native_s03_running,
    "S03__operation=always-running__mode=report__primary=second-reader-EAGAIN",
    "always-running",
    "slack",
    "absolute-deadline"
);

/// F03's paired failure: the omitted second reader creation and the worker's
/// own wait report, both surviving. The broken subject discards the worker's
/// reports, which the fixture's assertion for the pair rejects.
#[test]
fn native_paired_f03_second_create_keeps_the_worker_wait_report() {
    const ID: &str =
        "paired__case=F03-second-create-worker-wait-report__mode=omit-primary-report-secondary";
    let repaired = std::panic::catch_unwind(|| {
        admission_tests::cases(
            &["native-reader"],
            &["paired-second-create-poll-EIO"],
            &["front"],
        );
    });
    crate::native_barrier::row(
        ID,
        "repaired",
        repaired.is_ok(),
        "paired-second-create-poll-EIO",
    );
    if let Err(payload) = repaired {
        std::panic::resume_unwind(payload);
    }
    let detected = admission_tests::detection(
        "paired-second-create-poll-EIO-dropped",
        "worker-wait-report-retained",
    );
    crate::native_barrier::row(
        ID,
        "broken:dropped",
        detected.is_err(),
        &format!("{detected:?}"),
    );
    if let Err(message) = detected {
        panic!("{message}");
    }
}

/// E08's private worker: the real protocol, with a deliberately escaped
/// pipe-holder. Runs from the real-main fixture binary, never installed.
///
/// With a holder socket it first hands its stdout to the *controller*, which
/// spawns and owns a holder process on that pipe and acknowledges. The worker
/// then finishes the conversation and exits, so the pipe's last writer is the
/// controller's holder, not anything the product owns.
pub(crate) fn e08_worker() -> ! {
    let selection: Value =
        serde_json::from_slice(&fs::read(std::env::var_os("K28_E08_SELECTION").unwrap()).unwrap())
            .unwrap();
    let mut channel = unsafe { UnixStream::from_raw_fd(CHANNEL_FD) };
    write_frame(
        &mut channel,
        &json!({"type":"hello","protocol":crate::languages::rhai_worker::PROTOCOL,"packageVersion":PACKAGE_VERSION,"buildId":crate::languages::rhai_worker::BUILD_ID,"rhaiVersion":crate::languages::rhai_worker::RHAI_VERSION}),
    )
    .unwrap();
    let evaluate = read_frame(&mut channel, 1_048_576).unwrap();
    assert_eq!(evaluate["type"], "evaluate");
    assert_eq!(
        evaluate["protocol"],
        crate::languages::rhai_worker::PROTOCOL
    );
    println!("owner stdout");
    eprintln!("owner stderr");
    if let Some(socket) = std::env::var_os("K28_E08_HOLDER")
        && let Err(error) = crate::native_barrier::send_descriptor(Path::new(&socket), 1)
    {
        eprintln!("e08 worker: holder handoff failed: {error}");
        std::process::exit(70);
    }
    write_frame(
        &mut channel,
        &json!({"type":"selection","version":"native-entry","result":selection}),
    )
    .unwrap();
    // The front closes the protocol after reading the selection.
    let mut byte = [0];
    let _ = channel.read(&mut byte);
    std::process::exit(0);
}
