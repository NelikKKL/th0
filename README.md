# th01-web

Порт `th01/` из [ReC98](https://github.com/nmlgc/ReC98) (Touhou Reiiden) на Rust → WebAssembly.
Репозиторий содержит **только код**. Оригинальные игровые файлы сюда не кладутся.

## Запуск локально

```
cargo test                  # headless-тесты (нативно, без браузера)
python tools/build.py       # cargo build --target wasm32-unknown-unknown + сборка dist/
python tools/serve.py       # http://127.0.0.1:8000/
```

Или скачай артефакт `th01-web` из GitHub Actions, распакуй в `dist/` и запусти `python tools/serve.py`.
Оригинальные файлы игры клади в `assets/` (регистр имён не важен). Сервер нужен именно `tools/serve.py`:
он отдаёт заголовки COOP/COEP (без них нет `SharedArrayBuffer`/`Atomics.wait`).

## Как устроен перенос

| ReC98 | Здесь |
|---|---|
| `th01/a/b.cpp` + `b.hpp` | `src/th01/a/b.rs` (одним файлом) |
| `th01/N_xx.cpp`, состоящие только из `#include` | не переносятся (артефакт сборки ReC98), см. `PORTING.md` |
| `platform/x86real/pc98/*.cpp` | `src/platform/x86real/pc98/*.rs` |
| `libs/master.lib/*.asm` (по файлу на функцию) | `src/libs/master_lib/*.rs`, сгруппировано; в doc-комментарии указан исходный `.asm` |
| глобальные переменные ZUN | `static mut` с теми же именами (код однопоточный) |

Правила перевода:

* Имена функций, переменных и файлов сохраняются. Структуры/классы остаются как есть (`#![allow(non_camel_case_types, ...)]`).
* Turbo C++ `int` = 16 бит → `i16`, `long` → `i32`, `char` → `i8`, `unsigned char` → `u8`. Это сохраняет переполнения и округления.
* Арифметический сдвиг и другие «баги ZUN» воспроизводятся намеренно (комментарии из оригинала переносятся).
* Всё, что ещё не перенесено, но уже вызывается, — `todo_stub!("имя")`: пишет в консоль один раз и ничего не делает. Каждый такой вызов виден в `PORTING.md` как `partial`.

### Файлы, которых нет в ReC98 (только для веба)

* `src/lib.rs`, `src/host.rs` — точка входа и мост к JS.
* `src/platform/x86real/pc98/machine.rs` — эмулируемое железо: VRAM (2 страницы × 4 плоскости), GRCG, палитра, порты.
* `web/*`, `tools/*`, `.github/workflows/build.yml`.

### Busy-wait циклы

Счётчики `z_vsync_Count1/2` меняются только внутри `vsync_tick()` (в оригинале это прерывание). Поэтому
любой цикл `while(z_vsync_Count1 < n) {}` переводится как `while ... { vsync_tick(); }`
(пример: `frame_delay()`). Остальные ожидания (`z_vsync_wait`, палитровые фейды, `delay`) уже блокирующие.

### Блокирующий код

Код ZUN блокирующий (`frame_delay`, ожидание vsync и т.п.). Поэтому игра исполняется в Web Worker, а ожидание
кадра — это вызов `host_wait_vsync()`, который засыпает через `Atomics.wait` (56.423 Гц, как у PC-98).
Благодаря этому функции переносятся как есть, без `async`. Каждый оригинальный exe (ZUNSOFT, OP, REIIDEN, FUUIN)
— отдельный экспорт wasm и отдельный экземпляр, как отдельный DOS-процесс.

## Статус

См. `PORTING.md` (генерируется `python tools/gen_porting.py <путь к ReC98>`).
