# MarClean {VERSI}

Aplikasi Windows untuk mencari file besar, menunjukkan mana yang aman dihapus, dan membersihkannya setelah Anda setujui.

## Mengunduh

Unduh **MarClean.exe** di bawah, simpan di folder tetap (misalnya `Documents\MarClean`), lalu buka. Tidak perlu instalasi.

Perlu Windows 10 atau 11 versi 64-bit (x64). Sejauh ini baru diuji di Windows 11.

## Bila Windows menampilkan peringatan

MarClean belum punya tanda tangan digital, jadi SmartScreen bisa menampilkan "Windows protected your PC". Peringatan ini berarti aplikasinya belum dikenal Windows.

1. Pastikan Anda mengunduhnya dari halaman ini.
2. Cocokkan SHA-256. Buka PowerShell di folder unduhan, lalu jalankan:

   ```powershell
   Get-FileHash .\MarClean.exe
   ```

   Hasilnya harus sama dengan:

   ```
   {SHA256}
   ```

3. Bila sama, pilih **More info**, lalu **Run anyway**. Bila berbeda, hapus file itu.

Anda tidak perlu mematikan antivirus. Bila antivirus memblokirnya, jangan dipaksa; laporkan lewat tab Issues.

## Yang berubah

- **Tema baru Clay Pastel**: sudut membulat, kartu timbul berbayang lembut, warna pastel ungu, mode terang dan gelap. Semua fitur tetap sama
- **Animasi pembuka baru**: logo jatuh, memantul, lalu terbang ke sidebar
- **Animasi pemindaian baru**: toples cairan pastel yang terisi saat memindai dan surut saat membersihkan
- **Perbaikan tulisan**: angka dan nama di sidebar tidak lagi bertumpuk, beberapa kalimat diperbaiki
- **Nama baru: MarClean**, dengan logo baru
- **Verifikasi penuh saat memindahkan**: salinan dicocokkan byte demi byte dengan aslinya sebelum aslinya dihapus
- **Duplikat diperiksa penuh sebelum dihapus**: file yang ternyata berbeda isinya dilewati
- **Pohon folder**: semua folder dalam satu daftar yang bisa dibuka dan ditutup, lengkap dengan ukuran, persentase, jumlah file, dan jumlah folder
- **Pilih lokasi di dalam kelompok Aman dihapus**: misalnya bersihkan cache Chrome saja tanpa Brave. Setiap lokasi bisa dibuka di Explorer
- **Tombol lokasi untuk setiap salinan duplikat**, langsung membuka Explorer dengan file itu terpilih
- **Tanda "hampir penuh"** pada drive yang sisa ruangnya di bawah 5 GB atau 5%

## Yang perlu diketahui

- File di kelompok **Aman dihapus** dihapus permanen setelah Anda setujui. File pribadi hanya dipindahkan ke Recycle Bin.
- Setelah memindahkan program, buka programnya sekali untuk memastikan semuanya berjalan. Jangan lepas drive tujuannya.
- Status "Mungkin tak terpakai" adalah dugaan. Periksa dulu sebelum menyetujuinya.
- MarClean tidak memakai internet dan tidak mengirim data apa pun.
- Kode sumbernya terbuka dengan lisensi MIT.
