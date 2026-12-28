using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

public static class MilanHostedDesktop
{
    public static uint RunStandardUserWorker(string image, string arguments, string directory)
    {
        // The restricted duplicate inherits this handle's access rights.
        const uint tokenAccess = 0x0001 | 0x0002 | 0x0008 | 0x0080;
        const uint disableMaximumPrivileges = 1;
        const int tokenIntegrityLevel = 25;

        SafeFileHandle parent;
        if (!OpenProcessToken(GetCurrentProcess(), tokenAccess, out parent))
            throw new Win32Exception();
        using (parent)
        {
            using (var administrators = new LocalSid("S-1-5-32-544"))
            using (var medium = new LocalSid("S-1-16-8192"))
            {
                var disabled = new SidAndAttributes { Sid = administrators.Address };
                SafeFileHandle token;
                if (!CreateRestrictedToken(parent, disableMaximumPrivileges, 1, ref disabled,
                    0, IntPtr.Zero, 0, IntPtr.Zero, out token))
                    throw new Win32Exception();
                using (token)
                {
                    var integrity = new SidAndAttributes { Sid = medium.Address, Attributes = 0x20 };
                    int labelSize = Marshal.SizeOf(typeof(SidAndAttributes));
                    if (!SetTokenInformation(token, tokenIntegrityLevel, ref integrity, labelSize + GetLengthSid(medium.Address)))
                        throw new Win32Exception();

                    // The worker keeps the current account and desktop, with the lower integrity label.
                    var startup = new StartupInfo { Size = Marshal.SizeOf(typeof(StartupInfo)), Desktop = @"winsta0\default" };
                    var commandLine = new StringBuilder("\"" + image + "\" " + arguments);
                    ProcessInformation child;
                    if (!CreateProcessAsUser(token, image, commandLine, IntPtr.Zero, IntPtr.Zero, false,
                        0x08000000, IntPtr.Zero, directory, ref startup, out child))
                        throw new Win32Exception();
                    using (var processHandle = new SafeFileHandle(child.Process, true))
                    using (var threadHandle = new SafeFileHandle(child.Thread, true))
                    {
                        uint wait = WaitForSingleObject(processHandle, 180000);
                        if (wait == 0x102)
                        {
                            if (!TerminateProcess(processHandle, 1))
                                throw new Win32Exception();
                            throw new TimeoutException("The hosted standard-user worker timed out.");
                        }
                        if (wait != 0)
                            throw new Win32Exception();
                        uint exitCode;
                        if (!GetExitCodeProcess(processHandle, out exitCode))
                            throw new Win32Exception();
                        return exitCode;
                    }
                }
            }
        }
    }

    private sealed class LocalSid : IDisposable
    {
        public readonly IntPtr Address;

        public LocalSid(string sid)
        {
            if (!ConvertStringSidToSid(sid, out Address))
                throw new Win32Exception();
        }

        public void Dispose()
        {
            LocalFree(Address);
        }
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct SidAndAttributes
    {
        public IntPtr Sid;
        public uint Attributes;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct StartupInfo
    {
        public int Size;
        public string Reserved, Desktop, Title;
        public int X, Y, XSize, YSize, XCountChars, YCountChars, FillAttribute, Flags;
        public short ShowWindow, ReservedSize;
        public IntPtr ReservedData, Input, Output, Error;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct ProcessInformation
    {
        public IntPtr Process, Thread;
        public int ProcessId, ThreadId;
    }

    [DllImport("kernel32.dll")]
    private static extern IntPtr GetCurrentProcess();

    [DllImport("kernel32.dll")]
    private static extern IntPtr LocalFree(IntPtr memory);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern uint WaitForSingleObject(SafeFileHandle process, uint milliseconds);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool TerminateProcess(SafeFileHandle process, uint exitCode);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool GetExitCodeProcess(SafeFileHandle process, out uint exitCode);

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool OpenProcessToken(IntPtr process, uint access, out SafeFileHandle token);

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool CreateRestrictedToken(SafeFileHandle parent, uint flags, uint sidCount,
        ref SidAndAttributes disabled, uint privileges, IntPtr deleted, uint restrictedCount,
        IntPtr restricted, out SafeFileHandle token);

    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool ConvertStringSidToSid(string sid, out IntPtr address);

    [DllImport("advapi32.dll")]
    private static extern int GetLengthSid(IntPtr sid);

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool SetTokenInformation(SafeFileHandle token, int kind, ref SidAndAttributes information, int size);

    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool CreateProcessAsUser(SafeFileHandle token, string application, StringBuilder commandLine,
        IntPtr processAttributes, IntPtr threadAttributes, bool inheritHandles, uint flags, IntPtr environment,
        string workDirectory, ref StartupInfo startup, out ProcessInformation process);
}
