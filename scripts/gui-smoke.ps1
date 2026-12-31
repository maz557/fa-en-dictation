# Local GUI startup smoke test: measures cold start to window and to mic/model "ready" status,
# checks the single-instance guard, then force-stops the test instance. ASCII-only source.
param([string]$Exe = "", [string]$WorkDir = "")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $WorkDir) { $WorkDir = $root }
Set-Location $WorkDir
if (-not $Exe) { $Exe = Join-Path $root "target\release\fa-en-dictation.exe" }
if (-not (Test-Path $Exe)) { throw "exe not found: $Exe" }

Add-Type @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class FaEnWinChild {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr parent, EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr hWnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr SendMessageW(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    public static bool ClickControlById(IntPtr parent, int id) {
        IntPtr found = IntPtr.Zero;
        EnumChildWindows(parent, (h, l) => {
            if (GetDlgCtrlID(h) == id) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        if (found == IntPtr.Zero) return false;
        SendMessageW(found, 0x00F5, IntPtr.Zero, IntPtr.Zero); // BM_CLICK
        return true;
    }
    public static string[] Texts(IntPtr parent) {
        var list = new List<string>();
        EnumChildWindows(parent, (h, l) => {
            var sb = new StringBuilder(2048);
            GetWindowTextW(h, sb, 2048);
            list.Add(sb.ToString());
            return true;
        }, IntPtr.Zero);
        return list.ToArray();
    }
}
"@

# "وضعیت: آماده" built from code points so this script stays ASCII-only.
$ready = -join (0x0648,0x0636,0x0639,0x06CC,0x062A,0x003A,0x0020,0x0622,0x0645,0x0627,0x062F,0x0647 | ForEach-Object { [char]$_ })

$sw = [System.Diagnostics.Stopwatch]::StartNew()
$p = Start-Process -FilePath $Exe -WorkingDirectory $WorkDir -PassThru
try {
  $deadline = (Get-Date).AddSeconds(20)
  $windowMs = $null
  while ((Get-Date) -lt $deadline) {
    $p.Refresh()
    if ($p.HasExited) { throw "GUI exited early with code $($p.ExitCode)" }
    if ($p.MainWindowHandle -ne [IntPtr]::Zero) { $windowMs = $sw.ElapsedMilliseconds; break }
    Start-Sleep -Milliseconds 25
  }
  if ($null -eq $windowMs) { throw "main window did not appear within 20s" }

  $readyMs = $null
  $texts = @()
  $clickedFirstRun = $false
  while ((Get-Date) -lt $deadline) {
    $p.Refresh()
    if ($p.HasExited) { throw "GUI exited before ready" }
    $h = $p.MainWindowHandle
    if ($h -ne [IntPtr]::Zero) {
      if (-not $clickedFirstRun -and [FaEnWinChild]::ClickControlById($h, 305)) {
        $clickedFirstRun = $true
        Start-Sleep -Milliseconds 80
        continue
      }
      $texts = [FaEnWinChild]::Texts($h)
      if ($texts -contains $ready) { $readyMs = $sw.ElapsedMilliseconds; break }
    }
    Start-Sleep -Milliseconds 50
  }
  if ($null -eq $readyMs) {
    $nonEmpty = @($texts | Where-Object { $_ -and $_.Length -lt 160 })
    throw "ready status not reached within 20s; child texts observed: $($nonEmpty.Count)"
  }

  $p2 = Start-Process -FilePath $Exe -WorkingDirectory $WorkDir -PassThru
  $exited = $p2.WaitForExit(5000)
  if (-not $exited) { try { Stop-Process -Id $p2.Id -Force } catch {} ; throw "second instance did not exit" }
  $p.Refresh()
  if ($p.HasExited) { throw "first instance exited after second launch" }

  Write-Output "gui_time_to_window_ms=$windowMs"
  Write-Output "gui_time_to_ready_ms=$readyMs"
  Write-Output "gui_first_run_clicked=$clickedFirstRun"
  Write-Output "single_instance_second_exit_code=$($p2.ExitCode)"
  Write-Output "first_instance_still_running=$(-not $p.HasExited)"
  Write-Output "GUI_SMOKE_OK"
} finally {
  if ($p -and -not $p.HasExited) { Stop-Process -Id $p.Id -Force }
}
