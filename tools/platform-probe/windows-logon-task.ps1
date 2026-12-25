# Can a normal (non-administrator) Windows user keep a daemon alive with a Task Scheduler task?
# Answers, one JSON line each: may that user register, read back, run and delete the task (F-a); what
# happens to the processes the task's program started, and is the task started again (F-b); which start
# flags show no window (F-c).
#
# It creates a local user, enables Remote Desktop and changes a logon right: run it only on a machine
# that is thrown away afterwards. Windows PowerShell 5.1 (it compiles the probe program with Add-Type).
param([string]$Out = (Join-Path $env:RUNNER_TEMP 'windows-logon-task'))

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'refusing to run: this script changes users and Remote Desktop settings' }

New-Item -ItemType Directory -Force $Out | Out-Null
$report = Join-Path $Out 'windows-logon-task.jsonl'
Set-Content -Path $report -Value $null

function Fact([string]$fact, [string]$step, $data) {
    $line = [ordered]@{ fact = $fact; step = $step; data = $data } | ConvertTo-Json -Compress -Depth 6
    Add-Content -Path $report -Value $line -Encoding UTF8
    Write-Host $line
}

$suffix = Get-Random -Minimum 1000 -Maximum 9999
$user = "fgprobe$suffix"
$account = "$env:COMPUTERNAME\$user"
$password = "Pr0be!" + [guid]::NewGuid().ToString('N').Substring(0, 20)
Write-Host "::add-mask::$password"
$credential = New-Object System.Management.Automation.PSCredential($account, (ConvertTo-SecureString $password -AsPlainText -Force))
$work = "C:\fgprobe$suffix"
$task = "fgprobe-$suffix"
$guiTask = "fgprobe-gui-$suffix"
$rdpTarget = '127.0.0.2'
$mstsc = $null

$source = @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class Probe {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct STARTUPINFO {
        public int cb; public string lpReserved, lpDesktop, lpTitle;
        public int dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags;
        public short wShowWindow, cbReserved2; public IntPtr lpReserved2, hStdInput, hStdOutput, hStdError;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct PROCESS_INFORMATION { public IntPtr hProcess, hThread; public int dwProcessId, dwThreadId; }
    [StructLayout(LayoutKind.Sequential)]
    struct BASIC_LIMITS {
        public long PerProcessUserTimeLimit, PerJobUserTimeLimit; public uint LimitFlags;
        public UIntPtr MinimumWorkingSetSize, MaximumWorkingSetSize; public uint ActiveProcessLimit;
        public UIntPtr Affinity; public uint PriorityClass, SchedulingClass;
    }
    delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    static extern bool CreateProcessW(string app, StringBuilder cmd, IntPtr pa, IntPtr ta, bool inherit, uint flags,
        IntPtr env, string cwd, ref STARTUPINFO si, out PROCESS_INFORMATION pi);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern bool IsProcessInJob(IntPtr process, IntPtr job, out bool result);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool QueryInformationJobObject(IntPtr job, int cls, out BASIC_LIMITS info, int len, IntPtr ret);
    [DllImport("kernel32.dll")] static extern IntPtr GetConsoleWindow();
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc proc, IntPtr lparam);
    [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr hwnd, out int pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr hwnd, StringBuilder s, int n);

    static string dir;

    static string Q(string s) { return "\"" + s.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\""; }

    static string SelfFacts() {
        bool inJob; IsProcessInJob(Process.GetCurrentProcess().Handle, IntPtr.Zero, out inJob);
        string limits = "null";
        if (inJob) {
            BASIC_LIMITS info;
            if (QueryInformationJobObject(IntPtr.Zero, 2, out info, Marshal.SizeOf(typeof(BASIC_LIMITS)), IntPtr.Zero))
                limits = Q("0x" + info.LimitFlags.ToString("x"));
        }
        IntPtr console = GetConsoleWindow();
        return "\"pid\":" + Process.GetCurrentProcess().Id + ",\"session\":" + Process.GetCurrentProcess().SessionId +
            ",\"inJob\":" + (inJob ? "true" : "false") + ",\"jobLimitFlags\":" + limits +
            ",\"consoleWindow\":" + (console != IntPtr.Zero ? "true" : "false") +
            ",\"consoleVisible\":" + (console != IntPtr.Zero && IsWindowVisible(console) ? "true" : "false");
    }

    static void Publish(string name, string json) {
        string tmp = Path.Combine(dir, name + ".tmp");
        File.WriteAllText(tmp, json);
        File.Move(tmp, Path.Combine(dir, name + ".json"));
    }

    // Returns 0 on success, else the Win32 error of CreateProcessW.
    static int Start(string args, uint flags, bool hideWindow) {
        STARTUPINFO si = new STARTUPINFO();
        si.cb = Marshal.SizeOf(typeof(STARTUPINFO));
        if (hideWindow) { si.dwFlags = 1; si.wShowWindow = 0; }
        PROCESS_INFORMATION pi;
        string exe = Path.Combine(Path.GetDirectoryName(Process.GetCurrentProcess().MainModule.FileName), "probe.exe");
        if (!CreateProcessW(exe, new StringBuilder("\"" + exe + "\" " + args), IntPtr.Zero, IntPtr.Zero, false, flags,
                IntPtr.Zero, dir, ref si, out pi)) return Marshal.GetLastWin32Error();
        CloseHandle(pi.hThread); CloseHandle(pi.hProcess);
        return 0;
    }

    static void Linger() {
        DateTime end = DateTime.UtcNow.AddMinutes(15);
        while (DateTime.UtcNow < end && !File.Exists(Path.Combine(dir, "stop"))) Thread.Sleep(500);
    }

    public static int Main(string[] argv) {
        string mode = argv[0];
        dir = argv[1];
        if (mode == "child" || mode == "leaf") {
            string variant = argv[2], instance = argv[3];
            int leafError = mode == "child" ? Start("leaf \"" + dir + "\" " + variant + " " + instance, 0, false) : 0;
            Thread.Sleep(3000);
            Publish("p-" + instance + "-" + variant + "-" + mode, "{" + SelfFacts() + ",\"leafStartError\":" + leafError + "}");
            Linger();
            return 0;
        }

        const uint Detached = 0x8, NewConsole = 0x10, NewGroup = 0x200, Breakaway = 0x01000000, NoWindow = 0x08000000;
        string id = Process.GetCurrentProcess().Id.ToString();
        string[] names = { "no-window", "no-window-breakaway", "detached", "no-flags", "new-console-hidden" };
        uint[] flags = { NoWindow | NewGroup, NoWindow | NewGroup | Breakaway, Detached | NewGroup, 0, NewConsole | NewGroup };
        StringBuilder errors = new StringBuilder();
        for (int i = 0; i < names.Length; i++) {
            int error = Start("child \"" + dir + "\" " + names[i] + " " + id, flags[i], names[i] == "new-console-hidden");
            errors.Append((i > 0 ? "," : "") + Q(names[i]) + ":" + error);
        }
        Thread.Sleep(6000);
        List<string> windows = new List<string>();
        EnumWindows(delegate(IntPtr hwnd, IntPtr l) {
            if (!IsWindowVisible(hwnd)) return true;
            int pid; GetWindowThreadProcessId(hwnd, out pid);
            StringBuilder cls = new StringBuilder(128); GetClassName(hwnd, cls, 128);
            string process = "?";
            try { process = Process.GetProcessById(pid).ProcessName; } catch { }
            windows.Add("{\"pid\":" + pid + ",\"process\":" + Q(process) + ",\"class\":" + Q(cls.ToString()) + "}");
            return true;
        }, IntPtr.Zero);
        Publish("parent-" + id, "{" + SelfFacts() + ",\"startErrors\":{" + errors + "},\"visibleWindows\":[" +
            string.Join(",", windows.ToArray()) + "]}");

        string exit = Path.Combine(dir, "exit-" + id);
        DateTime end = DateTime.UtcNow.AddMinutes(15);
        while (DateTime.UtcNow < end && !File.Exists(exit) && !File.Exists(Path.Combine(dir, "stop"))) Thread.Sleep(500);
        return 0;
    }
}
'@

# Run one command line as the standard user, from a process that holds only that user's token.
function Invoke-AsUser([string]$command) {
    $n = Get-Random
    $script = Join-Path $work "run-$n.cmd"
    Set-Content -Path $script -Encoding ASCII -Value @(
        '@echo off', "$command > `"$work\run-$n.out`" 2>&1", "echo %errorlevel%> `"$work\run-$n.rc`"")
    Start-Process -FilePath "$env:SystemRoot\System32\cmd.exe" -ArgumentList '/d', '/c', $script -Credential $credential `
        -LoadUserProfile -WorkingDirectory $work -WindowStyle Hidden -Wait
    [ordered]@{
        exit   = [int](Get-Content (Join-Path $work "run-$n.rc"))
        output = (@(Get-Content (Join-Path $work "run-$n.out")) -join "`n").Trim()
    }
}

function Get-TaskXml([string]$program, [string]$dir, [string]$logonType, [bool]$timeTrigger) {
    $repetition = '<Repetition><Interval>PT1M</Interval></Repetition>'
    if ($timeTrigger) {
        $start = (Get-Date).AddSeconds(20).ToString('s')
        $trigger = "<TimeTrigger>$repetition<StartBoundary>$start</StartBoundary><Enabled>true</Enabled></TimeTrigger>"
    }
    else {
        $trigger = "<LogonTrigger>$repetition<Enabled>true</Enabled><UserId>$account</UserId></LogonTrigger>"
    }
    @"
<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>$trigger</Triggers>
  <Principals><Principal id="Author"><UserId>$account</UserId><LogonType>$logonType</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author"><Exec><Command>$program</Command><Arguments>parent "$dir"</Arguments></Exec></Actions>
</Task>
"@
}

function Write-TaskXml([string]$name, [string]$xml) {
    $path = Join-Path $work "$name.xml"
    Set-Content -Path $path -Value $xml -Encoding Unicode
    $path
}

function Read-Json([string]$path) { Get-Content $path -Raw | ConvertFrom-Json }

# The next parent instance not seen before, or $null after the timeout.
function Wait-Parent([string]$dir, [int[]]$seen, [int]$seconds) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt $seconds) {
        foreach ($file in @(Get-ChildItem $dir -Filter 'parent-*.json')) {
            $facts = Read-Json $file.FullName
            if ($seen -notcontains [int]$facts.pid) {
                return [ordered]@{ facts = $facts; seconds = [math]::Round($watch.Elapsed.TotalSeconds, 1) }
            }
        }
        Start-Sleep -Seconds 1
    }
    $null
}

function Test-Alive([int]$processId) { [bool](Get-Process -Id $processId -ErrorAction SilentlyContinue) }

function Get-Descendants([string]$dir, [int]$parent) {
    $result = [ordered]@{}
    foreach ($file in @(Get-ChildItem $dir -Filter "p-$parent-*.json" | Sort-Object Name)) {
        $facts = Read-Json $file.FullName
        $result[$file.BaseName.Substring("p-$parent-".Length)] = $facts
    }
    $result
}

function Get-TaskEvents([string]$name, [datetime]$since) {
    @(Get-WinEvent -FilterHashtable @{ LogName = 'Microsoft-Windows-TaskScheduler/Operational'; StartTime = $since } -ErrorAction SilentlyContinue |
        Where-Object { $_.Message -like "*$name*" } | Sort-Object TimeCreated |
        ForEach-Object { "$($_.TimeCreated.ToString('HH:mm:ss')) $($_.Id) $($_.Message)".Replace($env:COMPUTERNAME, '<machine>') })
}

function Stop-ProbeProcesses {
    Get-Process -Name probe, probegui -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}

# The three ways the task's program can stop, each followed by: who still lives, and is it started again.
function Measure-Survival([string]$dir, [string]$how) {
    $seen = @()
    foreach ($case in 'program-killed', 'program-exits', 'task-ended') {
        Stop-ProbeProcesses
        $seen += @(Get-ChildItem $dir -Filter 'parent-*.json' | ForEach-Object { [int](Read-Json $_.FullName).pid })
        $first = Wait-Parent $dir $seen 150
        if (-not $first) { Fact 'F-b' $case @{ how = $how; measured = $false; reason = 'no instance started within 150 s' }; continue }
        $parent = [int]$first.facts.pid
        $seen += $parent
        $before = Get-Descendants $dir $parent
        $since = Get-Date
        $end = $null
        switch ($case) {
            'program-killed' { Stop-Process -Id $parent -Force }
            'program-exits' { New-Item -ItemType File (Join-Path $dir "exit-$parent") | Out-Null }
            'task-ended' { $end = Invoke-AsUser "schtasks /End /TN $task" }
        }
        $stopped = [Diagnostics.Stopwatch]::StartNew()
        Start-Sleep -Seconds 5
        $alive = [ordered]@{}
        foreach ($name in $before.Keys) { $alive[$name] = Test-Alive ([int]$before[$name].pid) }
        $programAlive = Test-Alive $parent
        $next = Wait-Parent $dir $seen 100
        $restart = $null
        if ($next) { $restart = [math]::Round($stopped.Elapsed.TotalSeconds, 1) }
        $aliveAfter = [ordered]@{}
        foreach ($name in $before.Keys) { $aliveAfter[$name] = Test-Alive ([int]$before[$name].pid) }
        Fact 'F-b' $case ([ordered]@{
                how = $how; measured = $true; program = $first.facts; programAliveAfter5s = $programAlive; endCommand = $end
                aliveAfter5s = $alive; aliveWhenRestartedOrTimedOut = $aliveAfter
                restartedWithinSeconds = $restart; events = (Get-TaskEvents $task $since)
            })
        if ($next) { $seen += [int]$next.facts.pid }
    }
}

function Get-UserSessionId {
    foreach ($line in @(& quser.exe 2>$null)) {
        if ($line -match "^\s*>?$user\s+.*?\s(\d+)\s+Active") { return [int]$Matches[1] }
    }
    $null
}

# A real interactive log-on session for the standard user: Remote Desktop from this machine to itself.
function Start-Session {
    Set-ItemProperty 'HKLM:\System\CurrentControlSet\Control\Terminal Server' -Name fDenyTSConnections -Value 0
    Set-ItemProperty 'HKLM:\System\CurrentControlSet\Control\Terminal Server\WinStations\RDP-Tcp' -Name UserAuthentication -Value 0
    Start-Service TermService
    Add-LocalGroupMember -Group 'Remote Desktop Users' -Member $user
    $client = 'HKCU:\Software\Microsoft\Terminal Server Client'
    New-Item -Path $client -Force | Out-Null
    Set-ItemProperty $client -Name AuthenticationLevelOverride -Value 0 -Type DWord
    & cmdkey.exe "/generic:TERMSRV/$rdpTarget" "/user:$account" "/pass:$password" | Out-Null
    $script:mstsc = Start-Process mstsc.exe -ArgumentList "/v:$rdpTarget", '/w:1024', '/h:768' -PassThru
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt 120) {
        $id = Get-UserSessionId
        if ($null -ne $id) { return $id }
        Start-Sleep -Seconds 2
    }
    $null
}

# No session: run the task as the same user with a stored password instead. That needs the batch logon
# right, which a standard user does not have by default, so it is a stand-in and never an F-a answer.
function Grant-BatchLogon {
    $sid = (Get-LocalUser $user).SID.Value
    $export = Join-Path $work 'rights.inf'
    & secedit.exe /export /cfg $export /areas USER_RIGHTS | Out-Null
    $current = (Select-String -Path $export -Pattern '^SeBatchLogonRight\s*=\s*(.*)$').Matches[0].Groups[1].Value
    $import = Join-Path $work 'grant.inf'
    Set-Content $import -Encoding Unicode -Value @('[Unicode]', 'Unicode=yes', '[Version]', 'signature="$CHICAGO$"', 'Revision=1',
        '[Privilege Rights]', "SeBatchLogonRight = $current,*$sid")
    & secedit.exe /configure /db (Join-Path $work 'grant.sdb') /cfg $import /areas USER_RIGHTS | Out-Null
}

try {
    $os = Get-CimInstance Win32_OperatingSystem
    $runner = [Security.Principal.WindowsIdentity]::GetCurrent()
    Fact 'host' 'machine' ([ordered]@{
            os = $os.Caption; build = $os.BuildNumber; powershell = "$($PSVersionTable.PSVersion)"
            runnerSession = (Get-Process -Id $PID).SessionId; userInteractive = [Environment]::UserInteractive
            runnerElevated = ([Security.Principal.WindowsPrincipal]$runner).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
        })
    & wevtutil.exe set-log Microsoft-Windows-TaskScheduler/Operational /enabled:true

    New-LocalUser -Name $user -Password $credential.Password -PasswordNeverExpires | Out-Null
    Add-LocalGroupMember -Group 'Users' -Member $user
    New-Item -ItemType Directory $work | Out-Null
    & icacls.exe $work /grant "${account}:(OI)(CI)F" | Out-Null
    Add-Type -TypeDefinition $source -OutputAssembly (Join-Path $work 'probe.exe') -OutputType ConsoleApplication
    Add-Type -TypeDefinition $source -OutputAssembly (Join-Path $work 'probegui.exe') -OutputType WindowsApplication

    $dir = Join-Path $work 'logon'
    $guiDir = Join-Path $work 'gui'
    New-Item -ItemType Directory $dir, $guiDir | Out-Null

    $groups = Invoke-AsUser 'whoami /groups /fo csv'
    Fact 'F-a' 'token' ([ordered]@{
            inAdministratorsGroup = [bool]($groups.output -match 'S-1-5-32-544')
            integrity = [regex]::Match($groups.output, 'Mandatory Label\\[^"]+').Value
        })

    # F-a: registered before the user logs on, so that the log-on trigger itself has to start it.
    $xml = Write-TaskXml 'logon' (Get-TaskXml (Join-Path $work 'probe.exe') $dir 'InteractiveToken' $false)
    Fact 'F-a' 'register' (Invoke-AsUser "schtasks /Create /TN $task /XML `"$xml`"")
    $back = Invoke-AsUser "schtasks /Query /TN $task /XML"
    $settings = @{}
    if ($back.exit -eq 0) {
        foreach ($name in 'Interval', 'MultipleInstancesPolicy', 'DisallowStartIfOnBatteries', 'StopIfGoingOnBatteries', 'ExecutionTimeLimit', 'RunLevel', 'LogonType') {
            $settings[$name] = [regex]::Match($back.output, "<$name>([^<]*)</$name>").Groups[1].Value
        }
        $settings['hasLogonTrigger'] = $back.output -match '<LogonTrigger>'
    }
    Fact 'F-a' 'read-back' ([ordered]@{ exit = $back.exit; settings = $settings })
    $since = Get-Date
    $run = Invoke-AsUser "schtasks /Run /TN $task"
    $started = Wait-Parent $dir @() 20
    Fact 'F-a' 'run-without-session' ([ordered]@{ command = $run; programStarted = [bool]$started; events = (Get-TaskEvents $task $since) })

    $since = Get-Date
    $session = $null
    try { $session = Start-Session }
    catch { Fact 'host' 'session-error' "$_" }
    Fact 'host' 'session' ([ordered]@{ interactiveSessionOfStandardUser = $session; mstscExited = ($mstsc -and $mstsc.HasExited) })

    if ($null -ne $session) {
        $first = Wait-Parent $dir @() 120
        Fact 'F-b' 'logon-trigger' ([ordered]@{ fired = [bool]$first; events = (Get-TaskEvents $task $since) })
        if (-not $first) {
            Fact 'F-a' 'run-with-session' (Invoke-AsUser "schtasks /Run /TN $task")
            $first = Wait-Parent $dir @() 30
        }
        if ($first) {
            # F-c: what each start flag shows, judged from inside the user's own session.
            $parent = [int]$first.facts.pid
            Fact 'F-c' 'console-task-program' ([ordered]@{ program = $first.facts; started = (Get-Descendants $dir $parent) })
            Fact 'F-a' 'run-with-session' (Invoke-AsUser "schtasks /Run /TN $task")
            Measure-Survival $dir 'log-on trigger, interactive session of the standard user'
        }
        Stop-ProbeProcesses

        $guiXml = Write-TaskXml 'gui' (Get-TaskXml (Join-Path $work 'probegui.exe') $guiDir 'InteractiveToken' $false)
        $create = Invoke-AsUser "schtasks /Create /TN $guiTask /XML `"$guiXml`""
        $run = Invoke-AsUser "schtasks /Run /TN $guiTask"
        $gui = Wait-Parent $guiDir @() 40
        $guiData = [ordered]@{ register = $create; run = $run; started = [bool]$gui }
        if ($gui) {
            $guiData['program'] = $gui.facts
            $guiData['startedProcesses'] = Get-Descendants $guiDir ([int]$gui.facts.pid)
        }
        Fact 'F-c' 'windowless-task-program' $guiData
        Fact 'F-a' 'delete-second' (Invoke-AsUser "schtasks /Delete /TN $guiTask /F")
    }
    else {
        Fact 'F-c' 'no-desktop' 'no interactive session could be made on this machine; windows are not judged'
    }

    Fact 'F-a' 'delete' (Invoke-AsUser "schtasks /Delete /TN $task /F")

    if ($null -eq $session) {
        Stop-ProbeProcesses
        Grant-BatchLogon
        $standIn = Join-Path $work 'batch'
        New-Item -ItemType Directory $standIn | Out-Null
        $xml = Write-TaskXml 'batch' (Get-TaskXml (Join-Path $work 'probe.exe') $standIn 'Password' $true)
        $create = & schtasks.exe /Create /TN $task /XML $xml /RU $account /RP $password 2>&1
        Fact 'F-b' 'stand-in' ([ordered]@{ register = "$create"; exit = $LASTEXITCODE; note = 'registered by an administrator, time trigger, batch logon' })
        Measure-Survival $standIn 'stand-in: time trigger, stored password, no interactive session'
    }
}
finally {
    $ErrorActionPreference = 'Continue'
    foreach ($name in $task, $guiTask) {
        if (Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue) { Unregister-ScheduledTask -TaskName $name -Confirm:$false }
    }
    Stop-ProbeProcesses
    if ($mstsc) { Stop-Process -Id $mstsc.Id -Force -ErrorAction SilentlyContinue }
    $id = Get-UserSessionId
    if ($null -ne $id) { & logoff.exe $id }
    & cmdkey.exe "/delete:TERMSRV/$rdpTarget" | Out-Null
    $sid = (Get-LocalUser $user -ErrorAction SilentlyContinue).SID.Value
    if ($sid) {
        Get-Process -IncludeUserName | Where-Object { $_.UserName -eq $account } | Stop-Process -Force -ErrorAction SilentlyContinue
        Remove-LocalUser -Name $user
        Start-Sleep -Seconds 3
        Get-CimInstance Win32_UserProfile -Filter "SID='$sid'" | Remove-CimInstance -ErrorAction SilentlyContinue
    }
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
    Fact 'host' 'cleanup' ([ordered]@{ userLeft = [bool](Get-LocalUser $user -ErrorAction SilentlyContinue) })
}
