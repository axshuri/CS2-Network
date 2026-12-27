# Shared by the read-only build, the release verifier and offline tests.
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$Binary = 'CS2NetworkIntelligence.exe'
$TargetTriple = 'x86_64-pc-windows-msvc'
$Guides = @('README.txt', 'USER_GUIDE.md', 'KNOWN_LIMITATIONS.md', 'LICENSE', 'THIRD-PARTY-NOTICES.txt')
$InfoFile = 'BUILD-INFO.json'
$Manifest = 'SHA256SUMS.txt'

function Assert-VersionTag([string]$Tag) {
    # Release policy: numeric stable tags or numbered alpha, beta and rc tags.
    $number = '(?:0|[1-9][0-9]*)'
    if ($Tag.Length -gt 100 -or $Tag -cnotmatch ("\Av$number\.$number\.$number(?:-(?:alpha|beta|rc)\.$number)?\z")) {
        throw 'Expected vX.Y.Z or vX.Y.Z-{alpha,beta,rc}.N with no leading zeroes'
    }
}

function ConvertTo-ReleaseTag([string]$Version) {
    # Only manual input may omit the prefix. Git refs must already be canonical.
    if ($Version -cmatch '^[0-9]') { $Version = "v$Version" }
    Assert-VersionTag $Version
    return $Version
}

function Get-ArchiveName([string]$Tag) {
    if (!$Tag) { return 'CS2NetworkIntelligence-Windows-x64.zip' }
    Assert-VersionTag $Tag
    return "CS2-Network-$Tag-windows-x64.zip"
}

function Assert-WindowsBinary([string]$Path) {
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Path))
    try {
        if ($reader.ReadUInt16() -ne 0x5a4d) { throw 'Missing MZ signature' }
        $reader.BaseStream.Position = 0x3c
        $reader.BaseStream.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
            throw 'Expected Windows AMD64 PE'
        }
        $reader.BaseStream.Position += 18
        if ($reader.ReadUInt16() -ne 0x20b) { throw 'Expected PE32+' }
    } finally { $reader.Dispose() }
}

function Get-Checksums([string]$Directory, [string[]]$Names) {
    foreach ($name in $Names) {
        $path = Join-Path $Directory $name
        if ((Get-Item -LiteralPath $path).Length -le 0) { throw "Empty file $name" }
        $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $name"
    }
}

function Assert-ExactNames([string[]]$Actual, [string[]]$Expected) {
    if ($Actual.Count -ne $Expected.Count -or (Compare-Object $Expected $Actual -CaseSensitive)) {
        throw "Unexpected or missing entries. Expected $($Expected -join ', '), found $($Actual -join ', ')"
    }
}

function New-Distribution {
    param([string]$Root, [string]$Destination, [string]$Executable, [string]$Tag,
          [string]$Commit, [string]$PackageVersion, [string]$Compiler, [string]$RunUrl)
    $archive = Get-ArchiveName $Tag
    Assert-WindowsBinary $Executable
    # Avoid merging stale files from an earlier packaging attempt.
    if (Test-Path -LiteralPath $Destination) { throw "Output path already exists: $Destination" }
    $null = New-Item -ItemType Directory -Path $Destination
    Copy-Item -LiteralPath $Executable -Destination (Join-Path $Destination $Binary)
    $channel = if (!$Tag) { 'ci' } elseif ($Tag.Contains('-')) { 'prerelease' } else { 'stable' }
    $version = if ($Tag) { $Tag.Substring(1) } else { $PackageVersion }
    $metadata = [ordered]@{
        application = 'CS2 Network Intelligence'
        version = $version
        tag = $Tag
        channel = $channel
        cargo_version = $PackageVersion
        commit = $Commit
        target = $TargetTriple
        profile = 'release'
        rustc = $Compiler
        lock_sha256 = (Get-FileHash -LiteralPath (Join-Path $Root 'Cargo.lock')).Hash.ToLowerInvariant()
        workflow = $RunUrl
    }
    [IO.File]::WriteAllText((Join-Path $Destination $InfoFile), ($metadata | ConvertTo-Json))

    $stage = Join-Path $Destination 'portable'
    $null = New-Item -ItemType Directory -Path $stage
    foreach ($file in $Guides) { Copy-Item -LiteralPath (Join-Path $Root $file) -Destination $stage }
    foreach ($file in @($Binary,$InfoFile)) { Copy-Item -LiteralPath (Join-Path $Destination $file) -Destination $stage }
    $members = @($Binary,$InfoFile) + $Guides
    Get-Checksums $stage $members | Set-Content -LiteralPath (Join-Path $stage $Manifest) -Encoding ascii
    $zip = [IO.Compression.ZipFile]::Open((Join-Path $Destination $archive), 'Create')
    try {
        foreach ($name in ($members + $Manifest)) {
            $entry = $zip.CreateEntry($name)
            $entry.LastWriteTime = [DateTimeOffset]::new(2000,1,1,0,0,0,[TimeSpan]::Zero)
            $stream = $entry.Open()
            try {
                $source = [IO.File]::OpenRead((Join-Path $stage $name))
                try { $source.CopyTo($stream) } finally { $source.Dispose() }
            } finally { $stream.Dispose() }
        }
    } finally { $zip.Dispose() }
    # Only files, never the loose staging tree, enter the uploaded artifact.
    $assets = Join-Path $Destination 'assets'
    $null = New-Item -ItemType Directory -Path $assets
    foreach ($file in @($archive,$Binary,$InfoFile)) {
        Move-Item -LiteralPath (Join-Path $Destination $file) -Destination $assets
    }
    Get-Checksums $assets @($archive,$Binary,$InfoFile) | Set-Content -LiteralPath (Join-Path $assets $Manifest) -Encoding ascii
}

function Assert-Distribution([string]$Root, [string]$Assets, [string]$Tag, [string]$Commit) {
    $archive = Get-ArchiveName $Tag
    $files = @($archive,$Binary,$InfoFile)
    Assert-ExactNames @(Get-ChildItem -LiteralPath $Assets -Force -Name) ($files + $Manifest)
    $expected = @(Get-Checksums $Assets $files)
    $actual = @(Get-Content -LiteralPath (Join-Path $Assets $Manifest))
    if (($actual -join "`n") -cne ($expected -join "`n")) { throw 'Invalid outer checksum manifest' }
    Assert-WindowsBinary (Join-Path $Assets $Binary)
    $info = Get-Content -LiteralPath (Join-Path $Assets $InfoFile) -Raw | ConvertFrom-Json
    $channel = if (!$Tag) { 'ci' } elseif ($Tag.Contains('-')) { 'prerelease' } else { 'stable' }
    if ($Commit -cnotmatch '^[a-f0-9]{40}$' -or $info.commit -cne $Commit -or $info.target -cne $TargetTriple -or
        $info.profile -cne 'release' -or $info.tag -cne $Tag -or $info.channel -cne $channel -or
        ($Tag -and $info.version -cne $Tag.Substring(1)) -or (!$Tag -and $info.version -cne $info.cargo_version) -or
        $info.lock_sha256 -ne (Get-FileHash -LiteralPath (Join-Path $Root 'Cargo.lock')).Hash) {
        throw 'Wrong build identity'
    }
    $members = @($Binary,$InfoFile) + $Guides
    $inner = @(Get-Checksums $Assets @($Binary,$InfoFile)) + @(Get-Checksums $Root $Guides)
    $zip = [IO.Compression.ZipFile]::OpenRead((Join-Path $Assets $archive))
    try {
        Assert-ExactNames @($zip.Entries | ForEach-Object FullName) ($members + $Manifest)
        foreach ($name in $members) {
            $entry = $zip.GetEntry($name)
            $base = if ($Guides -contains $name) { $Root } else { $Assets }
            $path = Join-Path $base $name
            if ($entry.Length -ne (Get-Item -LiteralPath $path).Length) { throw "Wrong length for $name" }
            $stream = $entry.Open()
            try { $hash = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash }
            finally { $stream.Dispose() }
            if ($hash -ne (Get-FileHash -LiteralPath $path).Hash) { throw "Wrong ZIP payload for $name" }
        }
        if ($zip.GetEntry($Manifest).Length -gt 4096) { throw 'Invalid inner manifest size' }
        $reader = [IO.StreamReader]::new($zip.GetEntry($Manifest).Open())
        try { $lines = $reader.ReadToEnd().Replace("`r`n","`n") } finally { $reader.Dispose() }
        if ($lines -cne (($inner -join "`n") + "`n")) { throw 'Invalid inner checksum manifest' }
    } finally { $zip.Dispose() }
}
