// On x86-64, the following registers are used for args 1-6:
// arg1: %rdi
// arg2: %rsi
// arg3: %rdx
// arg4: %r10
// arg5: %r8
// arg6: %r9
//
// rax is used for both the syscall number and the syscall return value.
//
// rcx and r11 are always clobbered. syscalls can also modify memory. With the
// `asm!()` macro, it is assumed that memory is clobbered unless the nomem
// option is specified.
//
// This is also used for x32, where `usize` is only 32 bits wide. The registers
// are still 64 bits wide, and `asm!()` leaves the upper bits of a register
// undefined when given a smaller value, so every input is zero-extended to
// `u64` first.
use core::arch::asm;

/// Issues a raw system call with 0 arguments.
///
/// # Safety
///
/// Running a system call is inherently unsafe. It is the caller's
/// responsibility to ensure safety.
#[inline]
pub unsafe fn syscall0(n: usize) -> usize {
    let mut ret: u64;
    asm!(
        "syscall",
        inlateout("rax") n as u64 => ret,
        out("rcx") _, // rcx is used to store old rip
        out("r11") _, // r11 is used to store old rflags
        options(nostack, preserves_flags)
    );
    ret as usize
}

/// Issues a raw system call with 1 argument.
///
/// # Safety
///
/// Running a system call is inherently unsafe. It is the caller's
/// responsibility to ensure safety.
#[inline]
pub unsafe fn syscall1(n: usize, arg1: usize) -> usize {
    let mut ret: u64;
    asm!(
        "syscall",
        inlateout("rax") n as u64 => ret,
        in("rdi") arg1 as u64,
        out("rcx") _, // rcx is used to store old rip
        out("r11") _, // r11 is used to store old rflags
        options(nostack, preserves_flags)
    );
    ret as usize
}

/// Issues a raw system call with 2 arguments.
///
/// # Safety
///
/// Running a system call is inherently unsafe. It is the caller's
/// responsibility to ensure safety.
#[inline]
pub unsafe fn syscall2(n: usize, arg1: usize, arg2: usize) -> usize {
    let mut ret: u64;
    asm!(
        "syscall",
        inlateout("rax") n as u64 => ret,
        in("rdi") arg1 as u64,
        in("rsi") arg2 as u64,
        out("rcx") _, // rcx is used to store old rip
        out("r11") _, // r11 is used to store old rflags
        options(nostack, preserves_flags)
    );
    ret as usize
}

/// Issues a raw system call with 3 arguments.
///
/// # Safety
///
/// Running a system call is inherently unsafe. It is the caller's
/// responsibility to ensure safety.
#[inline]
pub unsafe fn syscall3(
    n: usize,
    arg1: usize,
    arg2: usize,
    arg3: usize,
) -> usize {
    let mut ret: u64;
    asm!(
        "syscall",
        inlateout("rax") n as u64 => ret,
        in("rdi") arg1 as u64,
        in("rsi") arg2 as u64,
        in("rdx") arg3 as u64,
        out("rcx") _, // rcx is used to store old rip
        out("r11") _, // r11 is used to store old rflags
        options(nostack, preserves_flags)
    );
    ret as usize
}

/// Issues a raw system call with 4 arguments.
///
/// # Safety
///
/// Running a system call is inherently unsafe. It is the caller's
/// responsibility to ensure safety.
#[inline]
pub unsafe fn syscall4(
    n: usize,
    arg1: usize,
    arg2: usize,
    arg3: usize,
    arg4: usize,
) -> usize {
    let mut ret: u64;
    asm!(
        "syscall",
        inlateout("rax") n as u64 => ret,
        in("rdi") arg1 as u64,
        in("rsi") arg2 as u64,
        in("rdx") arg3 as u64,
        in("r10") arg4 as u64,
        out("rcx") _, // rcx is used to store old rip
        out("r11") _, // r11 is used to store old rflags
        options(nostack, preserves_flags)
    );
    ret as usize
}

/// Issues a raw system call with 5 arguments.
///
/// # Safety
///
/// Running a system call is inherently unsafe. It is the caller's
/// responsibility to ensure safety.
#[inline]
pub unsafe fn syscall5(
    n: usize,
    arg1: usize,
    arg2: usize,
    arg3: usize,
    arg4: usize,
    arg5: usize,
) -> usize {
    let mut ret: u64;
    asm!(
        "syscall",
        inlateout("rax") n as u64 => ret,
        in("rdi") arg1 as u64,
        in("rsi") arg2 as u64,
        in("rdx") arg3 as u64,
        in("r10") arg4 as u64,
        in("r8")  arg5 as u64,
        out("rcx") _, // rcx is used to store old rip
        out("r11") _, // r11 is used to store old rflags
        options(nostack, preserves_flags)
    );
    ret as usize
}

/// Issues a raw system call with 6 arguments.
///
/// # Safety
///
/// Running a system call is inherently unsafe. It is the caller's
/// responsibility to ensure safety.
#[inline]
pub unsafe fn syscall6(
    n: usize,
    arg1: usize,
    arg2: usize,
    arg3: usize,
    arg4: usize,
    arg5: usize,
    arg6: usize,
) -> usize {
    let mut ret: u64;
    asm!(
        "syscall",
        inlateout("rax") n as u64 => ret,
        in("rdi") arg1 as u64,
        in("rsi") arg2 as u64,
        in("rdx") arg3 as u64,
        in("r10") arg4 as u64,
        in("r8")  arg5 as u64,
        in("r9")  arg6 as u64,
        out("rcx") _, // rcx is used to store old rip
        out("r11") _, // r11 is used to store old rflags
        options(nostack, preserves_flags)
    );
    ret as usize
}
