use {
  crate::support::stdio::{
    BufferMode,
    FileFlags,
    FileHandle,
    FileInner,
    fdio::FDIO
  },
  core::{cell::SyncUnsafeCell, ptr, sync::atomic::AtomicPtr}
};

#[inline]
const unsafe fn deref_std_unsized(
  d: &'static SyncUnsafeCell<dyn FileInner>
) -> &'static mut dyn FileInner {
  unsafe { &mut *d.get() }
}

#[inline]
const unsafe fn buf_to_ptr<const SIZE: usize>(
  b: &SyncUnsafeCell<[u8; SIZE]>
) -> *mut u8 {
  unsafe { (&mut *b.get()).as_mut_ptr() }
}

static STDERR_SIZED: SyncUnsafeCell<FDIO> = SyncUnsafeCell::new(FDIO(2));
static STDIN_SIZED: SyncUnsafeCell<FDIO> = SyncUnsafeCell::new(FDIO(0));
static STDOUT_SIZED: SyncUnsafeCell<FDIO> = SyncUnsafeCell::new(FDIO(1));

static STDERR_UNSIZED: &'static SyncUnsafeCell<dyn FileInner> = &STDERR_SIZED;
static STDIN_UNSIZED: &'static SyncUnsafeCell<dyn FileInner> = &STDIN_SIZED;
static STDOUT_UNSIZED: &'static SyncUnsafeCell<dyn FileInner> = &STDOUT_SIZED;

const STDIN_BUFSIZ: usize = 512;
const STDOUT_BUFSIZ: usize = 1024;

static STDIN_BUFFER: SyncUnsafeCell<[u8; STDIN_BUFSIZ]> =
  SyncUnsafeCell::new([0; STDIN_BUFSIZ]);
static STDOUT_BUFFER: SyncUnsafeCell<[u8; STDOUT_BUFSIZ]> =
  SyncUnsafeCell::new([0; STDOUT_BUFSIZ]);

static STDERR: SyncUnsafeCell<FileHandle> = SyncUnsafeCell::new(unsafe {
  FileHandle::fd(
    deref_std_unsized(STDERR_UNSIZED),
    ptr::null_mut(),
    0,
    BufferMode::None,
    FileFlags::append()
  )
});

static STDIN: SyncUnsafeCell<FileHandle> = SyncUnsafeCell::new(unsafe {
  FileHandle::fd(
    deref_std_unsized(STDIN_UNSIZED),
    buf_to_ptr(&STDIN_BUFFER),
    STDIN_BUFSIZ,
    BufferMode::Full,
    FileFlags::read()
  )
});

static STDOUT: SyncUnsafeCell<FileHandle> = SyncUnsafeCell::new(unsafe {
  FileHandle::fd(
    deref_std_unsized(STDOUT_UNSIZED),
    buf_to_ptr(&STDOUT_BUFFER),
    STDOUT_BUFSIZ,
    BufferMode::Line,
    FileFlags::append()
  )
});

#[unsafe(no_mangle)]
pub static rs_stderr: AtomicPtr<FileHandle> = AtomicPtr::new(STDERR.get());

#[unsafe(no_mangle)]
pub static rs_stdin: AtomicPtr<FileHandle> = AtomicPtr::new(STDIN.get());

#[unsafe(no_mangle)]
pub static rs_stdout: AtomicPtr<FileHandle> = AtomicPtr::new(STDOUT.get());
