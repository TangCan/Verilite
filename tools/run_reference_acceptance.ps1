param(
    [Parameter(Mandatory = $true)]
    [string]$OutputDir,
    [switch]$SkipBuild,
    [switch]$SkipB4Proxy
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

    $commit = (git rev-parse HEAD).Trim()
    $dirtyText = ((git status --porcelain) -join "`n").Trim()
    $dirty = [bool]$dirtyText
    $cpu = Get-CimInstance Win32_Processor | Select-Object Name, NumberOfCores, NumberOfLogicalProcessors
    $memory = Get-CimInstance Win32_ComputerSystem | Select-Object TotalPhysicalMemory
    $gpu = Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion
    Add-Type -AssemblyName System.Windows.Forms
    $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $totalMemoryGb = [math]::Round($memory.TotalPhysicalMemory / 1GB, 1)
    $referenceEnvironment = [ordered]@{
        commit = $commit
        dirty_worktree = $dirty
        os = [System.Environment]::OSVersion.VersionString
        cpu = $cpu
        total_physical_memory_gb = $totalMemoryGb
        gpu = $gpu
        resolution = "$($bounds.Width)x$($bounds.Height)"
        rustc = (rustc --version)
        cargo = (cargo --version)
        powershell = $PSVersionTable.PSVersion.ToString()
        matches_i5_12400 = [bool]($cpu.Name -match "i5-12400")
        matches_16gb_class = ($totalMemoryGb -ge 15.0 -and $totalMemoryGb -le 17.0)
        matches_1920x1080 = ($bounds.Width -eq 1920 -and $bounds.Height -eq 1080)
    }
    $referenceEnvironment.is_reference_machine = $referenceEnvironment.matches_i5_12400 -and $referenceEnvironment.matches_16gb_class -and $referenceEnvironment.matches_1920x1080
    $referenceEnvironment | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $output "environment.json") -Encoding utf8

    $commands = @(
        "git rev-parse HEAD",
        "git status --porcelain",
        "rustc --version",
        "cargo --version",
        "cargo build --release --workspace",
        "cargo build --release -p verilite-tests --example runtime_bench",
        "target/release/examples/runtime_bench.exe b1 b1-proxy.json",
        "target/release/examples/runtime_bench.exe b3 b3-proxy.json",
        "cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10",
        "target/release/examples/runtime_bench.exe b5 b5.json",
        "VERILITE_STARTUP_OUTPUT=b4-proxy.json target/release/verilite.exe"
    )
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
    $b4 = if (Test-Path -LiteralPath (Join-Path $output "b4-proxy.json")) {
        Get-Content -LiteralPath (Join-Path $output "b4-proxy.json") -Raw | ConvertFrom-Json
    }
    else { $null }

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
        acceptance = "proxy evidence only; B1/B4 physical-window measurement and B1-B5 human sign-off remain required"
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
    Write-Host "Reference machine: $($summary.reference_machine); physical sign-off remains required"
}
finally {
    Pop-Location
}
