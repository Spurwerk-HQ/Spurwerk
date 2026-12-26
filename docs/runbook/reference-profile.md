# Reference profile

> **Doc type:** Living reference — current. Last reviewed: 2026-12-24.

The performance targets are measured on the reference hardware in the reference profile
([03](../plan/03-requirements.md) A2 and §4.17, O-52), which approximates a mid-range laptop. This
procedure applies each setting of the profile on that machine and checks, for every run, that it
was in effect. It was verified in the
[plan canvas spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/33) on 2026-12-18, whose
scripts in [`spike/plan-canvas/windows/`](https://github.com/Spurwerk-HQ/Spurwerk/tree/spike/plan-canvas/spike/plan-canvas/windows)
do the same steps. The [3D view spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/34) ran them
for its own program on 2026-12-18, from the branch
[`spike/view3d`](https://github.com/Spurwerk-HQ/Spurwerk/tree/spike/view3d/spike), where
`run-reference.ps1 -Exe` names the program under test, and the
[emergency-stop path spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/37) on 2026-12-19, from
the branch [`spike/emergency-stop`](https://github.com/Spurwerk-HQ/Spurwerk/tree/spike/emergency-stop/spike).

## 1. The machine

- Windows 11 Pro 10.0.26300, display scale 150 %.
- AMD Ryzen 9 9950X3D: two dies (CCDs) of eight cores each, two threads per core. Logical
  processors 0 to 15 share the 96 MiB L3 cache with 3D V-Cache, logical processors 16 to 31 the
  32 MiB L3 cache without it; the two threads of a core are adjacent logical processors.
- The processor's integrated AMD Radeon graphics and an NVIDIA GeForce RTX 5090. Both monitors are
  connected to the RTX 5090.

## 2. The settings

| Setting (03 §4.17) | How it is applied | How a run shows it was in effect |
|---|---|---|
| Rendering on the integrated GPU | The program under test picks the adapter: in its wgpu adapter list, the one whose name contains "Radeon" and that supports the window's surface, on Direct3D 12. Windows' per-app graphics preference is not used | The program logs the adapter it uses (`IntegratedGpu`, backend, driver); the GPU-engine counters show the process's 3D engine busy on the integrated GPU |
| Four cores with eight threads | The process affinity is set to `0x00FF0000` right after start: logical processors 16 to 23, cores 8 to 11 with both threads each, on the CCD without 3D V-Cache (chosen by @greluc on 2026-12-18) | The affinity read back from the process equals the mask; load shows on those logical processors only |
| Processor boost off | The power scheme "Spurwerk reference profile", a copy of High performance with the processor boost mode `PERFBOOSTMODE` 0 (disabled) on mains and battery, is active only while a run lasts; afterwards the scheme that was active before is restored (chosen by @greluc on 2026-12-18) | `PERFBOOSTMODE` reads 0; under load the processor counters show a frequency of at most 4,300 MHz, the base clock, and a processor performance of at most 100 % |
| A 1920 × 1080 window at 100 % scale | The program under test sets its UI scale to 1 (egui's zoom factor to the reciprocal of the native pixels per point) and then its inner size to 1920 × 1080 physical pixels; Windows' display scale stays at 150 % | The program logs the inner size in pixels and the pixels per point it draws with (1) |

The frames are rendered on the integrated GPU and shown on monitors that hang on the RTX 5090, so
Windows copies every presented frame across the two adapters: the integrated GPU's copy engine was
14 % busy in the A3 run. Results name this copy; it belongs to the profile as @greluc chose it on
2026-12-18.

## 3. Creating the power scheme

Once per machine, in PowerShell 7:

```powershell
$copy = powercfg /duplicatescheme SCHEME_MIN
$guid = [regex]::Match($copy, '[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}').Value
powercfg /changename $guid 'Spurwerk reference profile' 'High performance without processor boost, for measurements in the Spurwerk reference profile'
powercfg /setacvalueindex $guid SUB_PROCESSOR PERFBOOSTMODE 0
powercfg /setdcvalueindex $guid SUB_PROCESSOR PERFBOOSTMODE 0
```

`powercfg /list` then shows the scheme; `powercfg /qh $guid SUB_PROCESSOR PERFBOOSTMODE` shows the
current index 0 for mains and battery. The scheme stays on the machine and is not activated
outside a run.

## 4. A run

1. Note the active scheme (`powercfg /getactivescheme`) and activate the reference scheme with
   `powercfg /setactive <guid>`; wait two seconds.
2. Start the program under test with `Start-Process -PassThru` and set
   `$p.ProcessorAffinity = [IntPtr]0x00FF0000` at once; read it back after `$p.Refresh()`.
3. While it runs, sample once a second:
   - `Win32_PerfFormattedData_Counters_ProcessorInformation` for the logical processors `0,0` to
     `0,31`: `PercentProcessorTime`, `PercentProcessorPerformance`, `ProcessorFrequency`;
   - `Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine`, the instances
     `pid_<pid>_luid_<luid>_…_engtype_<engine>` of the process.
4. Restore the noted scheme, also when the run fails (a `finally` block), and check it with
   `powercfg /getactivescheme`.
5. Record with the result: the scheme and its `PERFBOOSTMODE`, the requested and the applied
   affinity, the busy share inside and outside the mask, the maximum frequency and processor
   performance under load, the mean busy share of each GPU engine of the process, and the
   adapter, window size and pixels per point the program logged.

The program under test for R-NF-1 is the benchmark `pan_and_zoom`. Build it before the run and start
the program that Cargo names, so that the affinity holds for it and not for Cargo:

```powershell
cargo bench --locked -p spwk-ui-canvas --bench pan_and_zoom --no-run
```

With the arguments `--adapter Radeon` it sets the window itself, plays the script and prints the
adapter, the window size, the pixels per point and the intervals between the frames, for each part of
the script and for the whole; the value for R-NF-1 is the 95th percentile of the whole script. A
program that reads the accessibility tree, such as a screen reader, adds to the time of every frame,
so note which of them run.

A LUID names an adapter only until the next restart. The integrated GPU is the adapter whose
`Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory` instance shows about 15 MiB of
dedicated memory.

## 5. What the plan canvas spike saw

- Every setting was in effect in each of its runs: the affinity was applied as requested, the
  frequency under load stayed at 4,300 MHz with a processor performance of at most 99 %, and the
  3D engine of the integrated GPU carried the frames (79 % busy in the A3 run).
- Four runs of the same A3 script gave a 95th percentile of the frame interval between 2.38 and
  2.44 ms.
- Every run had frame intervals of 7 to 10 ms about once a second; their source, possibly the
  counter sampling, was not isolated.

## 6. What the 3D view spike saw

- Every setting was in effect in each of its nine runs: the affinity was applied as requested, and
  the frequency under load stayed at 4,300 MHz with a processor performance of at most 100 %.
- The 3D engine of the integrated GPU was 86 to 100 % busy over a run, and its copy engine 2 to
  8 %: in the 3D view the integrated GPU, not the processor, sets the frame rate.
- Three runs of the same script gave a 95th percentile of the frame interval between 8.49 and
  8.65 ms, three with a shadow map rendered in every frame between 15.72 and 15.75 ms.

## 7. What the emergency-stop spike saw

- Every setting that applies to a program without a window was in effect in each of its runs: the
  affinity was applied as requested, and under load the frequency reached at most 4,300 MHz with a
  processor performance of at most 100 %.
- Another program in Windows' High priority class ran throughout, with most of its threads at
  priorities 13 to 15. It kept the logical processors outside the mask 55 to 90 % busy; the mask
  binds only the program under test, so the other program's threads could run inside it too. The
  results include that load; it is the likely cause of the one heartbeat that the latch at
  `THREAD_PRIORITY_HIGHEST` sent 43 ms late in the runs of the chosen design.
- On Windows a timed park (`std::thread::park_timeout`) ended only at the first tick of the system
  timer after its deadline, up to 15.6 ms late, while `std::thread::sleep` waits on a
  high-resolution timer: a program that keeps deadlines in milliseconds sleeps the last stretch.
- The fake peers ran in the same process at `THREAD_PRIORITY_TIME_CRITICAL`, since they stand in
  for other machines. A watchdog's stop to the serial peer was handed to the operating system
  within 0.8 ms of the deadline but arrived up to 15.7 ms after it, with no frame ahead of it; the
  rest lay in the pipe and the peer's emulation of the line, so a real line is measured with the
  serial backends after 1.0. Without `TCP_NODELAY` the stop to the TCP peer took no longer over
  loopback; over a LAN this is untested.

## 8. What the camera decoding spike saw

- The [camera decoding spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/200) ran
  75 valid runs on 2026-12-22 from the branch
  [`spike/camera-decoding`](https://github.com/Spurwerk-HQ/Spurwerk/tree/spike/camera-decoding/spike/camera-decoding);
  every setting was in effect in each of them.
- Builds and other batch work of other programs reached the logical processors inside the mask and
  spoilt two earlier passes. The spike's script therefore samples the processor time of every
  process and rejects a run during which one foreign process uses more than 0.7 logical processors,
  or during which other load exceeds both 15 % of the mask and 1.2 logical processors in all. These
  limits fit this machine's usual background programs and are no part of the profile.
- Other load in the mask during the valid runs lay between 0 and 15 %.
- The emulated cameras ran in Docker's virtual machine, outside the mask.

## 9. What the sandbox spike saw

- The [sandbox spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/228) of 2026-12-23 has **no run
  in the profile**. Builds of other programs kept most of the eight logical processors in the mask
  busy during nearly every run, so its script measured at once, bound to the mask but under the
  machine's active power scheme, and wrote the load beside every result. Its values are provisional
  (O-95).
- The median of one scenario differed between runs by up to a factor of eight. Two ways were
  therefore compared by running both at the same time, so that both saw the same load; those runs
  had no affinity set.
- Processes started side by side need their settings passed to each one: a shared environment
  variable mixed up the labels of a first series, which was discarded.
