using System.Diagnostics;
using System.Runtime.InteropServices;

namespace MrTypist.Services;

/// <summary>
/// Resolves the active foreground process name (without logging window titles or text)
/// with a 500ms cache so keyboard hook callbacks remain instantaneous.
/// </summary>
public sealed class ForegroundAppService
{
    private long _lastCheckTicks;
    private string _cachedApp = "Unknown";

    public string GetActiveAppName()
    {
        long now = Stopwatch.GetTimestamp();
        if ((now - _lastCheckTicks) < Stopwatch.Frequency / 2)
        {
            return _cachedApp;
        }

        _lastCheckTicks = now;
        try
        {
            IntPtr hwnd = GetForegroundWindow();
            if (hwnd == IntPtr.Zero) return _cachedApp;

            _ = GetWindowThreadProcessId(hwnd, out uint pid);
            if (pid == 0) return _cachedApp;

            using var proc = Process.GetProcessById((int)pid);
            _cachedApp = string.IsNullOrWhiteSpace(proc.ProcessName) ? "Unknown" : proc.ProcessName;
        }
        catch
        {
            // Keep last known app if process exited mid-query.
        }
        return _cachedApp;
    }

    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
}
