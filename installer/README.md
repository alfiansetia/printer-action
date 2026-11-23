# Paket Windows

Jalankan `.installer\Build-Installer.ps1` dari PowerShell di Windows untuk membangun release dan membuat `dist\PrinterAction-Setup.exe` memakai IExpress bawaan Windows.

Kirim hanya `PrinterAction-Setup.exe` ke PC tujuan. Installer memasang aplikasi untuk pengguna saat ini, membuat shortcut Start Menu dan Desktop, serta menambahkan uninstaller di daftar aplikasi Windows. Instalasi tidak memerlukan hak admin.

Persyaratan PC tujuan: Windows 10/11 x64 dan driver printer ESC/P yang sesuai sudah terpasang. Driver printer tidak termasuk di paket ini. Build release menautkan MSVC runtime secara statis, jadi Visual C++ Redistributable tidak perlu dipasang terpisah.

Untuk penggunaan tanpa installer, salin `target\release\printer-action.exe` saja. Jika aplikasi tetap tidak bisa mengirim pekerjaan cetak, pastikan printer terlihat Online di Windows dan nama/driver ESC/P yang dipilih sesuai.
