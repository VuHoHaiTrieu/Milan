[CmdletBinding()]
param(
    [string[]]$Roots = @('D:\MilanTools'),
    [ValidateRange(1, 4)][int]$GroupDepth = 2,
    [ValidateRange(5, 180)][int]$SecondsPerRoot = 40,
    [ValidateRange(1000, 3000000)][int]$EntryLimit = 1500000,
    [ValidateRange(0, 100)][int]$Largest = 0,
    [ValidateRange(0, 10000)][int]$AllocationBudgetGiB = 0,
    [ValidateRange(0, 10000)][int]$MinimumFreeGiB = 0
)

# Windows NTFS allocation and file IDs come from directory metadata. No file
# contents are read. Largest-file names are opt-in for known development roots.
$ErrorActionPreference = 'Stop'
if (-not ('MilanStorageMetadata' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

public static class MilanStorageMetadata
{
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern SafeFileHandle CreateFile(string path, uint access, uint share,
        IntPtr security, uint disposition, uint flags, IntPtr template);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetFileInformationByHandleEx(SafeFileHandle handle, int kind,
        IntPtr buffer, uint size);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern uint GetFinalPathNameByHandle(SafeFileHandle handle, StringBuilder path,
        uint size, uint flags);

    public class Group
    {
        public string Path { get; set; }
        public long Logical { get; set; }
        public long Allocated { get; set; }
        public int Files { get; set; }
    }

    public class Report
    {
        public string Root { get; set; }
        public int Entries { get; set; }
        public int ReparseSkipped { get; set; }
        public int DuplicateIds { get; set; }
        public int Errors { get; set; }
        public bool Bounded { get; set; }
        public Group[] Groups { get; set; }
        public Group[] Largest { get; set; }
    }

    public static Report Read(string root, int depth, int seconds, int limit, int top)
    {
        root = Path.GetFullPath(root).TrimEnd('\\');
        if (root.Length == 2) root += "\\";
        var report = new Report { Root = root };
        var timer = Stopwatch.StartNew();
        var ids = new HashSet<Guid>();
        var groups = new Dictionary<string, Group>(StringComparer.OrdinalIgnoreCase);
        var largest = new List<Group>();
        var pending = new Queue<string>();
        pending.Enqueue(root);
        const int size = 65536;
        var buffer = Marshal.AllocHGlobal(size);
        var id = new byte[16];
        var canonical = new StringBuilder(32768);
        try
        {
            while (pending.Count > 0 && !report.Bounded)
            {
                if (timer.Elapsed.TotalSeconds >= seconds)
                {
                    report.Bounded = true;
                    break;
                }
                var dir = pending.Dequeue();
                var extended = @"\\?\" + dir;
                using (var handle = CreateFile(extended, 1, 7, IntPtr.Zero, 3, 0x02200000, IntPtr.Zero))
                {
                    canonical.Clear();
                    uint length = handle.IsInvalid ? 0 : GetFinalPathNameByHandle(handle, canonical, (uint)canonical.Capacity, 0);
                    if (length == 0 || length >= canonical.Capacity ||
                        !String.Equals(canonical.ToString(), extended, StringComparison.OrdinalIgnoreCase))
                    {
                        report.Errors++;
                        continue;
                    }
                    if (!GetFileInformationByHandleEx(handle, 9, buffer, 8) ||
                        (Marshal.ReadInt32(buffer) & 0x400) != 0)
                    {
                        report.Errors++;
                        continue;
                    }
                    while (GetFileInformationByHandleEx(handle, 19, buffer, size))
                    {
                        int offset = 0;
                        do
                        {
                            var row = IntPtr.Add(buffer, offset);
                            int nameBytes = Marshal.ReadInt32(row, 60);
                            if (nameBytes < 2 || nameBytes > size - offset - 88 || (nameBytes & 1) != 0)
                                throw new IOException("Invalid NTFS directory metadata");
                            string name = Marshal.PtrToStringUni(IntPtr.Add(row, 88), nameBytes / 2);
                            int next = Marshal.ReadInt32(row);
                            if (next != 0 && (next < 88 + nameBytes || next > size - offset - 88))
                                throw new IOException("Invalid NTFS directory offset");
                            offset = next == 0 ? 0 : offset + next;
                            if (++report.Entries >= limit || timer.Elapsed.TotalSeconds >= seconds)
                            {
                                report.Bounded = true;
                                break;
                            }
                            if (name == "." || name == "..") continue;
                            int attributes = Marshal.ReadInt32(row, 56);
                            if ((attributes & 0x400) != 0)
                            {
                                report.ReparseSkipped++;
                                continue;
                            }
                            string path = Path.Combine(dir, name);
                            if ((attributes & 0x10) != 0)
                            {
                                pending.Enqueue(path);
                                continue;
                            }
                            Marshal.Copy(IntPtr.Add(row, 72), id, 0, id.Length);
                            if (!ids.Add(new Guid(id)))
                            {
                                report.DuplicateIds++;
                                continue;
                            }
                            string relative = path.Substring(root.TrimEnd('\\').Length + 1);
                            string[] pieces = relative.Split('\\');
                            string key = String.Join("\\", pieces, 0, Math.Min(depth, pieces.Length - 1));
                            if (key.Length == 0) key = "(root files)";
                            Group group;
                            if (!groups.TryGetValue(key, out group))
                            {
                                group = new Group { Path = key };
                                groups.Add(key, group);
                            }
                            long logical = Marshal.ReadInt64(row, 40);
                            long allocated = Marshal.ReadInt64(row, 48);
                            group.Files++;
                            group.Logical += logical;
                            group.Allocated += allocated;
                            if (top > 0 && (largest.Count < top || logical > largest[largest.Count - 1].Logical))
                            {
                                largest.Add(new Group { Path = relative, Logical = logical, Allocated = allocated });
                                largest.Sort(delegate(Group a, Group b) { return b.Logical.CompareTo(a.Logical); });
                                if (largest.Count > top) largest.RemoveAt(top);
                            }
                        } while (offset != 0);
                        if (report.Bounded) break;
                    }
                    if (!report.Bounded && Marshal.GetLastWin32Error() != 18) report.Errors++;
                }
            }
        }
        finally { Marshal.FreeHGlobal(buffer); }
        var ranked = new List<Group>(groups.Values);
        ranked.Sort(delegate(Group a, Group b) { return b.Allocated.CompareTo(a.Allocated); });
        report.Groups = ranked.ToArray();
        report.Largest = largest.ToArray();
        return report;
    }
}
'@
}

foreach ($root in $Roots) {
    $path = [IO.Path]::GetFullPath($root)
    if ($path -notmatch '^[A-Za-z]:\\') { throw "Expected a local Windows drive path: $root" }
    $drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($path))
    if ($drive.DriveType -ne 'Fixed' -or $drive.DriveFormat -ne 'NTFS') {
        throw "Expected a fixed NTFS volume: $root"
    }
    $report = [MilanStorageMetadata]::Read($path, $GroupDepth, $SecondsPerRoot, $EntryLimit, $Largest)
    $allocated = [long]($report.Groups | Measure-Object -Property Allocated -Sum).Sum
    $free = $drive.AvailableFreeSpace
    [pscustomobject]@{
        Root = $report.Root
        VolumeBytes = $drive.TotalSize
        AvailableBytes = $free
        LogicalBytes = [long]($report.Groups | Measure-Object -Property Logical -Sum).Sum
        AllocatedBytes = $allocated
        BudgetStatus = if ($AllocationBudgetGiB -eq 0) { 'notSet' }
            elseif ($allocated -gt ($AllocationBudgetGiB * 1GB)) { 'over' }
            elseif ($report.Bounded -or $report.Errors -or $report.ReparseSkipped) { 'partial' }
            else { 'within' }
        MinimumFreeStatus = if ($MinimumFreeGiB -eq 0) { 'notSet' }
            elseif ($free -lt ($MinimumFreeGiB * 1GB)) { 'below' }
            else { 'met' }
        Entries = $report.Entries
        Bounded = $report.Bounded
        Errors = $report.Errors
        ReparseSkipped = $report.ReparseSkipped
        DuplicateIds = $report.DuplicateIds
        Groups = $report.Groups
        Largest = $report.Largest
    }
}
