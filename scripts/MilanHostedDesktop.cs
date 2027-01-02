using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text;
using Microsoft.Win32.SafeHandles;

public static class MilanHostedDesktop
{
    public static uint RunStandardUserWorker(string image, string arguments, string directory)
    {
        return RunRestricted(image, arguments, directory, false, false, 180000, 7, false);
    }

    public static string CurrentIntegritySid()
    {
        const uint tokenQuery = 0x0008;
        SafeFileHandle token;
        if (!OpenProcessToken(GetCurrentProcess(), tokenQuery, out token))
            throw new Win32Exception();
        using (token)
            return IntegritySid(token);
    }

    private static string IntegritySid(SafeFileHandle token)
    {
        const int tokenIntegrityLevel = 25;
        const int insufficientBuffer = 122;
            int length;
            if (GetTokenInformation(token, tokenIntegrityLevel, IntPtr.Zero, 0, out length) ||
                Marshal.GetLastWin32Error() != insufficientBuffer || length <= 0 || length > 1024)
                throw new InvalidOperationException("Could not determine the integrity label buffer size.");
            IntPtr information = Marshal.AllocHGlobal(length);
            try
            {
                if (!GetTokenInformation(token, tokenIntegrityLevel, information, length, out length))
                    throw new Win32Exception();
                return new SecurityIdentifier(Marshal.ReadIntPtr(information)).Value;
            }
            finally
            {
                Marshal.FreeHGlobal(information);
            }
    }

    public static uint ProbeStandardUserProcess(string image, string arguments, string directory,
        bool inheritDesktop, bool tokenEnvironment)
    {
        return RunRestricted(image, arguments, directory, inheritDesktop, tokenEnvironment, 15000, 7);
    }

    public static uint ProbeTokenRestriction(string image, string directory, int restrictions)
    {
        if (restrictions < -1 || restrictions > 7)
            throw new ArgumentOutOfRangeException("restrictions");
        return RunRestricted(image, "/user", directory, false, false, 15000, restrictions);
    }

    public static uint ProbeBootstrap(string image, string directory, bool disableAdministrators, bool noWindow)
    {
        return RunRestricted(image, "", directory, false, false, 15000,
            disableAdministrators ? 1 : -1, noWindow);
    }

    public static uint ProbeCurrentConsole(string image, string arguments, string directory)
    {
        var startup = new StartupInfo { Size = Marshal.SizeOf(typeof(StartupInfo)) };
        var command = new StringBuilder("\"" + image + "\" " + arguments);
        ProcessInformation child;
        if (!CreateProcess(image, command, IntPtr.Zero, IntPtr.Zero, false, 0,
            IntPtr.Zero, directory, ref startup, out child))
            throw new Win32Exception();
        return WaitForProbe(child, 15000);
    }

    public static string WindowStationName()
    {
        return UserObjectName(GetProcessWindowStation());
    }

    public static string ThreadDesktopName()
    {
        return UserObjectName(GetThreadDesktop(GetCurrentThreadId()));
    }

    private static string UserObjectName(IntPtr handle)
    {
        const int nameInformation = 2;
        var result = new StringBuilder(256);
        int needed;
        if (handle == IntPtr.Zero || !GetUserObjectInformation(handle, nameInformation, result, result.Capacity * 2, out needed))
            throw new Win32Exception();
        return result.ToString();
    }

    private static uint RunRestricted(string image, string arguments, string directory,
        bool inheritDesktop, bool tokenEnvironment, uint waitMilliseconds, int restrictions, bool noWindow = true)
    {
        return WithToken(restrictions, token => RunChild(token, image, arguments, directory,
            inheritDesktop, tokenEnvironment, waitMilliseconds, noWindow));
    }

    private static uint WithToken(int restrictions, Func<SafeFileHandle, uint> run)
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
            if (restrictions == -1)
                return run(parent);

            using (var administrators = new LocalSid("S-1-5-32-544"))
            using (var medium = new LocalSid("S-1-16-8192"))
            {
                var disabled = new SidAndAttributes { Sid = administrators.Address };
                SafeFileHandle token;
                uint flags = (restrictions & 2) != 0 ? disableMaximumPrivileges : 0;
                uint disabledCount = (restrictions & 1) != 0 ? 1U : 0U;
                if (!CreateRestrictedToken(parent, flags, disabledCount, ref disabled,
                    0, IntPtr.Zero, 0, IntPtr.Zero, out token))
                    throw new Win32Exception();
                using (token)
                {
                    var integrity = new SidAndAttributes { Sid = medium.Address, Attributes = 0x20 };
                    int labelSize = Marshal.SizeOf(typeof(SidAndAttributes));
                    if ((restrictions & 4) != 0 && !SetTokenInformation(token, tokenIntegrityLevel, ref integrity, labelSize + GetLengthSid(medium.Address)))
                        throw new Win32Exception();
                    return run(token);
                }
            }
        }
    }

    public static uint RunStandardUserApplication(string image, string profile, string readyPath, string stopPath, int port)
    {
        if (port != 0 && (port < 1024 || port > 65535))
            throw new ArgumentOutOfRangeException("port");
        return WithToken(7, token => {
            var startup = new StartupInfo { Size = Marshal.SizeOf(typeof(StartupInfo)), Desktop = @"winsta0\default" };
            var command = new StringBuilder("\"" + image + "\"");
            var overrides = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase) {
                { "LOCALAPPDATA", Path.Combine(profile, "local") },
                { "APPDATA", Path.Combine(profile, "roaming") },
                { "MILAN_REQUIRE_DRIVE_D", "1" },
                { "MILAN_PROFILE_ROOT", profile },
                { "WEBVIEW2_USER_DATA_FOLDER", Path.Combine(profile, "webview") }
            };
            if (port != 0)
                overrides["WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"] = "--remote-debugging-port=" +
                    port.ToString(CultureInfo.InvariantCulture) + " --remote-debugging-address=127.0.0.1";
            const uint createSuspendedWithUnicodeEnvironment = 0x00000004 | 0x00000400;
            var environment = CreateProbeEnvironment(token, profile, overrides);
            ProcessInformation child;
            try
            {
                if (!CreateProcessAsUser(token, image, command, IntPtr.Zero, IntPtr.Zero, false,
                    createSuspendedWithUnicodeEnvironment, environment, profile, ref startup, out child))
                    throw new Win32Exception(Marshal.GetLastWin32Error(), "CreateProcessAsUser for packaged Milan");
            }
            finally { Marshal.FreeHGlobal(environment); }

            using (var process = new SafeFileHandle(child.Process, true))
            using (var thread = new SafeFileHandle(child.Thread, true))
            {
                try
                {
                    VerifyStandardChild(process, child.ProcessId);
                    if (ResumeThread(thread) == uint.MaxValue)
                        throw new Win32Exception(Marshal.GetLastWin32Error(), "ResumeThread for packaged Milan");
                    File.WriteAllText(readyPath + ".tmp", "{\"pid\":" + child.ProcessId.ToString(CultureInfo.InvariantCulture) +
                        ",\"standardUser\":true,\"integritySid\":\"S-1-16-8192\"}\n");
                    File.Move(readyPath + ".tmp", readyPath);
                    var timer = Stopwatch.StartNew();
                    while (timer.Elapsed < TimeSpan.FromSeconds(120))
                    {
                        var wait = WaitForSingleObject(process, 200);
                        if (wait == 0)
                        {
                            uint exit;
                            if (!GetExitCodeProcess(process, out exit)) throw new Win32Exception();
                            return exit;
                        }
                        if (wait != 0x102) throw new Win32Exception();
                        if (File.Exists(stopPath)) return 0;
                    }
                    throw new TimeoutException("Packaged Milan exceeded the hosted fixture deadline.");
                }
                finally
                {
                    if (WaitForSingleObject(process, 0) == 0x102)
                    {
                        if (!TerminateProcess(process, 1) && WaitForSingleObject(process, 0) != 0)
                            throw new Win32Exception();
                        if (WaitForSingleObject(process, 5000) != 0)
                            throw new TimeoutException("Packaged fixture process did not stop.");
                    }
                }
            }
        });
    }

    private static void VerifyStandardChild(SafeFileHandle process, int processId)
    {
        uint session;
        if (!ProcessIdToSessionId(processId, out session)) throw new Win32Exception();
        using (var parent = Process.GetCurrentProcess())
            if (session == 0 || session != parent.SessionId || WindowStationName() != "WinSta0" ||
                !string.Equals(ThreadDesktopName(), "Default", StringComparison.OrdinalIgnoreCase))
                throw new InvalidOperationException("The packaged fixture requires the active interactive desktop.");
        SafeFileHandle token;
        if (!OpenChildToken(process, 0x0008 | 0x0002, out token)) throw new Win32Exception();
        using (token)
        using (var identity = new WindowsIdentity(token.DangerousGetHandle()))
            if (IntegritySid(token) != "S-1-16-8192" || new WindowsPrincipal(identity).IsInRole(WindowsBuiltInRole.Administrator))
                throw new InvalidOperationException("The packaged fixture is not running with a standard-user token.");
    }

    private static uint RunChild(SafeFileHandle token, string image, string arguments, string directory,
        bool inheritDesktop, bool tokenEnvironment, uint waitMilliseconds, bool noWindow)
    {
        var startup = new StartupInfo {
            Size = Marshal.SizeOf(typeof(StartupInfo)),
            Desktop = inheritDesktop ? null : @"winsta0\default"
        };
        var commandLine = new StringBuilder("\"" + image + "\" " + arguments);
        ProcessInformation child;
        IntPtr environment = tokenEnvironment ? CreateProbeEnvironment(token, directory) : IntPtr.Zero;
        try
        {
            const uint createNoWindow = 0x08000000;
            const uint createUnicodeEnvironment = 0x00000400;
            uint flags = (noWindow ? createNoWindow : 0) | (tokenEnvironment ? createUnicodeEnvironment : 0);
            if (!CreateProcessAsUser(token, image, commandLine, IntPtr.Zero, IntPtr.Zero, false,
                flags, environment, directory, ref startup, out child))
                throw new Win32Exception();
        }
        finally
        {
            if (environment != IntPtr.Zero)
                Marshal.FreeHGlobal(environment);
        }
        return WaitForProbe(child, waitMilliseconds);
    }

    private static uint WaitForProbe(ProcessInformation child, uint waitMilliseconds)
    {
        using (var processHandle = new SafeFileHandle(child.Process, true))
        using (var threadHandle = new SafeFileHandle(child.Thread, true))
        {
            uint wait = WaitForSingleObject(processHandle, waitMilliseconds);
            if (wait == 0x102)
            {
                if (!TerminateProcess(processHandle, 1))
                    throw new Win32Exception();
                throw new TimeoutException("The hosted desktop probe process timed out.");
            }
            if (wait != 0)
                throw new Win32Exception();
            uint exitCode;
            if (!GetExitCodeProcess(processHandle, out exitCode))
                throw new Win32Exception();
            return exitCode;
        }
    }

    private static IntPtr CreateProbeEnvironment(SafeFileHandle token, string tempDirectory,
        Dictionary<string, string> overrides = null)
    {
        IntPtr block;
        if (!CreateEnvironmentBlock(out block, token, false))
            throw new Win32Exception();
        try
        {
            var values = new SortedDictionary<string, string>(StringComparer.OrdinalIgnoreCase);
            IntPtr cursor = block;
            while (Marshal.ReadInt16(cursor) != 0)
            {
                string entry = Marshal.PtrToStringUni(cursor);
                int separator = entry.IndexOf('=', 1);
                if (separator > 0)
                {
                    var name = entry.Substring(0, separator);
                    if (overrides == null || (!name.StartsWith("MILAN_", StringComparison.OrdinalIgnoreCase) &&
                        !name.StartsWith("WEBVIEW2_", StringComparison.OrdinalIgnoreCase)))
                        values[name] = entry;
                }
                cursor = IntPtr.Add(cursor, (entry.Length + 1) * 2);
            }
            values["TEMP"] = "TEMP=" + tempDirectory;
            values["TMP"] = "TMP=" + tempDirectory;
            if (overrides != null)
                foreach (var item in overrides) values[item.Key] = item.Key + "=" + item.Value;
            return Marshal.StringToHGlobalUni(string.Join("\0", values.Values) + "\0");
        }
        finally
        {
            DestroyEnvironmentBlock(block);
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
    private static extern uint GetCurrentThreadId();

    [DllImport("user32.dll")]
    private static extern IntPtr GetProcessWindowStation();

    [DllImport("user32.dll")]
    private static extern IntPtr GetThreadDesktop(uint thread);

    [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool GetUserObjectInformation(IntPtr handle, int index, StringBuilder name, int size, out int needed);

    [DllImport("userenv.dll", SetLastError = true)]
    private static extern bool CreateEnvironmentBlock(out IntPtr environment, SafeFileHandle token, bool inherit);

    [DllImport("userenv.dll")]
    private static extern bool DestroyEnvironmentBlock(IntPtr environment);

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

    [DllImport("advapi32.dll", EntryPoint = "OpenProcessToken", SetLastError = true)]
    private static extern bool OpenChildToken(SafeFileHandle process, uint access, out SafeFileHandle token);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool ProcessIdToSessionId(int processId, out uint sessionId);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern uint ResumeThread(SafeFileHandle thread);

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool CreateProcess(string application, StringBuilder commandLine,
        IntPtr processAttributes, IntPtr threadAttributes, bool inheritHandles, uint flags, IntPtr environment,
        string workDirectory, ref StartupInfo startup, out ProcessInformation process);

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

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool GetTokenInformation(SafeFileHandle token, int kind, IntPtr information, int size, out int needed);

    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool CreateProcessAsUser(SafeFileHandle token, string application, StringBuilder commandLine,
        IntPtr processAttributes, IntPtr threadAttributes, bool inheritHandles, uint flags, IntPtr environment,
        string workDirectory, ref StartupInfo startup, out ProcessInformation process);
}
