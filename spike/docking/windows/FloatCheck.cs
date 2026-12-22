// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

/// <summary>
/// Follows the top-level windows of one process from before they are shown: when each becomes
/// visible, where it is, and the colour of its pixels on the screen.
/// </summary>
public static class FloatCheck
{
    delegate bool EnumProc(IntPtr hwnd, IntPtr param);
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int L, T, R, B; }
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc proc, IntPtr param);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr hwnd, StringBuilder text, int max);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr hwnd, IntPtr dc);
    [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc, int x, int y);
    [DllImport("user32.dll")] static extern IntPtr SetProcessDpiAwarenessContext(IntPtr value);

    const int PerMonitorAwareV2 = -4;

    /// <summary>Polls for <paramref name="seconds"/> and returns one line per change.</summary>
    public static List<string> Watch(int pid, double seconds)
    {
        SetProcessDpiAwarenessContext(new IntPtr(PerMonitorAwareV2));
        var lines = new List<string>();
        var last = new Dictionary<IntPtr, string>();
        var clock = Stopwatch.StartNew();
        IntPtr screen = GetDC(IntPtr.Zero);
        string front = null;
        while (clock.Elapsed.TotalSeconds < seconds)
        {
            GetWindowThreadProcessId(GetForegroundWindow(), out uint frontPid);
            var frontTitle = new StringBuilder(200);
            if (frontPid == (uint)pid) GetWindowText(GetForegroundWindow(), frontTitle, frontTitle.Capacity);
            string nowFront = frontPid == (uint)pid ? frontTitle.ToString() : "another process";
            if (nowFront != front)
            {
                front = nowFront;
                lines.Add($"{clock.Elapsed.TotalMilliseconds,9:F1} ms  foreground: {front}");
            }
            EnumWindows((hwnd, _) =>
            {
                GetWindowThreadProcessId(hwnd, out uint owner);
                if (owner != (uint)pid) return true;
                var title = new StringBuilder(200);
                GetWindowText(hwnd, title, title.Capacity);
                if (!title.ToString().Contains("ocking spike")) return true;
                bool visible = IsWindowVisible(hwnd);
                GetWindowRect(hwnd, out Rect r);
                string state = $"{(visible ? "visible" : "hidden")} ({r.L}, {r.T}) {r.R - r.L} x {r.B - r.T}";
                if (visible)
                {
                    uint c = GetPixel(screen, r.L + (r.R - r.L) / 2, r.T + (r.B - r.T) * 3 / 4);
                    state += $" pixel #{c & 0xFF:X2}{(c >> 8) & 0xFF:X2}{(c >> 16) & 0xFF:X2}";
                }
                if (!last.TryGetValue(hwnd, out string before) || before != state)
                {
                    last[hwnd] = state;
                    lines.Add($"{clock.Elapsed.TotalMilliseconds,9:F1} ms  {title}: {state}");
                }
                return true;
            }, IntPtr.Zero);
            System.Threading.Thread.Sleep(1);
        }
        ReleaseDC(IntPtr.Zero, screen);
        return lines;
    }
}
