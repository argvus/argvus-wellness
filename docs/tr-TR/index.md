---
title: ARGVUS Wellness
description: Göz molası, su ve hareket için yerel ve özel hatırlatmalar. Pencerede veya terminalde çalışır.
---

# ARGVUS Wellness

ARGVUS Wellness gözlerinizi dinlendirmeniz, su içmeniz ve hareket etmeniz için hatırlatır. Yalnızca bilgisayarınızda çalışır. Ağ erişimi yoktur ve telemetri göndermez. Varsayılan süreler başlangıç noktalarıdır, tıbbi tavsiye değildir.

ARGVUS Wellness, ARGVUS masaüstü olmadan da çalışır. ARGVUS masaüstüyle birlikte renkleri etkin temadan gelir ve `argvus wellness` aynı komutları çalıştırır.

```bash
argvus-wellness            # pencere; ekran yoksa terminal arayüzü
argvus-wellness --gui      # pencere
argvus-wellness --tui      # terminal arayüzü
argvus-wellness status     # bugünün zamanlayıcıları ve suyu
```

## Hatırlatmalar

Üç hatırlatma vardır:

- **Göz bakımı**: her 20 dakikada bir, 20 saniyelik mola. Uzaktaki bir şeye bakın.
- **Su tüketimi**: her 45 dakikada bir. Bir bardak su için (250 ml). Molası yoktur.
- **Hareket**: her 60 dakikada bir, 2 dakikalık mola. Ayağa kalkın ve hareket edin.

Her hatırlatmanın kendi geri sayımı vardır. Ekranda aynı anda yalnızca bir hatırlatma görünür ve iki hatırlatma arasında bir dakika bekleme olur. Bir hatırlatma, yanıtlandıktan veya süresi dolduktan sonra yeniden saymaya başlar.

Bir hatırlatmayı **Tamam**, **Ertele** veya **Atla** ile yanıtlayın. Göz bakımı ve Hareket hatırlatmalarında ayrıca **Molayı başlat** bulunur. Su için **Tamam**, bir bardağı kaydeder. İki dakika içinde kimsenin yanıtlamadığı hatırlatma yanıtsız sayılır.

## Hatırlatmalar nasıl görünür

**Hatırlatmaların görünümü** ayarı stili seçer:

- **Bildirim**: hatırlatmalar, aynı yanıtların düğme olarak yer aldığı masaüstü bildirimleri olarak gelir. Molalar bir geri sayım gerektirdiği için yine de kart olarak açılır.
- **Ekranda kart** (varsayılan): yanıtları içeren yüzen bir kart.
- **Tam ekran mola**: Göz bakımı ve Hareket molaları hemen tam ekran açılır. Su tüketimi kartı kullanır.

Kart açılamazsa bunun yerine masaüstü bildirimi kullanılır. Atlamak için **Escape** tuşuna basın veya kartı kapatın.

## Molalar ve uzakta geçen süre

Bilgisayar 5 dakika veya daha uzun süre uykuda kalırsa, ekran başında olmadığınız için Göz bakımı ve Hareket geri sayımlarına baştan başlar. Bir hatırlatmanın vadesi geçtikten sonra hizmet 5 dakika veya daha uzun süre durdurulmuşsa aynı şey olur. Su tüketimi sıfırlanmaz.

## Pencere

Bir ekran kullanılabiliyorsa pencere `argvus-wellness` ile veya `argvus-wellness --gui` ile açılır. Yeniden başlatmak, açık olan pencereyi öne getirir.

Pencerede beş sayfa vardır: **Genel bakış**, **Göz bakımı**, **Su tüketimi**, **Hareket** ve **Ayarlar**. Genel bakış, sıradaki hatırlatmaları, bugünkü suyu ve hızlı eylemleri gösterir. Su tüketimi sayfasında bir bardak veya başka bir miktar ekleyebilir, günün kayıtlarını düzenleyebilir veya silebilirsiniz.

| Tuş | Eylem |
|---|---|
| Ctrl+1 ile Ctrl+5 | Sayfa değiştir |
| Tab | Denetimler arasında geç |
| Enter | Seç |
| Ctrl+P | Hatırlatmaları duraklat veya sürdür |
| F5 | Yenile |
| Escape | Bir iletişim kutusunu kapat veya pencereyi kapat |

## Terminal arayüzü

`argvus-wellness --tui` terminal arayüzünü açar. Pencereyle aynı sayfaları ve eylemleri içerir.

| Tuş | Eylem |
|---|---|
| Tab, Shift+Tab, 1 ile 5 | Sayfa değiştir |
| Yukarı, Aşağı, j, k | Hareket et |
| Sol, Sağ, h, l | Bir ayarı değiştir |
| Enter, Boşluk | Seç |
| P | Hatırlatmaları duraklat veya sürdür |
| Delete, D | Seçili su kaydını sil |
| F5 | Yenile |
| ? veya F1 | Tuşları göster |
| Q, Esc | Bir sayfadan çık; Esc diğer ekranlarda geri döner |
| Ctrl+C | Çık |

Bir terminalin dışından, örneğin uygulama menüsünden başlatılırsa `argvus tui-terminal` aracılığıyla bir terminal penceresinde açılır. Bunun için `argvus` paketi gerekir.

## Arayüzü seçmek

Bayrak olmadan `argvus-wellness`, arayüzü şu sırayla seçer:

1. `--gui` veya `--tui` bayrağı.
2. Ekran yoksa (`WAYLAND_DISPLAY` veya `DISPLAY`) terminal arayüzü.
3. ARGVUS kuruluysa ARGVUS Kontrol Merkezi'ndeki seçim: Görünüm → Uygulama Stili → Uygulama Arayüzleri.
4. Aksi halde pencere.

## Duraklatma ve rahatsız etme

**Duraklat** tüm hatırlatmaları durdurur ve geri sayımları dondurur. Hızlı eylemlerdeki **1 saat duraklat** seçeneğini kullanın veya `argvus-wellness pause --duration 30m` komutunu çalıştırın. Süre verilmezse, sürdürene kadar duraklatılmış kalır. Bunu bitirmek için `argvus-wellness resume` komutunu çalıştırın.

**Rahatsız etme sırasında bekle** açıkken (varsayılan), rahatsız etme modu açık olduğu sürece hatırlatmalar beklemede kalır. ARGVUS Wellness rahatsız etme modunu yalnızca Dunst'ta algılar. Başka bir bildirim sunucusu kullanılıyorsa bu modun kapalı olduğunu varsayar.

## Taskbar simgesi

Taskbar simgesi varsayılan olarak kapalıdır. Control Center → Görünüm görünümü → Taskbar → Icons → Seçmeli modüller → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`) yolunda açabilirsiniz. Bu seçenek yalnızca isteğe bağlı `argvus-wellness` paketi kuruluysa görünür.

Simge renklerini temadan alır: hatırlatıcılar çalışırken normal, ekranda hatırlatıcı varken vurgu, duraklatıldığında duraklatma rengi ve hizmet durduğunda soluk renk. İpucu, sonraki hatırlatıcıyı ve saatini, ekrandaki hatırlatıcıyı (ya da duraklatıldığını veya durdurulduğunu) ve bugünkü su miktarını gösterir. Sol tıklama seçilen arayüzde ARGVUS Wellness'ı açar. Sağ tıklama hatırlatıcıları duraklatır veya sürdürür; hizmet durmuşsa başlatır. Simge için durumu okumak hizmeti hiçbir zaman başlatmaz.

## Oturumla birlikte başlat

Otomatik başlatma varsayılan olarak kapalıdır. Bir arayüz ilk kez açıldığında **Hatırlatmalar oturumunuzla birlikte başlasın mı?** diye sorar. Kapalı tutmak için **Şimdi değil** seçeneğini seçin.

**Oturumla birlikte başlat** ayarı, systemd kullanıcı hizmeti `argvus-wellness.service` etkinleştirir. Bu ayar olmasa da bir arayüz veya komut satırı ihtiyaç duyduğunda hizmet başlar.

## Ayarlar

Ayarlar `config.toml` dosyasına kaydedilir. Pencerenin veya terminal arayüzünün Ayarlar sayfasında değiştirin. Yazılmamış bir anahtar varsayılan değerini kullanır. Dosya geçersizse veya bir değer aralığının dışındaysa, varsayılan değerler kullanılır ve dosya korunur.

**Geçmişi temizle** (Ayarlar, Veriler), her su kaydını ve yanıtlanmış her hatırlatmayı siler. Ayarlarınız kalır.

| Ayar | Anahtar | Varsayılan | İzin verilen değerler |
|---|---|---|---|
| Hatırlatmaların görünümü | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Erteleme süresi | `snooze_minutes` | 5 | 1 ile 120 dakika |
| Rahatsız etme sırasında bekle | `respect_do_not_disturb` | `true` | `true`, `false` |
| Göz bakımı | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | aralık 1 ile 480 dakika; mola 5 ile 3600 saniye |
| Su tüketimi | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | aralık 1 ile 480 dakika; bardak 10 ile 5000 ml; hedef 0 (hedef yok) ile 20000 ml |
| Hareket | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | aralık 1 ile 480 dakika; mola 5 ile 3600 saniye |

## Verileriniz nerede

| Veri | Konum |
|---|---|
| Ayarlar | `~/.config/argvus/wellness/config.toml` |
| Geçmiş: yanıtlar ve su | `~/.local/share/argvus/wellness/wellness.db` |
| Zamanlayıcılar: her hatırlatmanın bir sonraki vadesi | `~/.local/state/argvus/wellness/timers.json` |

Bu klasörler kullanıcınıza aittir. Veriler hiçbir zaman bilgisayarınızdan ayrılmaz. `XDG_CONFIG_HOME`, `XDG_DATA_HOME` ve `XDG_STATE_HOME` değişkenleri mutlak yol içerdiğinde bu klasörleri değiştirir.

## Komut satırı başvurusu

Süreler şöyle yazılır: `90s`, `25m` veya `1h30m`. En uzunu 24 saattir. `--day` bir tarih alır, biçimi `YYYY-MM-DD`. Tam liste için `argvus-wellness --help` çalıştırın.

| Komut | Amaç |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Bugünün zamanlayıcıları ve suyu. Hizmeti başlatmaz. `--taskbar` ile taskbar simgesi için `text`, `tooltip` ve `class` (`running`, `reminder`, `paused` veya `stopped`) içeren tek satır JSON çıktısı verir; `--json` ile birlikte kullanılamaz. |
| `argvus-wellness done` | Ekrandaki hatırlatmayı tamamlandı olarak işaretler. Su için bir bardak kaydeder. |
| `argvus-wellness snooze [--duration SÜRE]` | Ekrandaki hatırlatmayı daha sonra yeniden gösterir. Süre yoksa ayarlanan gecikmeyi kullanır. |
| `argvus-wellness skip` | Ekrandaki hatırlatmayı atlar. |
| `argvus-wellness pause [--duration SÜRE \| --toggle]` | `resume` komutuna kadar veya bir süre için hatırlatmaları durdurur. `--toggle` ile çalışan hatırlatmaları duraklatır, duraklatılmışsa sürdürür; durmuş hizmet yalnızca başlatılır ve hatırlatmalar açık olur. `--duration` ile birlikte kullanılamaz. |
| `argvus-wellness resume` | Duraklatmadan sonra devam eder. |
| `argvus-wellness break start eye\|movement` | Şimdi bir mola başlatır. |
| `argvus-wellness hydration add [ML]` | Su kaydeder. Miktar verilmezse bir bardak. |
| `argvus-wellness hydration list [--json]` | Bugünkü su kayıtlarını listeler. |
| `argvus-wellness hydration edit ID ML` | Bir kaydın miktarını değiştirir. |
| `argvus-wellness hydration remove ID` | Bir kaydı siler. |
| `argvus-wellness stats [--today \| --day YYYY-MM-DD] [--json]` | Bir günde neyin tamamlandığını gösterir. |
| `argvus-wellness completions SHELL` | Bir kabuğun tamamlama betiğini yazdırır. |

## Çıkış kodları

| Kod | Anlamı |
|---|---|
| 0 | Başarılı |
| 1 | Başarısız |
| 2 | Yanlış kullanım |
| 3 | Hizmet kullanılamıyor |
| 4 | Yapılacak bir şey yok: ekranda hatırlatma yok ya da hatırlatma zaten yanıtlanmış veya artık yok |

## Henüz dahil değil

Pomodoro zamanlayıcıları, boşta kalma ve tam ekran algılama, sesler, profiller, ekran süresi, nefes egzersizleri ve göz kırpma hatırlatması bu sürümde yer almaz.
