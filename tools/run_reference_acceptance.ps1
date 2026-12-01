param(
    [Parameter(Mandatory = $true)]
    [string]$OutputDir,
    [switch]$SkipBuild,
    [switch]$SkipB4Proxy,
    [switch]$PoApprovedReferenceDeviation
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root

function Invoke-Logged {
    param(
        [string]$FilePath,
        [string[]]$Arguments,
        [string]$LogPath
    )
    $previousErrorAction = $ErrorActionPreference
    try {
        $ErrorActionPreference = "Continue"
        & $FilePath @Arguments 2>&1 | Tee-Object -FilePath $LogPath
        $exitCode = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $previousErrorAction
    }
    if ($exitCode -ne 0) {
        throw "$FilePath exited with code $exitCode; see $LogPath"
    }
}

function Invoke-CapturedNative {
    param(
        [string]$FilePath,
        [string[]]$Arguments,
        [switch]$AllowEmpty
    )
    $previousErrorAction = $ErrorActionPreference
    try {
        $ErrorActionPreference = "Continue"
        $output = @(& $FilePath @Arguments 2>&1)
        $exitCode = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $previousErrorAction
    }
    $command = "$FilePath $($Arguments -join ' ')".Trim()
    if ($exitCode -ne 0) {
        $detail = (($output | ForEach-Object { "$_" }) -join "`n").Trim()
        if ($detail) {
            throw "$command exited with code ${exitCode}: $detail"
        }
        throw "$command exited with code $exitCode"
    }
    $text = (($output | ForEach-Object { "$_" }) -join "`n").Trim()
    if (-not $AllowEmpty -and -not $text) {
        throw "$command returned no output"
    }
    return $text
}

function Get-ExecutedCommands {
    param(
        [string]$OutputDir,
        [switch]$SkipBuild,
        [switch]$SkipB4Proxy
    )
    $commands = @(
        "git rev-parse HEAD",
        "git status --porcelain",
        "rustc --version",
        "cargo --version"
    )
    if (-not $SkipBuild) {
        $commands += @(
            "cargo build --release --workspace",
            "cargo build --release -p verilite-tests --example runtime_bench"
        )
    }
    $commands += @(
        "target/release/examples/runtime_bench.exe b1 `"$OutputDir/b1-proxy.json`"",
        "target/release/examples/runtime_bench.exe b3 `"$OutputDir/b3-proxy.json`"",
        "cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10",
        "Copy-Item -LiteralPath target/criterion -Destination `"$OutputDir/criterion`" -Recurse",
        "target/release/examples/runtime_bench.exe b5 `"$OutputDir/b5.json`""
    )
    if (-not $SkipB4Proxy) {
        $commands += "VERILITE_STARTUP_OUTPUT=`"$OutputDir/b4-proxy.json`" target/release/verilite.exe"
    }
    return $commands
}

function Resolve-ReferenceMachineStatus {
    param(
        [bool]$MatchesNfr03,
        [switch]$PoApprovedReferenceDeviation
    )
    $poApproved = [bool]$PoApprovedReferenceDeviation
    $basis = if ($poApproved) {
        "PO-approved deviation: current development machine accepted as formal reference on 2026-11-30"
    }
    elseif ($MatchesNfr03) {
        "NFR-03 exact environment match"
    }
    else {
        "non-reference environment"
    }
    [ordered]@{
        matches_nfr_03 = $MatchesNfr03
        po_approved_reference_deviation = $poApproved
        is_reference_machine = ($MatchesNfr03 -or $poApproved)
        reference_basis = $basis
    }
}

function Get-B4Proxy {
    param(
        [string]$OutputDir,
        [switch]$SkipB4Proxy
    )
    if ($SkipB4Proxy) {
        return $null
    }
    $path = Join-Path $OutputDir "b4-proxy.json"
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "B4 proxy exited successfully without producing $path"
    }
    $b4 = Get-Content -LiteralPath $path -Raw | ConvertFrom-Json
    $elapsed = $b4.main_to_first_ui_ms
    if (-not ($elapsed -is [int] -or $elapsed -is [long] -or $elapsed -is [double] -or $elapsed -is [decimal])) {
        throw "B4 proxy measurement must contain numeric main_to_first_ui_ms: $path"
    }
    if ($b4.proxy_within_budget -isnot [bool]) {
        throw "B4 proxy measurement must contain boolean proxy_within_budget: $path"
    }
    $elapsedMs = [double]$elapsed
    if ([double]::IsNaN($elapsedMs) -or [double]::IsInfinity($elapsedMs) -or $elapsedMs -lt 0.0) {
        throw "B4 proxy measurement main_to_first_ui_ms must be finite and nonnegative: $path"
    }
    $withinBudget = $elapsedMs -le 2000.0
    if ([bool]$b4.proxy_within_budget -ne $withinBudget) {
        throw "B4 proxy measurement proxy_within_budget contradicts the 2000 ms threshold: $path"
    }
    return [pscustomobject]@{
        main_to_first_ui_ms = $elapsedMs
        proxy_within_budget = $withinBudget
    }
}

try {
    $output = [System.IO.Path]::GetFullPath($OutputDir)
    if (Test-Path -LiteralPath $output) {
        if (Get-ChildItem -LiteralPath $output -Force) {
            throw "Output directory is not empty: $output"
        }
    }
    else {
        New-Item -ItemType Directory -Path $output -Force | Out-Null
    }

    $commit = Invoke-CapturedNative "git" @("rev-parse", "HEAD")
    $dirtyText = Invoke-CapturedNative "git" @("status", "--porcelain") -AllowEmpty
    $dirty = [bool]$dirtyText
    $cpu = Get-CimInstance Win32_Processor | Select-Object Name, NumberOfCores, NumberOfLogicalProcessors
    $memory = Get-CimInstance Win32_ComputerSystem | Select-Object TotalPhysicalMemory
    $gpu = Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion
    Add-Type -AssemblyName System.Windows.Forms
    $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $totalMemoryGb = [math]::Round($memory.TotalPhysicalMemory / 1GB, 1)
    $matchesNfr03 = [bool]($cpu.Name -match "i5-12400") -and
        ($totalMemoryGb -ge 15.0 -and $totalMemoryGb -le 17.0) -and
        ($bounds.Width -eq 1920 -and $bounds.Height -eq 1080)
    $referenceStatus = Resolve-ReferenceMachineStatus -MatchesNfr03 $matchesNfr03 -PoApprovedReferenceDeviation:$PoApprovedReferenceDeviation
    $referenceEnvironment = [ordered]@{
        commit = $commit
        dirty_worktree = $dirty
        os = [System.Environment]::OSVersion.VersionString
        cpu = $cpu
        total_physical_memory_gb = $totalMemoryGb
        gpu = $gpu
        resolution = "$($bounds.Width)x$($bounds.Height)"
        rustc = Invoke-CapturedNative "rustc" @("--version")
        cargo = Invoke-CapturedNative "cargo" @("--version")
        powershell = $PSVersionTable.PSVersion.ToString()
        matches_i5_12400 = [bool]($cpu.Name -match "i5-12400")
        matches_16gb_class = ($totalMemoryGb -ge 15.0 -and $totalMemoryGb -le 17.0)
        matches_1920x1080 = ($bounds.Width -eq 1920 -and $bounds.Height -eq 1080)
        matches_nfr_03 = $referenceStatus.matches_nfr_03
        po_approved_reference_deviation = $referenceStatus.po_approved_reference_deviation
        is_reference_machine = $referenceStatus.is_reference_machine
        reference_basis = $referenceStatus.reference_basis
    }
    $referenceEnvironment | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $output "environment.json") -Encoding utf8

    $commands = Get-ExecutedCommands -OutputDir $output -SkipBuild:$SkipBuild -SkipB4Proxy:$SkipB4Proxy
    $commands | Set-Content -LiteralPath (Join-Path $output "commands.txt") -Encoding ascii

    if (-not $SkipBuild) {
        Invoke-Logged "cargo" @("build", "--release", "--workspace") (Join-Path $output "build-workspace.log")
        Invoke-Logged "cargo" @("build", "--release", "-p", "verilite-tests", "--example", "runtime_bench") (Join-Path $output "build-runtime-bench.log")
    }

    $runtimeBench = Join-Path $root "target/release/examples/runtime_bench.exe"
    Invoke-Logged $runtimeBench @("b1", (Join-Path $output "b1-proxy.json")) (Join-Path $output "b1-proxy.log")
    Invoke-Logged $runtimeBench @("b3", (Join-Path $output "b3-proxy.json")) (Join-Path $output "b3-proxy.log")
    Invoke-Logged "cargo" @("bench", "-p", "verilite-tests", "--bench", "b2_b3", "--", "--measurement-time", "5", "--warm-up-time", "1", "--sample-size", "10") (Join-Path $output "criterion.log")
    Copy-Item -LiteralPath (Join-Path $root "target/criterion") -Destination (Join-Path $output "criterion") -Recurse
    Invoke-Logged $runtimeBench @("b5", (Join-Path $output "b5.json")) (Join-Path $output "b5.log")

    if (-not $SkipB4Proxy) {
        $previousOutput = $env:VERILITE_STARTUP_OUTPUT
        try {
            $env:VERILITE_STARTUP_OUTPUT = Join-Path $output "b4-proxy.json"
            $process = Start-Process -FilePath (Join-Path $root "target/release/verilite.exe") -PassThru
            if (-not $process.WaitForExit(20000)) {
                $process.Kill()
                throw "B4 proxy did not exit within 20 seconds"
            }
            if ($process.ExitCode -ne 0) {
                throw "B4 proxy exited with code $($process.ExitCode)"
            }
        }
        finally {
            $env:VERILITE_STARTUP_OUTPUT = $previousOutput
        }
    }

    $b2Estimates = Get-Content -LiteralPath (Join-Path $output "criterion/b2 simulation_10000 cycles/new/estimates.json") -Raw | ConvertFrom-Json
    $b3Estimates = Get-Content -LiteralPath (Join-Path $output "criterion/b3 project load/new/estimates.json") -Raw | ConvertFrom-Json
    $b2MedianMs = $b2Estimates.median.point_estimate / 1000000.0
    $b3CoreMedianMs = $b3Estimates.median.point_estimate / 1000000.0
    $b1 = Get-Content -LiteralPath (Join-Path $output "b1-proxy.json") -Raw | ConvertFrom-Json
    $b3 = Get-Content -LiteralPath (Join-Path $output "b3-proxy.json") -Raw | ConvertFrom-Json
    $b5 = Get-Content -LiteralPath (Join-Path $output "b5.json") -Raw | ConvertFrom-Json
    $b4 = Get-B4Proxy -OutputDir $output -SkipB4Proxy:$SkipB4Proxy

    $summary = [ordered]@{
        commit = $commit
        dirty_worktree = $dirty
        reference_machine = $referenceEnvironment.is_reference_machine
        b1_proxy_mean_ms = $b1.overall.mean_ms
        b1_proxy_peak_ms = $b1.overall.peak_ms
        b1_proxy_within_budget = $b1.proxy_within_budget
        b2_median_ms = $b2MedianMs
        b2_within_budget = $b2MedianMs -le 1000.0
        b3_core_median_ms = $b3CoreMedianMs
        b3_gui_first_frame_ms = $b3.time_to_first_frame_ms
        b3_proxy_within_budget = $b3.proxy_within_budget
        b4_proxy_ms = if ($null -ne $b4) { $b4.main_to_first_ui_ms } else { $null }
        b4_proxy_within_budget = if ($null -ne $b4) { $b4.proxy_within_budget } else { $null }
        b5_rss_bytes = $b5.rss_after_run_bytes
        b5_within_budget = $b5.within_rss_budget
        physical_window_measured = $false
        human_signoff_complete = $false
        human_signoff_required = $false
        acceptance_basis = "DEC-09 (PO 2026-12-01): automated reference-machine measurement is the acceptance criteria; human sign-off cancelled; deviates from 001 v0.5.13 section 10 OQ-97 stage-4 human acceptance wording"
        acceptance = "automated criteria only; GPU present-frame latency for B1 and the physical Explorer double-click gesture for B4 remain unmeasured and are registered as accepted v0.1.0 limitations"
    }
    $summary | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $output "summary.json") -Encoding utf8

    $manifest = Join-Path $output "SHA256SUMS.txt"
    $files = Get-ChildItem -LiteralPath $output -Recurse -File | Where-Object FullName -ne $manifest | Sort-Object FullName
    $lines = foreach ($file in $files) {
        $hash = Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256
        $relative = $file.FullName.Substring($output.Length + 1).Replace("\", "/")
        "$($hash.Hash.ToLower())  $relative"
    }
    [System.IO.File]::WriteAllText($manifest, ($lines -join "`n") + "`n", [System.Text.Encoding]::ASCII)

    Write-Host "Reference acceptance evidence written to $output"
    Write-Host "Reference machine: $($summary.reference_machine); DEC-09 automated criteria, human sign-off not required"
}
catch {
    Write-Host "FAIL: reference acceptance collection: $($_.Exception.Message)"
    exit 1
}
finally {
    Pop-Location
}
