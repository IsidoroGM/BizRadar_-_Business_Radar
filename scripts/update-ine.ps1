param(
    [string]$Year = '26',
    [string]$AsOf = '2026-11-27',
    [string]$DownloadDirectory = '.mvp-tools',
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$base = 'https://www.ine.es/daco/daco42/codmun'
$null = New-Item -ItemType Directory -Force $DownloadDirectory
$files = @{ 'ine.xlsx' = "$base/diccionario$Year.xlsx"; 'provincias.html' = "$base/cod_provincia.htm"; 'cambios.html' = "$base/codmun_anual.htm" }
if (-not $Offline) {
    foreach ($name in $files.Keys) {
        Invoke-WebRequest -Uri $files[$name] -OutFile (Join-Path $DownloadDirectory $name)
    }
}
function Read-LatinHtml($name) {
    $path = Resolve-Path (Join-Path $DownloadDirectory $name)
    [Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes($path))
}
function Read-CellText($text) {
    [Net.WebUtility]::HtmlDecode(([regex]::Replace($text, '<[^>]+>', '')).Trim())
}
$provinces = [ordered]@{}
foreach ($match in [regex]::Matches((Read-LatinHtml 'provincias.html'), '<td>\s*(\d{2})\s*</td>\s*<td>(.*?)</td>', 'Singleline')) {
    $provinces[$match.Groups[1].Value] = Read-CellText $match.Groups[2].Value
}
if ($provinces.Count -ne 52) { throw 'La tabla del INE debe incluir 52 provincias y ciudades autónomas.' }
$zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path (Join-Path $DownloadDirectory 'ine.xlsx')))
function Read-XmlEntry($path) {
    $reader = [IO.StreamReader]::new($zip.GetEntry($path).Open())
    try { [xml]$reader.ReadToEnd() } finally { $reader.Dispose() }
}
try {
    $strings = (Read-XmlEntry 'xl/sharedStrings.xml').sst.si | ForEach-Object { $_.InnerText }
    $rows = (Read-XmlEntry 'xl/worksheets/sheet1.xml').worksheet.sheetData.row
    $municipalities = [ordered]@{}
    foreach ($row in $rows | Select-Object -Skip 2) {
        $values = @($row.c | ForEach-Object { if ($_.t -eq 's') { $strings[[int]$_.v] } else { $_.v } })
        $code = $values[1].PadLeft(2,'0') + $values[2].PadLeft(3,'0')
        if ($code -notmatch '^\d{5}$' -or !$provinces.Contains($code.Substring(0,2)) -or $municipalities.Contains($code)) {
            throw "Código municipal inválido o duplicado $code"
        }
        $municipalities[$code] = $values[4]
    }
} finally { $zip.Dispose() }
$changes = Read-LatinHtml 'cambios.html'
if ($changes -notmatch ('01-01-20' + $Year)) { throw 'El año de las modificaciones del INE no coincide con el catálogo.' }
$renames = [regex]::Matches($changes, '<td>([^<]+)</td>\s*<td>([^<]+)</td>\s*<td>\s*(\d{2})\s+(\d{3})\s+\d\s*</td>\s*<td>([^<]+)</td>\s*<td>\s*(\d{2}/\d{2}/\d{4})\s*</td>')
foreach ($change in $renames) {
    $date = [datetime]::ParseExact($change.Groups[6].Value, 'dd/MM/yyyy', [cultureinfo]::InvariantCulture)
    $code = $change.Groups[3].Value + $change.Groups[4].Value
    if ($date -le [datetime]$AsOf -and $municipalities.Contains($code)) { $municipalities[$code] = Read-CellText $change.Groups[2].Value }
}
if ($municipalities.Count -lt 8000) { throw 'Catálogo municipal incompleto.' }
$provinces | ConvertTo-Json | Set-Content -Encoding utf8 datos/provincias.json
$lines = foreach ($code in $municipalities.Keys) {
    ConvertTo-Json -Compress -InputObject @($code, $municipalities[$code])
}
Set-Content -Encoding utf8 datos/municipios.json ("[`n  " + ($lines -join ",`n  ") + "`n]")
Write-Output "$($municipalities.Count) municipios y $($provinces.Count) provincias y ciudades autónomas."

