# The tower's recorded announcements, spoken by Windows to v01.wav and on: voices.ps1 <folder>
param([Parameter(Mandatory)][string]$Folder)
Add-Type -AssemblyName System.Speech
$Folder = (New-Item -ItemType Directory -Force $Folder).FullName
$lines = 'Good evening, residents.', 'Welcome home, to Concord.', 'This is announcement fourteen thousand, six hundred and two.',
    'Residents at home tonight:', 'zero.', 'Please have your resident smile ready.', 'Shops close early today. We thank you for hurrying.',
    'Housekeeping is in progress.', 'Kindly, do not be in the way.', 'Good evening, residents.', 'Residents at home tonight:',
    'counting.', 'Counting.', 'Please hold. Counting.', 'Welcome home.', 'Correction.', 'Residents at home, last night:', 'one.',
    'Floor sixty-one. Someone is still running a bath.'
for ($i = 0; $i -lt $lines.Count; $i++) {
    $voice = New-Object System.Speech.Synthesis.SpeechSynthesizer
    $voice.SelectVoice('Microsoft Zira Desktop')
    $voice.Rate = -3
    $voice.SetOutputToWaveFile((Join-Path $Folder ('v{0:00}.wav' -f ($i + 1))))
    $voice.Speak($lines[$i])
    $voice.Dispose()
}
