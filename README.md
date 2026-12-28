# PourTasks

Küçük ekipler için sade bir görev yönetim uygulaması. Projeni aç, işleri ekibine dağıt, kimin ne yaptığını tek panoda gör.

> **Durum:** Geliştirme aşamasında. Şu an sunucu ve veritabanı altyapısı hazır, özellikler yazılıyor.

## Neden PourTasks?

Jira gibi araçlar güçlü ama küçük bir ekip için ağır: kurulumu, ayarı ve öğrenmesi zaman alır. PourTasks yalnız gerekeni sunmayı hedefliyor: bir pano, net sorumlular ve az tıklama.

## Yol haritası

**İlk hedef**
- [ ] Proje oluşturma
- [ ] Görev açma ve bir kişiye atama
- [ ] Pano: To Do → In Progress → Done

**Ardından**
- [ ] Sprint
- [ ] Yorum ve etiket
- [ ] Bildirim
- [ ] Yetki rolleri

## Teknolojiler

Rust · Axum · PostgreSQL · SQLx · Docker

## Hızlı başlangıç

**Gerekenler:** [Rust](https://rustup.rs) ve [Docker](https://www.docker.com/products/docker-desktop/)

1. Projeyi indir:

   ```bash
   git clone https://github.com/AlaattinEmreERKUS/PourTasks.git
   cd PourTasks
   ```

2. Ana klasörde `.env` adında bir dosya oluştur. `sifren` ve `gizli-anahtar` yerine kendi değerlerini yaz:

   ```env
   POSTGRES_USER=pour-tasks
   POSTGRES_PASSWORD=sifren
   POSTGRES_DB=pour-tasks
   DATABASE_URL=postgres://pour-tasks:sifren@localhost:5432/pour-tasks
   JWT_SECRET=gizli-anahtar
   ```

3. Veritabanını ve sunucuyu başlat:

   ```bash
   docker compose up -d
   cd backend
   cargo run
   ```

4. Tarayıcıda <http://localhost:3000/health> adresini aç. `ok` görüyorsan hazırsın. Tablolar ilk açılışta kendiliğinden oluşur.

## Katkıda bulunma

1. `main`'den yeni bir dal aç: `feature/kisa-aciklama`
2. Değişikliğini yap ve Pull Request aç.
3. Bir ekip arkadaşı onayladıktan sonra birleştirilir.

Kod tek yönlü akar: `handler → service → repository`.
