Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Bitmap]::FromFile('C:\Users\Douglas\Downloads\Untitled.png')
$crop = $img.Clone([System.Drawing.Rectangle]::new(751, 35, 20, 20), $img.PixelFormat)
New-Item -ItemType Directory -Force 'D:\dbd-banlist\src-tauri\assets' | Out-Null
$crop.Save('D:\dbd-banlist\src-tauri\assets\globe-template.png', [System.Drawing.Imaging.ImageFormat]::Png)
$img.Dispose()
$crop.Dispose()
Write-Output 'ok'
