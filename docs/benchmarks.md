# Scanner baseline

One local Windows 11 x64 machine, build 26300. Rust 1.100.1, release profile. The executable was 204.5 KiB.

After warming up, nine sequential invocations of `wintidy.exe scan --summary` took 355 ms median (311–375 ms range), including process launch, inventory, and exit. Median process CPU time was 172 ms; the highest observed peak working set was 15.8 MiB. Wall time was measured with a stopwatch around process start and exit; CPU and peak were read from the Windows process object. Short-run CPU accounting is coarse, and observed memory can undercount peaks on other runs. These are local baseline results, not promises.

There is no resident process and no GUI yet, so the existing idle GUI memory and CPU targets have not been tested. Repeat the same measurement after changes before claiming a performance improvement. Use summary mode to avoid recording local inventory names.

## Low-end and sign-in validation (planned)

- Run WinTidy on a Windows 11-supported low-end laptop; use a 4 GB, two-core VM as a repeatable additional check. Record the Windows build, CPU, RAM, storage, and power mode.
- Measure WinTidy launch-to-responsive time, idle CPU and working set over 60 seconds, and peak working set and elapsed time during a scan. Keep these separate from Windows startup measurements.
- For a before/after comparison, record the same time-to-responsive-desktop metric after sign-in over at least five comparable restarts per condition. Keep power mode, user account, update state, and workload stable; change one supported optional startup item at a time.
- Report the median and range, including no improvement or regressions, and confirm the startup entry can be restored. Do not mix restart data with cold boots or claim a firmware or pre-sign-in speedup.

## Desktop prototype smoke measurement

On the same Windows 11 PC, one hidden launch of the 277.5 KiB release desktop executable reached Win32 input idle in 582 ms. At the end of a 5-second no-scan sample it used 20.1 MiB working set with no measurable CPU time added over that interval. This is a startup smoke sample, not a visible-window idle benchmark or low-end hardware result. The intended benchmark remains a visible 60-second run on a low-end device.
