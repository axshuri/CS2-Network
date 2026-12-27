<div align="center">

<a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <strong>فارسی</strong>

<img src="assets/readme/relay-map.svg" width="100%" alt="CS2 Network Intelligence">

<a href="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml"><img src="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml/badge.svg?branch=main" alt="Windows build"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-146b58" alt="MIT"></a>
<a href="BUILD.md"><img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-1565ad" alt="Windows 10 / 11 x64"></a>
<a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2021-b94b28?logo=rust&logoColor=white" alt="Rust 2021"></a>
<a href="src/store.rs"><img src="https://img.shields.io/badge/SQLite-local-116855?logo=sqlite&logoColor=white" alt="SQLite"></a>
<a href="assets/readme/project-logo.svg"><img src="https://img.shields.io/badge/SVG-logo-473994" alt="SVG logo"></a>

<a href="https://github.com/axshuri/CS2-Network/releases">نسخه‌ها</a>　·　<a href="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml">دریافت از گیت‌هاب</a>　·　<a href="USER_GUIDE.md">راهنما</a>　·　<a href="https://github.com/axshuri/CS2-Network/issues">گزارش مشکل</a>

</div>

<div dir="rtl" lang="fa">

# ‏راهنمای CS2 Network Intelligence

**مسیر اتصال عوض شده یا فقط یکی از روترها دیگر جواب نمی‌دهد؟** با این برنامه در ویندوز می‌توانید یکی از سرورهای واسط استیم (Steam Datagram Relay) را انتخاب کنید، مسیر رسیدن به آن را ببینید و نتیجه را با آزمایش قبلی مقایسه کنید. برای نام‌های دامنه هم می‌توانید پاسخ چند سرویس DNS را کنار هم ببینید.

## دریافت و اجرای برنامه

۱. در بخش [Releases](https://github.com/axshuri/CS2-Network/releases) دنبال فایل فشردهٔ ویندوز ۶۴ بیتی و فایل `SHA256SUMS.txt` بگردید. اگر هنوز نسخه‌ای منتشر نشده، وارد حساب گیت‌هاب شوید. در [GitHub Actions](https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml) یکی از اجراهای موفق **Windows build** را باز کنید و از بخش **Artifacts** فایل `CS2NetworkIntelligence-Windows-x64-N` را بگیرید.

۲. فایل دریافتی از گیت‌هاب را از حالت فشرده خارج کنید. داخل آن یک فایل ZIP حاوی برنامه و یک فایل برای بررسی صحت دانلود هست. دستور زیر را در پاورشل اجرا کنید و نتیجه را با مقدار ثبت‌شده برای همان فایل در `SHA256SUMS.txt` مقایسه کنید. اگر فایل را از بخش انتشار نسخه‌ها گرفته‌اید، نام آن را در دستور جایگزین کنید.

</div>

```powershell
Get-FileHash .\CS2NetworkIntelligence-Windows-x64.zip -Algorithm SHA256
```

<div dir="rtl" lang="fa">

۳. فایل ZIP برنامه را از حالت فشرده خارج کنید و `CS2NetworkIntelligence.exe` را با دسترسی معمولی ویندوز اجرا کنید.

گیت‌هاب خروجی هر اجرا را ۲۱ روز نگه می‌دارد. اگر مهلت دانلود گذشته باشد، می‌توانید برنامه را از روی کد منبع بسازید. نشان وضعیت ساخت در بالای صفحه مربوط به شاخهٔ اصلی است. برای اطلاع از امکانات نسخه‌ای که گرفته‌اید، شناسهٔ کامیت همان نسخه را بررسی کنید.

## اولین آزمایش مسیر

۱. در صفحهٔ **Dashboard** روی **Check relays** بزنید. در نمای **VPN layout** دکمهٔ بزرگ وسط صفحه همین کار را می‌کند. این گزینه فقط ظاهر برنامه را تغییر می‌دهد و اتصال اینترنت شما را دست‌نخورده می‌گذارد.

۲. در **Server Explorer** نام کشور یا منطقه را جست‌وجو کنید. کنار سرور دلخواه روی **Trace** بزنید تا نشانی آن در **Route Analyzer** قرار بگیرد.

۳. گزینهٔ **ICMP trace** را انتخاب کنید و روی **Run diagnostic** بزنید. برنامه نتیجه را در **Test History** ذخیره می‌کند.

۴. آزمایش را با همان نشانی و همان تنظیمات تکرار کنید. در **Route Comparison** نتیجهٔ قبلی را با **A** و نتیجهٔ جدید را با **B** مشخص کنید.

> **نکتهٔ مهم**<br>
> دکمهٔ **Check relays** فهرست سرورهای استیم را به‌روز می‌کند و از نتایج ذخیره‌شده روی رایانه گزارش می‌سازد. با زدن این دکمه، اتصال TCP یا آزمایش مسیر تازه‌ای انجام نمی‌شود. عبارت **Untested** یعنی برای آن نشانی هنوز نتیجه‌ای ذخیره نشده است.

### انتخاب کشورها و خواندن گزارش

در حالت **One per country** از هر کشور انتخاب‌شده، سروری در گزارش می‌آید که بیشترین تعداد آزمایش ذخیره‌شده را دارد. سرورهایی که کشورشان مشخص نیست از این گزارش کنار گذاشته می‌شوند. در منوی **Countries** می‌توانید همهٔ کشورها را انتخاب کنید یا همهٔ انتخاب‌ها را بردارید. با **Reset** دوباره همهٔ کشورهای شناخته‌شده انتخاب می‌شوند. برای دیدن کل فهرست، **All listings** را بزنید.

گزارش تعداد اتصال‌های موفق TCP، میانگین زمان برقراری این اتصال‌ها و تعداد آزمایش‌های ICMP را که از مقصد پاسخ گرفته‌اند نشان می‌دهد. اگر مقصد در آخرین آزمایش پاسخ داده باشد، تعداد گام‌های مسیر را هم می‌بینید. برنامه نتایج پورت‌های مختلف هر نشانی IP را با هم حساب می‌کند. در **Test History** می‌توانید گزارش را در قالب CSV، JSON، Markdown یا HTML ذخیره کنید.

## اعداد مسیر چه می‌گویند؟

<img src="assets/readme/trace.svg" width="100%" alt="نمونهٔ مسیر با پاسخ مقصد در ۳۱ میلی‌ثانیه و بدون پاسخ از گام دوم">

در این مثال، روتر دوم جوابی نداده اما روتر سوم و مقصد پاسخ داده‌اند. عدد **۳۱ میلی‌ثانیه** زمان رفت‌وبرگشت میان رایانه و مقصد است. اگر زمان همهٔ گام‌ها را جمع کنید، بخش‌هایی از مسیر را چند بار حساب می‌کنید. از روی بی‌پاسخ ماندن یک گام به‌تنهایی نمی‌توان نتیجه گرفت که بسته‌های بازی از دست رفته‌اند.

- **آیا مسیر عوض شده؟** در **Route Comparison** نشانی روترهایی را که پاسخ داده‌اند و زمان پاسخشان را مقایسه کنید.
- **آیا سرویس‌های DNS نشانی متفاوتی می‌دهند؟** نام دامنه را در **DNS Lab** وارد کنید و **Benchmark DNS** را بزنید. وقتی مستقیماً از نشانی IP استفاده می‌کنید، نیازی به DNS نیست.
- **آیا سرویس TCP در دسترس است؟** در **Route Analyzer** فقط وقتی از **TCP connect** استفاده کنید که سرویس و پورت آن را می‌شناسید. زمان اتصال، پینگ شما در مسابقه را نشان نمی‌دهد.
- **چرا عملیات متوقف شد؟** مراحل اجرا و خطاها را در **Activity Logs** ببینید.

## اطلاعات شخصی و دیوار آتش ویندوز

برنامه تاریخچه و تنظیمات را در این فایل نگه می‌دارد.

<p dir="ltr"><code>%LOCALAPPDATA%\CS2NetworkIntelligence\network.sqlite3</code></p>

زمان‌ها بر اساس ساعت جهانی (UTC) هستند. پیش از اشتراک‌گذاری گزارش، نشانی‌های IP، نام میزبان‌ها و اطلاعات شبکهٔ محلی را بررسی کنید. در **Settings** می‌توانید GeoIP را خاموش کنید. اگر این قابلیت روشن باشد، برنامه نشانی عمومی دستگاه‌هایی را که پاسخ داده‌اند به سرویس منتخب می‌فرستد. برای دریافت تصویر پرچم‌ها هم کد کشورها را به FlagCDN می‌فرستد.

در **Firewall Manager** می‌توانید پیش از درخواست دسترسی مدیر، تغییرات را مرور کنید. انتخاب سرورها به‌تنهایی قوانین دیوار آتش را تغییر نمی‌دهد. پس از اعمال تغییرات، فهرست قوانین را دوباره بررسی کنید.

## ساخت برنامه از روی کد منبع

برای ساخت برنامه به ویندوز ۶۴ بیتی، گیت، نسخهٔ پایدار Rust با ابزارهای MSVC، ابزارهای ساخت ویژوال استودیو برای زبان <code dir="ltr">C++</code> و بستهٔ Windows SDK نیاز دارید.

</div>

```powershell
git clone https://github.com/axshuri/CS2-Network.git
cd CS2-Network
cargo test --locked --workspace --all-targets
cargo build --locked --release
.\target\release\CS2NetworkIntelligence.exe --startup-check
.\target\release\CS2NetworkIntelligence.exe
```

<div dir="rtl" lang="fa">

آزمایش راه‌اندازی، رابط کاربری را بدون باز کردن پنجره اجرا می‌کند. این آزمایش اتصال واقعی شبکه و تغییر قوانین دیوار آتش را بررسی نمی‌کند. برای جزئیات بیشتر [راهنمای ساخت](BUILD.md)، [معماری برنامه](TECHNICAL_ARCHITECTURE.md) و [محدودیت‌های شناخته‌شده](KNOWN_LIMITATIONS.md) را بخوانید.

## گزارش مشکل

شناسهٔ کامیت، نسخهٔ ویندوز، نمای برنامه و مراحل تکرار مشکل را بنویسید. توضیح دهید انتظار داشتید چه اتفاقی بیفتد و در عمل چه دیدید. پیش از فرستادن گزارش یا تصویر صفحه، اطلاعات خصوصی شبکه را حذف کنید.

این پروژه مستقل است و به شرکت Valve وابستگی ندارد. کد و آثار اصلی پروژه با [مجوز MIT](LICENSE) منتشر می‌شوند. [مجوز کتابخانه‌ها و قلم‌ها](THIRD-PARTY-NOTICES.txt) را هم ببینید. [معرفی پروژه‌های مرتبط و قدردانی](research/REPOSITORY_ANALYSIS.md)

</div>
