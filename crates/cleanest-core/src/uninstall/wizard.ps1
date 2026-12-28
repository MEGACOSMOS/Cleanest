# The windows of the wizards that the tests answer.
param([string] $mark)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, PresentationFramework

# A page with native buttons. The first one closes it, and the second one gives up.
function Page([string] $title, [string] $text, [string] $forward, [string] $back) {
    $form = New-Object Windows.Forms.Form -Property @{ Text = $title; Width = 480; Height = 260 }
    $label = New-Object Windows.Forms.Label -Property @{ Text = $text; AutoSize = $true }
    $form.Controls.Add($label)
    $left = 320
    foreach ($choice in @(@($forward, 'OK'), @($back, 'Cancel'))) {
        if ($choice[0]) {
            $button = New-Object Windows.Forms.Button -Property @{
                Text = $choice[0]; Left = $left; Top = 180; DialogResult = $choice[1]
            }
            $form.Controls.Add($button)
            $left -= 100
        }
    }
    if ($form.ShowDialog() -ne 'OK') { exit 2 }
}

function Ask([string] $text) {
    if ([Windows.Forms.MessageBox]::Show($text, 'Foo', 'YesNo') -ne 'Yes') { exit 2 }
}

# A page that draws its own button.
function Panel([string] $text, [string] $forward) {
    $window = New-Object Windows.Window -Property @{ Title = 'Foo'; Width = 480; Height = 260 }
    $panel = New-Object Windows.Controls.StackPanel
    $label = New-Object Windows.Controls.TextBlock -Property @{ Text = $text }
    $button = New-Object Windows.Controls.Button -Property @{ Content = $forward }
    $button.Add_Click({ $window.DialogResult = $true })
    [void] $panel.Children.Add($label)
    [void] $panel.Children.Add($button)
    $window.Content = $panel
    if (-not $window.ShowDialog()) { exit 2 }
}
