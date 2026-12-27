<div align="center">

<a href="README.md">English</a> · <strong>Русский</strong> · <a href="README.fa.md">فارسی</a>

<img src="assets/readme/relay-map.svg" width="100%" alt="CS2 Network Intelligence">

<a href="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml"><img src="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml/badge.svg?branch=main" alt="Windows build"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-146b58" alt="MIT"></a>
<a href="BUILD.md"><img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-1565ad" alt="Windows 10 / 11 x64"></a>
<a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2021-b94b28?logo=rust&logoColor=white" alt="Rust 2021"></a>
<a href="src/store.rs"><img src="https://img.shields.io/badge/SQLite-local-116855?logo=sqlite&logoColor=white" alt="SQLite"></a>
<a href="assets/readme/project-logo.svg"><img src="https://img.shields.io/badge/SVG-logo-473994" alt="SVG logo"></a>

<a href="https://github.com/axshuri/CS2-Network/releases">Релизы</a>　·　<a href="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml">Сборки Windows</a>　·　<a href="USER_GUIDE.md">Руководство</a>　·　<a href="https://github.com/axshuri/CS2-Network/issues">Обсуждение ошибок</a>

</div>

# CS2 Network Intelligence

**Изменился маршрут или один из узлов просто перестал отвечать?** В этом приложении для Windows можно выбрать ретранслятор Steam Datagram Relay (SDR), выполнить трассировку до его IP-адреса и сравнить результат с предыдущим замером. Для доменных имён можно отдельно сравнить ответы DNS-серверов.

## Как скачать и запустить

1. Найдите ZIP-архив для Windows x64 и файл `SHA256SUMS.txt` в разделе [Releases](https://github.com/axshuri/CS2-Network/releases). Если готового релиза нет, войдите в GitHub, откройте успешный запуск **Windows build** в [GitHub Actions](https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml) и скачайте **CS2NetworkIntelligence-Windows-x64-N** из раздела **Artifacts**.
2. Распакуйте архив из Actions. Внутри вы найдёте ZIP с программой и файл контрольных сумм. Выполните в PowerShell команду `Get-FileHash .\CS2NetworkIntelligence-Windows-x64.zip -Algorithm SHA256` и сверьте результат со строкой для этого архива в `SHA256SUMS.txt`. Для релиза подставьте имя скачанного файла.
3. Распакуйте ZIP с программой и запустите `CS2NetworkIntelligence.exe` с обычными правами пользователя.

GitHub хранит сборки Actions 21 день. Если срок истёк, программу можно собрать из исходного кода. Значок сборки показывает состояние ветки main. Чтобы узнать, какие изменения вошли в скачанную версию, проверьте коммит сборки.

## Первая трассировка

1. На экране **Dashboard** нажмите **Check relays**. В режиме **VPN layout** для этого служит большая круглая кнопка. Режим меняет только интерфейс. Сетевое подключение остаётся прежним.
2. В **Server Explorer** найдите страну или регион и нажмите **Trace** рядом с ретранслятором. Его адрес появится в **Route Analyzer**.
3. Выберите **ICMP trace** и нажмите **Run diagnostic**. Программа сохранит результат в **Test History**.
4. Повторите замер для того же IP-адреса с теми же настройками. В **Route Comparison** отметьте первый результат буквой **A**, второй — **B**.

> [!IMPORTANT]
> **Check relays** обновляет каталог Steam и собирает отчёт по локальной истории. Новые TCP-подключения и трассировки при этом не запускаются. **Untested** означает, что для адреса ещё нет сохранённых замеров.

### Что входит в отчёт

В режиме **One per country** для каждой выбранной страны в отчёт попадает ретранслятор с наибольшим числом сохранённых замеров. Записи без известной страны пропускаются. В меню **Countries** можно выбрать все страны или снять все отметки. **Reset** возвращает исходный выбор всех известных стран. Режим **All listings** включает весь каталог.

В отчёте видны число успешных TCP-подключений, среднее время успешного подключения, доля трассировок ICMP с ответом от цели и число переходов в последней трассировке, если цель ответила. Данные разных портов объединяются по IP-адресу. В **Test History** отчёт можно экспортировать в CSV, JSON, Markdown или HTML.

## Как читать результаты

<img src="assets/readme/trace.svg" width="100%" alt="Пример трассировки. Второй узел молчит, конечный отвечает за 31 мс.">

В этом примере второй узел промолчал, но третий узел и получатель ответили. **31 мс** — время пути от компьютера до получателя и обратно. Если сложить значения всех узлов, одни и те же участки пути будут учтены несколько раз. По отсутствию ответа от одного узла нельзя судить о потере пакетов в игре.

| Вопрос | Где посмотреть |
| --- | --- |
| Изменился ли путь? | Сравните адреса ответивших узлов и время отклика в **Route Comparison**. |
| Разные DNS-серверы возвращают разные адреса? | Введите доменное имя в **DNS Lab** и нажмите **Benchmark DNS**. При обращении по IP-адресу DNS не используется. |
| Доступна ли служба TCP? | В **Route Analyzer** выбирайте **TCP connect** только для известной службы и её порта. Время подключения не показывает задержку в матче CS2. |
| Почему операция прервалась? | Откройте **Activity Logs** и проверьте этапы работы и ошибки. |

## Данные и брандмауэр Windows

История и настройки хранятся в `%LOCALAPPDATA%\CS2NetworkIntelligence\network.sqlite3`. Время указано в UTC. Перед публикацией отчёта проверьте IP-адреса, имена узлов и сведения о локальной сети. В **Settings** можно отключить GeoIP. Если функция включена, выбранный сервис получает публичные IP-адреса ответивших узлов. Для загрузки флагов в FlagCDN передаются коды стран.

В **Firewall Manager** можно просмотреть изменения до запроса прав администратора. Сам выбор ретрансляторов не меняет правила брандмауэра. После применения изменений снова проверьте список правил.

## Сборка из исходного кода

Понадобятся Windows x64, Git, стабильная версия Rust для MSVC, инструменты сборки Visual Studio для C++ и Windows SDK.

```powershell
git clone https://github.com/axshuri/CS2-Network.git
cd CS2-Network
cargo test --locked --workspace --all-targets
cargo build --locked --release
.\target\release\CS2NetworkIntelligence.exe --startup-check
.\target\release\CS2NetworkIntelligence.exe
```

Проверка запуска отрисовывает интерфейс без открытия окна. Она не проверяет сетевое соединение и работу правил брандмауэра. Подробности см. в разделах [сборка и упаковка](BUILD.md), [архитектура](TECHNICAL_ARCHITECTURE.md) и [известные ограничения](KNOWN_LIMITATIONS.md).

## Как сообщить об ошибке

Укажите коммит сборки, версию Windows, режим интерфейса, шаги для воспроизведения ошибки, ожидаемый и фактический результат. Удалите личные сетевые данные из журналов и снимков экрана.

Независимый проект, не связанный с Valve. Исходный код и оригинальные материалы проекта доступны по [лицензии MIT](LICENSE). См. [уведомления о зависимостях и шрифтах](THIRD-PARTY-NOTICES.txt). [Обзор родственных проектов и благодарности](research/REPOSITORY_ANALYSIS.md).
