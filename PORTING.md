# Прогресс переноса th01 → Rust

Файл генерируется: `python tools/gen_porting.py <путь к ReC98>`. Не править руками.

Правила: `foo.hpp` + `foo.cpp` → один `src/<путь>/foo.rs`. `stub` — файл только из `#include` (артефакт сборки ReC98), портировать нечего. `partial` — файл есть, но в нём остались `TODO(port)` / `todo_stub!`.

**Итого:** 123 done, 8 partial, 13 todo, 55 stub (строк кода без стабов: 33563, готово ≈ 72%).

## master.lib / platform (asm → Rust)

| Функция | Статус | Где |
|---|---|---|
| `irand` | done | src/libs/master_lib/random.rs |
| `iatan2` | done | src/libs/master_lib/atan.rs |
| `isqrt` | todo |  |
| `random_seed` | done | src/libs/master_lib/random.rs |
| `key_start` | done | src/libs/master_lib/key.rs |
| `key_end` | done | src/libs/master_lib/key.rs |
| `key_beep_off` | done | src/libs/master_lib/key.rs |
| `key_sense` | done | src/libs/master_lib/key.rs |
| `key_sense_bios` | done | src/libs/master_lib/key.rs |
| `file_ropen` | done | src/libs/master_lib/file.rs |
| `file_read` | done | src/libs/master_lib/file.rs |
| `file_seek` | done | src/libs/master_lib/file.rs |
| `file_close` | done | src/libs/master_lib/file.rs |
| `file_create` | done | src/libs/master_lib/file.rs |
| `file_write` | done | src/libs/master_lib/file.rs |
| `file_exist` | done | src/libs/master_lib/file.rs |
| `graph_start` | done | src/libs/master_lib/graph.rs |
| `graph_clear` | done | src/libs/master_lib/graph.rs |
| `graph_show` | done | src/libs/master_lib/graph.rs |
| `graph_hide` | done | src/libs/master_lib/graph.rs |
| `graph_accesspage` | done | src/libs/master_lib/graph.rs |
| `graph_showpage` | done | src/libs/master_lib/graph.rs |
| `graph_mode_change` | done | src/libs/master_lib/graph.rs |
| `graph_scrollup` | done | src/libs/master_lib/graph.rs |
| `graph_pi_load_pack` | todo |  |
| `grc_setclip` | done | src/libs/master_lib/clip.rs |
| `grcg_setcolor` | done | src/libs/master_lib/grcg.rs |
| `grcg_off` | done | src/libs/master_lib/grcg.rs |
| `grcg_pset` | done | src/libs/master_lib/grcg.rs |
| `grcg_hline` | done | src/libs/master_lib/grcg.rs |
| `grcg_byteboxfill_x` | done | src/libs/master_lib/grcg.rs |
| `grcg_circlefill` | done | src/libs/master_lib/grcg.rs |
| `palette_init` | done | src/libs/master_lib/palette.rs |
| `palette_show` | done | src/libs/master_lib/palette.rs |
| `palette_settone` | done | src/libs/master_lib/palette.rs |
| `tone_black` | done | src/libs/master_lib/palette.rs |
| `tone_100` | done | src/libs/master_lib/palette.rs |
| `respal_create` | done | src/libs/master_lib/resdata.rs |
| `respal_free` | done | src/libs/master_lib/resdata.rs |
| `resdata_free` | done | src/libs/master_lib/resdata.rs |
| `super_entry_bfnt` | done | src/libs/master_lib/super_.rs |
| `super_free` | done | src/libs/master_lib/super_.rs |
| `super_put_8` | done | src/libs/master_lib/super_.rs |
| `super_wave_put` | done | src/libs/master_lib/super_.rs |
| `text_clear` | done | src/libs/master_lib/text.rs |
| `text_fillca` | done | src/libs/master_lib/text.rs |
| `text_width` | todo |  |
| `text_cursor_hide` | done | src/libs/master_lib/text.rs |
| `text_systemline_hide` | done | src/libs/master_lib/text.rs |
| `mem_assign_all` | done | src/libs/master_lib/mem.rs |
| `mem_unassign` | done | src/libs/master_lib/mem.rs |
| `egc_start` | done | src/platform/x86real/pc98/egc.rs |
| `egc_on` | done | src/platform/x86real/pc98/egc.rs |
| `egc_off` | done | src/platform/x86real/pc98/egc.rs |
| `page_show` | done | src/platform/x86real/pc98/page.rs |
| `page_access` | done | src/platform/x86real/pc98/page.rs |

## th01/


### `th01/`

| Файл | Строк | Статус |
|---|---:|---|
| `common` (.h) | 17 | done |
| `fuuin_01` (.cpp) | 119 | done |
| `fuuin_02` (.cpp) | 112 | done |
| `fuuin_04` (.cpp) | 125 | done |
| `main_01` (.cpp) | 1005 | partial |
| `main_19` (.cpp) | 114 | todo |
| `op_01` (.cpp) | 875 | done |
| `rank` (.h) | 39 | done |
| `resident` (.hpp) | 120 | done |
| `score` (.h) | 6 | done |
| `v_colors` (.hpp) | 8 | done |
| `zunsoft` (.cpp) | 262 | done |

### `th01/core/`

| Файл | Строк | Статус |
|---|---:|---|
| `initexit` (.cpp+.hpp) | 101 | done |
| `resstuff` (.cpp+.hpp) | 96 | done |

### `th01/end/`

| Файл | Строк | Статус |
|---|---:|---|
| `end` (.cpp+.hpp) | 612 | done |
| `pic` (.cpp+.hpp) | 70 | done |
| `type` (.hpp) | 20 | done |

### `th01/formats/`

| Файл | Строк | Статус |
|---|---:|---|
| `bos` (.hpp) | 91 | done |
| `cfg` (.hpp) | 24 | done |
| `grc` (.cpp+.hpp) | 148 | done |
| `grf` (.hpp) | 26 | done |
| `grp` (.cpp+.h) | 175 | done |
| `grz` (.cpp+.h) | 303 | done |
| `img_data` (.cpp) | 67 | done |
| `pf` (.cpp+.hpp) | 293 | done |
| `ptn` (.cpp+.hpp) | 330 | done |
| `ptn_0to1` (.cpp) | 16 | done |
| `ptn_data` (.hpp) | 36 | done |
| `ptn_main` (.cpp) | 230 | done |
| `ptn_snap` (.cpp) | 51 | done |
| `scoredat` (.hpp) | 45 | done |
| `sprfmt_h` (.hpp) | 16 | done |
| `stagedat` (.hpp) | 81 | done |

### `th01/hardware/`

| Файл | Строк | Статус |
|---|---:|---|
| `egc` (.h) | 23 | done |
| `egc_impl` (.hpp) | 22 | done |
| `egcrect` (.cpp) | 29 | done |
| `egcrows` (.cpp+.hpp) | 31 | done |
| `egcstart` (.cpp) | 7 | done |
| `egcwave` (.cpp+.hpp) | 43 | done |
| `frmdelay` (.cpp+.h) | 9 | done |
| `graph` (.cpp+.h) | 1174 | done |
| `grcg` (.hpp) | 11 | done |
| `grcg8x8m` (.cpp+.hpp) | 32 | done |
| `grp2xscs` (.cpp+.hpp) | 109 | done |
| `grp_text` (.cpp+.hpp) | 52 | done |
| `grph1to0` (.cpp+.hpp) | 35 | done |
| `grpinv32` (.cpp+.hpp) | 102 | done |
| `grppfnfx` (.cpp) | 36 | done |
| `grppsafx` (.cpp+.h) | 192 | done |
| `input` (.hpp) | 110 | done |
| `input_mf` (.cpp) | 16 | done |
| `input_rs` (.cpp) | 14 | done |
| `palette` (.h) | 144 | done |
| `pgtrans` (.cpp+.hpp) | 132 | done |
| `planar` (.h) | 16 | done |
| `scrollup` (.cpp+.hpp) | 55 | done |
| `text` (.h) | 37 | done |
| `tram_x16` (.cpp+.hpp) | 156 | partial |
| `vplanset` (.cpp+.h) | 14 | done |
| `vsync` (.cpp+.hpp) | 108 | done |
| `ztext` (.cpp+.hpp) | 251 | done |

### `th01/hiscore/`

| Файл | Строк | Статус |
|---|---:|---|
| `regist` (.cpp+.hpp) | 734 | done |
| `score_nm` (.cpp) | 7 | done |
| `scorelod` (.cpp) | 125 | done |

### `th01/main/`

| Файл | Строк | Статус |
|---|---:|---|
| `bonus` (.cpp+.hpp) | 543 | done |
| `debug` (.cpp+.hpp) | 199 | todo |
| `entity` (.hpp) | 24 | todo |
| `extend` (.cpp+.hpp) | 25 | done |
| `hiscore` (.cpp+.hpp) | 10 | done |
| `particle` (.cpp+.hpp) | 192 | done |
| `playfld` (.hpp) | 58 | done |
| `select_r` (.cpp) | 38 | done |
| `shape` (.cpp+.hpp) | 302 | partial |
| `spawnray` (.hpp) | 33 | done |

### `th01/main/boss/`

| Файл | Строк | Статус |
|---|---:|---|
| `b05` (.cpp) | 784 | done |
| `b10j` (.cpp) | 1348 | done |
| `b10m` (.cpp) | 2066 | todo |
| `b15j` (.cpp) | 1162 | done |
| `b15m` (.cpp) | 2149 | todo |
| `b20j` (.cpp) | 1844 | done |
| `b20m` (.cpp) | 2968 | todo |
| `boss` (.hpp) | 117 | done |
| `defeat` (.cpp+.hpp) | 218 | done |
| `entity_a` (.cpp+.hpp) | 1139 | partial |
| `hit` (.cpp) | 91 | done |
| `nop` (.cpp) | 5 | todo |
| `palette` (.cpp+.hpp) | 30 | done |

### `th01/main/bullet/`

| Файл | Строк | Статус |
|---|---:|---|
| `laser_s` (.cpp+.hpp) | 310 | done |
| `line` (.cpp+.hpp) | 79 | todo |
| `missile` (.cpp+.hpp) | 277 | done |
| `pellet` (.cpp+.hpp) | 1039 | done |
| `pellet_c` (.cpp+.hpp) | 55 | done |
| `pellet_s` (.cpp+.hpp) | 49 | done |

### `th01/main/hud/`

| Файл | Строк | Статус |
|---|---:|---|
| `hp` (.cpp+.hpp) | 184 | done |
| `hud` (.cpp+.hpp) | 538 | done |
| `menu` (.cpp+.hpp) | 280 | done |

### `th01/main/player/`

| Файл | Строк | Статус |
|---|---:|---|
| `anim` (.cpp+.hpp) | 293 | done |
| `bomb` (.cpp+.hpp) | 273 | partial |
| `bomb_d_f` (.cpp) | 16 | done |
| `gameover` (.cpp+.hpp) | 97 | done |
| `inv_spr` (.cpp) | 64 | todo |
| `move` (.cpp) | 17 | done |
| `orb` (.cpp+.hpp) | 297 | done |
| `player` (.cpp+.hpp) | 1129 | done |
| `shot` (.cpp+.hpp) | 254 | done |

### `th01/main/stage/`

| Файл | Строк | Статус |
|---|---:|---|
| `card` (.cpp+.hpp) | 248 | done |
| `item` (.cpp+.hpp) | 446 | done |
| `palette` (.cpp+.hpp) | 17 | done |
| `stageobj` (.cpp+.hpp) | 1256 | done |
| `stages` (.hpp) | 36 | done |
| `timer` (.cpp+.hpp) | 228 | done |

### `th01/math/`

| Файл | Строк | Статус |
|---|---:|---|
| `clamp` (.hpp) | 102 | done |
| `digit` (.hpp) | 7 | done |
| `dir` (.hpp) | 10 | done |
| `overlap` (.hpp) | 92 | done |
| `polar` (.hpp) | 50 | partial |
| `str_val` (.cpp+.hpp) | 58 | done |
| `subpixel` (.hpp) | 135 | done |
| `vector` (.cpp+.hpp) | 24 | done |
| `wave` (.hpp) | 6 | done |

### `th01/shiftjis/`

| Файл | Строк | Статус |
|---|---:|---|
| `bonus` (.hpp) | 45 | done |
| `debug` (.hpp) | 34 | todo |
| `end` (.hpp) | 83 | done |
| `entrance` (.hpp) | 19 | done |
| `fns` (.hpp) | 36 | partial |
| `fwnum` (.hpp) | 6 | done |
| `hud` (.hpp) | 45 | done |
| `item` (.hpp) | 5 | todo |
| `op` (.hpp) | 45 | todo |
| `regist` (.hpp) | 55 | done |
| `routesel` (.hpp) | 8 | done |
| `scoredat` (.hpp) | 11 | done |
| `title` (.hpp) | 3 | done |

### `th01/snd/`

| Файл | Строк | Статус |
|---|---:|---|
| `mdrv2` (.cpp+.h) | 177 | partial |

### `th01/sprites/`

| Файл | Строк | Статус |
|---|---:|---|
| `bonusbox` (.hpp) | 3 | done |
| `ileave_m` (.hpp) | 11 | done |
| `laser_s` (.hpp) | 5 | done |
| `leaf` (.hpp) | 2 | todo |
| `main_grc` (.h) | 13 | done |
| `main_ptn` (.h) | 150 | done |
| `pellet` (.h) | 4 | done |
| `pellet_c` (.hpp) | 9 | done |
| `pillar` (.hpp) | 2 | done |
| `shape8x8` (.hpp) | 22 | done |

## Стабы (портировать не нужно)

`th01/2x_fuuin`, `th01/2x_main`, `th01/bullet_l`, `th01/egcrows`, `th01/egcwave`, `th01/f_imgd`, `th01/f_imgd_f`, `th01/frmdelay`, `th01/fuuin_03`, `th01/fuuin_10`, `th01/fuuin_11`, `th01/graph`, `th01/grp_text`, `th01/grph1to0`, `th01/grpinv32`, `th01/grz`, `th01/initexit`, `th01/input_mf`, `th01/main_07`, `th01/main_08`, `th01/main_09`, `th01/main_14`, `th01/main_15`, `th01/main_17`, `th01/main_18`, `th01/main_20`, `th01/main_21`, `th01/main_23`, `th01/main_24`, `th01/main_25`, `th01/main_26`, `th01/main_27`, `th01/main_28`, `th01/main_29`, `th01/main_30`, `th01/main_31`, `th01/main_32`, `th01/main_33`, `th01/main_34`, `th01/main_35`, `th01/main_36`, `th01/main_37`, `th01/main_38`, `th01/mdrv2`, `th01/op_07`, `th01/op_09`, `th01/pf`, `th01/pgtrans`, `th01/ptn`, `th01/ptn_0to1`, `th01/resstuff`, `th01/scrollup`, `th01/vplanset`, `th01/vsync`, `th01/ztext`

## Данные, собираемые ReC98 из исходников

`th01/sprites/*.bmp` (+ `.hpp`) — битмапы спрайтов, которые билд ReC98 конвертирует в массивы. При переносе понадобится конвертер (TODO).
