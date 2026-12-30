param([string]$Dir, [string]$Mode)

$pua = [ordered]@{
    'colon'     = 0xF03A
    'star'      = 0xF02A
    'question'  = 0xF03F
    'less'      = 0xF03C
    'greater'   = 0xF03E
    'pipe'      = 0xF07C
    'dquote'    = 0xF022
    'backslash' = 0xF05C
    'control01' = 0xF001
}

function Show-Names {
    Get-ChildItem -LiteralPath $Dir -Force | Sort-Object Name | ForEach-Object {
        $codes = ($_.Name.ToCharArray() | ForEach-Object { '{0:X4}' -f [int]$_ }) -join ' '
        '  {0,-12} {1}' -f ('[' + $_.Length + ' bytes]'), $codes
    }
}

if ($Mode -eq 'create') {
    foreach ($k in $pua.Keys) {
        $name = 'p' + [char]$pua[$k] + 'q.txt'
        [IO.File]::WriteAllText($Dir + '\' + $name, "content of $k")
    }
    # Names that Win32 refuses, created through the \\?\ prefix like WSL does.
    foreach ($name in 'trail.', 'trailsp ', 'con', 'aux.txt', 'nul', 'com1.txt') {
        try {
            [IO.File]::WriteAllText('\\?\' + $Dir + '\' + $name, "content of $name")
            "  created [$name]"
        } catch {
            "  could not create [$name]: $($_.Exception.Message)"
        }
    }
    [IO.File]::WriteAllText($Dir + '\plain.txt', 'content of plain')
    Show-Names
}
elseif ($Mode -eq 'list') {
    Show-Names
}
elseif ($Mode -eq 'hex') {
    # $Dir holds the path of a file here
    $b = [IO.File]::ReadAllBytes($Dir)
    if ($b.Length -eq 0) { '  (empty)' } else { '  ' + [BitConverter]::ToString($b) }
}
elseif ($Mode -eq 'clean') {
    Get-ChildItem -LiteralPath ('\\?\' + $Dir) -Force | ForEach-Object {
        Remove-Item -LiteralPath ('\\?\' + $_.FullName) -Force -Recurse
    }
}
