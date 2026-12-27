[CmdletBinding()]
param([int]$MilanProcessId = 0)

$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text;

public static class MilanDesktopContext {
    [StructLayout(LayoutKind.Sequential)] struct LastInput { public uint size, time; }
    [StructLayout(LayoutKind.Sequential)] struct GuiThread {
        public uint size, flags;
        public IntPtr active, focus, capture, menuOwner, moveSize, caret;
        public int left, top, right, bottom;
    }
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LastInput info);
    [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint thread, ref GuiThread info);
    [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint action, uint parameter, out uint value, uint flags);
    [DllImport("user32.dll")] static extern IntPtr GetThreadDesktop(uint thread);
    [DllImport("user32.dll")] static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);
    [DllImport("user32.dll")] static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool GetUserObjectInformation(IntPtr handle, int index, StringBuilder value, int length, out int written);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, int process);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
    [DllImport("advapi32.dll")] static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);
    [DllImport("advapi32.dll")] static extern bool GetTokenInformation(IntPtr token, int kind, IntPtr info, uint length, out uint required);

    static string DesktopName(IntPtr desktop) {
        if (desktop == IntPtr.Zero) return null;
        var name = new StringBuilder(128);
        int written;
        return GetUserObjectInformation(desktop, 2, name, name.Capacity * 2, out written) ? name.ToString() : null;
    }

    public static string Integrity(int pid) {
        var process = OpenProcess(0x1000, false, pid);
        if (process == IntPtr.Zero) return null;
        try {
            IntPtr token;
            if (!OpenProcessToken(process, 8, out token)) return null;
            try {
                uint length;
                GetTokenInformation(token, 25, IntPtr.Zero, 0, out length);
                if (length == 0 || length > 1024) return null;
                var buffer = Marshal.AllocHGlobal((int)length);
                try {
                    if (!GetTokenInformation(token, 25, buffer, length, out length)) return null;
                    return new SecurityIdentifier(Marshal.ReadIntPtr(buffer)).Value;
                } finally { Marshal.FreeHGlobal(buffer); }
            } finally { CloseHandle(token); }
        } finally { CloseHandle(process); }
    }

    public static object Read(int worker, int milan) {
        uint owner;
        var foreground = GetForegroundWindow();
        var thread = GetWindowThreadProcessId(foreground, out owner);
        var gui = new GuiThread { size = (uint)Marshal.SizeOf(typeof(GuiThread)) };
        bool guiKnown = thread != 0 && GetGUIThreadInfo(thread, ref gui);
        var input = new LastInput { size = (uint)Marshal.SizeOf(typeof(LastInput)) };
        bool inputKnown = GetLastInputInfo(ref input);
        uint timeout;
        bool timeoutKnown = SystemParametersInfo(0x2000, 0, out timeout, 0);
        var handle = OpenInputDesktop(0, false, 1);
        string inputDesktop;
        try { inputDesktop = DesktopName(handle); }
        finally { if (handle != IntPtr.Zero) CloseDesktop(handle); }
        string workerDesktop = DesktopName(GetThreadDesktop(GetCurrentThreadId()));
        return new {
            HasForeground = foreground != IntPtr.Zero,
            WorkerIsForeground = owner == worker,
            MilanIsForeground = milan > 0 && owner == milan,
            MenuActive = guiKnown ? (bool?)((gui.flags & 0x1c) != 0) : null,
            InputAgeMs = inputKnown ? (uint?)unchecked((uint)Environment.TickCount - input.time) : null,
            ForegroundLockMs = timeoutKnown ? (uint?)timeout : null,
            InputIsDefault = inputDesktop == null ? (bool?)null : inputDesktop == "Default",
            WorkerOnInputDesktop = inputDesktop == null || workerDesktop == null ? (bool?)null : inputDesktop == workerDesktop
        };
    }
}
'@

$worker = Get-Process -Id $PID
$milan = if ($MilanProcessId -gt 0) { Get-Process -Id $MilanProcessId }
$state = [pscustomobject]@{
    WorkerSession = $worker.SessionId
    WorkerIntegrity = [MilanDesktopContext]::Integrity($PID)
    MilanSession = $milan.SessionId
    MilanIntegrity = $(if ($milan) { [MilanDesktopContext]::Integrity($MilanProcessId) } else { $null })
    Desktop = [MilanDesktopContext]::Read($PID, $MilanProcessId)
}
$state | ConvertTo-Json -Depth 4
