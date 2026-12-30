<img src="docs/icon.png" width="128" alt="">

# Markdown Quick Look

Finder'da bir Markdown dosyası seçin, boşluk tuşuna basın ve dosyayı düzgün biçimiyle
okuyun. macOS 10.15 ve sonrası için ücretsiz ve açık kaynaklıdır.

![Aynı Markdown dosyası açık ve koyu görünümde](docs/preview.png)

[English](README.md)

## Neleri gösterir

- Başlıklar, listeler, alıntılar, bağlantılar, üstü çizili metin ve `:emoji:` adları
- Hizalı tablolar, görev listeleri, dipnotlar
- Uyarı kutuları: `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`
- Yaklaşık 50 dil ve dosya biçimi için renkli kod
- LaTeX yazımıyla formüller: `$…$`, `$$…$$` ve `math` blokları
- Mermaid diyagramları: akış, sıralama, sınıf, durum, Gantt ve diğerleri
- YAML ön bilgisi, küçük bir tablo olarak
- Belgenin yanındaki resimler
- `<details>`, `<kbd>`, `<sub>` ve ortalanmış bloklar gibi yaygın HTML

Açık ve koyu görünüme uyar. İki parmağınızı açarak yakınlaştırabilirsiniz. Finder'da
metnin başını gösteren küçük resimler de çıkar.

Uygulama penceresinde metin aranabilir: sağ üstteki büyüteç simgesine tıklayın (macOS 11
veya sonrası).

Dosyalar: `.md` `.markdown` `.mdown` `.mkd` `.mkdn` `.mkdown` `.mdwn` `.mdtxt` `.mdtext`.
UTF-8, UTF-16 ve Windows-1254 gibi eski kodlamalar okunur.

## Kurulum

macOS 10.15 veya sonrası gerekir. Tek uygulama hem Intel hem Apple Silicon Mac'lerde çalışır.

### Homebrew ile

```bash
brew install --cask furkansariboga/tap/markdown-quick-look
```

```bash
open "/Applications/Markdown Quick Look.app"
```

Uygulamayı yukarıdaki gibi bir kez açın. macOS, Quick Look eklentisini böyle bulur.
Homebrew macOS 10.15'te çalışmaz, orada zip dosyasını kullanın.

Uygulama ad hoc imzalıdır, Apple tarafından onaylanmış (notarized) değildir.
[Cask](https://github.com/furkansariboga/homebrew-tap), indirme sırasında konan
karantina işaretini bu uygulamadan kaldırır, bu yüzden Gatekeeper onu denetlemez.
Bunu istemiyorsanız zip dosyasını kullanın.

Güncelleme:

```bash
brew upgrade --cask markdown-quick-look
```

**Her güncellemeden sonra da uygulamayı bir kez açın.** Açmazsanız önizleme çalışmayabilir.

Kaldırma:

```bash
brew uninstall --cask markdown-quick-look
```

### Zip ile

1. [Sürümler](../../releases) sayfasından `MarkdownQuickLook-….zip` dosyasını indirip açın.
2. **Markdown Quick Look** uygulamasını Uygulamalar klasörüne taşıyın.
3. Uygulamayı bir kez açın. macOS, Quick Look eklentisini böyle bulur.
4. Finder'da bir Markdown dosyası seçip boşluk tuşuna basın.

Onay için ücretli bir Apple hesabı gerektiğinden uygulama onaylı değildir. macOS izin
vermezse Sistem Ayarları > Gizlilik ve Güvenlik bölümünde **Yine de Aç** seçeneğini
kullanın ya da Terminal'de şu komutu çalıştırın:

```bash
xattr -dr com.apple.quarantine "/Applications/Markdown Quick Look.app"
```

## Başka bir önizleme çıkarsa

Yeni macOS sürümlerinin kendi basit Markdown önizlemesi vardır. Başka uygulamalar da
önizleme ekleyebilir. Birden fazla varsa macOS birini seçer. Bunu seçmek için:

```bash
pluginkit -e use -i io.github.furkansariboga.MarkdownQuickLook.Preview
```

Geri almak için:

```bash
pluginkit -e default -i io.github.furkansariboga.MarkdownQuickLook.Preview
```

Eklentiyi Sistem Ayarları'ndaki Quick Look eklentileri listesinden de açıp
kapatabilirsiniz. Değişiklik görünmezse `qlmanage -r` ile Quick Look'u yeniden başlatın.

## Resimler

Quick Look, eklentiye yalnızca Markdown dosyasını verir. Yanındaki resimleri
gösterebilmek için eklentinin ev klasörünüzü ve diğer diskleri okuma izni vardır. Hiçbir
şey yazamaz. Bir dosyayı yalnızca şu koşulların hepsi sağlanırsa okur:

- belge onu resim olarak gösteriyorsa,
- adı ne olursa olsun içeriği gerçekten resimse,
- aynı Git deposunun içindeyse; depo yoksa ev klasörünüzde veya aynı diskteyse. Dışarı
  çıkan dosya sistemi bağlantıları izlenmez.

Belge Belgeler, Masaüstü, İndirilenler klasöründe veya başka bir diskteyse macOS bir kez
izin sorar. Metin, yanıtınızı beklemeden görünür. İzin vermezseniz yalnızca resimler eksik kalır.

## Gizlilik ve güvenlik

İnternetten hiçbir şey yüklenmez. Rozet gibi web resimlerinin yerinde açıklamalarını
taşıyan küçük bir etiket görünür. Dosyadaki HTML temizlenir, JavaScript kapalıdır. Quick
Look'ta yalnızca belge içi bağlantılar çalışır. Uygulamada web bağlantıları tarayıcıda açılır.

macOS, WebKit'i yalnızca giden bağlantı izni (`com.apple.security.network.client`) olan
eklentilerde başlatır. Bu yüzden önizleme eklentisinde bu izin vardır. Testler, yerel bir
sunucuya birçok yoldan ulaşmaya çalışan zararlı bir dosya gösterir: sunucuya hiç bağlantı gelmez.

## Sınırlar

- 1 MB'tan büyük dosyaların yalnızca bu kadarı, bir notla birlikte gösterilir.
- Çok büyük veya anlaşılamayan diyagramlar kod olarak, anlaşılamayan formüller metin olarak görünür.
- Wiki bağlantıları ve belirli not uygulamalarına özgü eklemeler düz metin olarak görünür.
- Diğer yerel dosyalara giden bağlantılar açılmaz.
- Uygulama henüz macOS 10.15 yüklü bir Mac'te denenmedi.

## İletişim

[Issues](../../issues) sayfası veya furkansaribogaci@gmail.com

## Lisans

[MIT](LICENSE). Kullanılan kütüphanelerin tam lisans metinleri
[third_party/NOTICES.md](third_party/NOTICES.md) dosyasında ve uygulamanın **About Markdown
Quick Look** penceresindedir.
