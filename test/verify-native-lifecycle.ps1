param(
  [string]$Executable = "src-tauri/target/release/pinora_studio.exe",
  [int]$StartupTimeoutSec = 10,
  [int]$ShutdownTimeoutSec = 6
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $Executable)) {
  throw "Executable not found: $Executable"
}

Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class StudioWindowProbe {
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder lpString, int nMaxCount);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    public const uint WM_CLOSE = 0x0010;

    public static IntPtr FindMainTauriWindow(int pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((hWnd, lParam) => {
            uint wpid;
            GetWindowThreadProcessId(hWnd, out wpid);
            if ((int)wpid == pid && IsWindowVisible(hWnd)) {
                var title = new StringBuilder(256);
                var cls = new StringBuilder(256);
                GetWindowText(hWnd, title, 256);
                GetClassName(hWnd, cls, 256);
                if (title.ToString() == "Pinora Studio" && cls.ToString() == "Tauri Window") {
                    found = hWnd;
                    return false;
                }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
"@

$exePath = (Resolve-Path -LiteralPath $Executable).Path
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("pinora-studio-lifecycle-" + [guid]::NewGuid().ToString("N"))
$homeDir = Join-Path $tmp "pinora_home"
$studioHome = Join-Path $tmp "studio_home"
$wvDir = Join-Path $tmp "webview2"
New-Item -ItemType Directory -Force -Path $homeDir, $studioHome, $wvDir | Out-Null

$proc = $null
try {
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $exePath
  $psi.WorkingDirectory = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
  $psi.UseShellExecute = $false
  $psi.Environment["PINORA_HOME"] = $homeDir
  $psi.Environment["PINORA_STUDIO_HOME"] = $studioHome
  $psi.Environment["WEBVIEW2_USER_DATA_FOLDER"] = $wvDir

  $proc = [System.Diagnostics.Process]::Start($psi)
  $hwnd = [IntPtr]::Zero
  $startupMs = -1
  $deadline = $StartupTimeoutSec * 1000
  while ($sw.ElapsedMilliseconds -lt $deadline) {
    Start-Sleep -Milliseconds 100
    $proc.Refresh()
    if ($proc.HasExited) { break }
    $hwnd = [StudioWindowProbe]::FindMainTauriWindow($proc.Id)
    if ($hwnd -ne [IntPtr]::Zero) {
      $startupMs = $sw.ElapsedMilliseconds
      break
    }
  }

  Start-Sleep -Seconds 2
  $proc.Refresh()
  $alive = -not $proc.HasExited
  if (-not $alive -or $hwnd -eq [IntPtr]::Zero) {
    throw "Studio failed to initialize visible Tauri window (alive=$alive hwnd=0x$($hwnd.ToInt64().ToString('X')))"
  }

  $wsMb = [math]::Round($proc.WorkingSet64 / 1MB, 2)
  $privMb = [math]::Round($proc.PrivateMemorySize64 / 1MB, 2)
  $cpu1 = $proc.TotalProcessorTime.TotalMilliseconds
  Start-Sleep -Seconds 3
  $proc.Refresh()
  $cpu2 = $proc.TotalProcessorTime.TotalMilliseconds
  $idleCpuDeltaMs = [math]::Round($cpu2 - $cpu1, 2)

  $wvChildren = @(Get-CimInstance Win32_Process -Filter "ParentProcessId=$($proc.Id)" -ErrorAction SilentlyContinue)
  $wvWsTotal = 0.0
  $wvPrivTotal = 0.0
  foreach ($child in $wvChildren) {
    $cp = Get-Process -Id $child.ProcessId -ErrorAction SilentlyContinue
    if ($cp) {
      $wvWsTotal += $cp.WorkingSet64 / 1MB
      $wvPrivTotal += $cp.PrivateMemorySize64 / 1MB
    }
  }

  $closeSw = [System.Diagnostics.Stopwatch]::StartNew()
  $posted = [StudioWindowProbe]::PostMessage($hwnd, [StudioWindowProbe]::WM_CLOSE, [IntPtr]::Zero, [IntPtr]::Zero)
  $graceful = $proc.WaitForExit($ShutdownTimeoutSec * 1000)
  $shutdownMs = $closeSw.ElapsedMilliseconds
  $forcedKill = $false
  if (-not $graceful) {
    $forcedKill = $true
    $proc.Kill()
    $proc.WaitForExit(3000) | Out-Null
  }
  $exitCode = $proc.ExitCode

  Start-Sleep -Milliseconds 700
  $remainingChildren = @(Get-CimInstance Win32_Process -Filter "ParentProcessId=$($proc.Id)" -ErrorAction SilentlyContinue)
  $locks = @(Get-ChildItem -Path $studioHome -Filter "*.lock" -ErrorAction SilentlyContinue)

  Write-Output ("EXE={0}" -f $exePath)
  Write-Output ("STARTUP_TO_HWND_MS={0} SHUTDOWN_MS={1} GRACEFUL={2} FORCED_KILL={3} EXIT_CODE={4}" -f $startupMs, $shutdownMs, $graceful, $forcedKill, $exitCode)
  Write-Output ("HOST_WS_MB={0} HOST_PRIV_MB={1} WV2_CHILD_COUNT={2} WV2_WS_MB={3} WV2_PRIV_MB={4} IDLE_3S_CPU_MS={5}" -f $wsMb, $privMb, $wvChildren.Count, [math]::Round($wvWsTotal, 2), [math]::Round($wvPrivTotal, 2), $idleCpuDeltaMs)
  Write-Output ("RETAINED_LOCKS={0} REMAINING_CHILDREN={1}" -f $locks.Count, $remainingChildren.Count)

  if (-not $graceful -or $exitCode -ne 0 -or $locks.Count -ne 0) {
    throw "Native lifecycle verification failed (graceful=$graceful exit=$exitCode locks=$($locks.Count))"
  }
} finally {
  if ($proc -and -not $proc.HasExited) {
    try { $proc.Kill() } catch {}
  }
  $cleaned = $false
  for ($j = 0; $j -lt 8; $j++) {
    Remove-Item -Recurse -Force -LiteralPath $tmp -ErrorAction SilentlyContinue
    if (-not (Test-Path -LiteralPath $tmp)) { $cleaned = $true; break }
    Start-Sleep -Milliseconds 400
  }
  Write-Output ("TEMP_CLEANED={0}" -f $cleaned)
}
