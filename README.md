# Bank-tools

Библиотека и набор CLI-утилит на Rust для чтения, парсинга, конвертации и поэлементного сравнения финансовых транзакций между форматами `csv`, `text` и `bin`.

## Структура проекта

```text
bank-tools/
├── Cargo.toml
├── Cargo.lock
├── rustfmt.toml
├── README.md
└── src/
    ├── lib.rs            # Публичный API библиотеки (convert, compare, реэкспорты)
    ├── main.rs           # CLI-утилита converter
    ├── error.rs          # Тип ошибки AppError
    ├── model.rs          # Transaction и TransactionKind
    ├── format.rs         # Enum Format и методы read_transactions / write_transactions
    ├── format/
    │   ├── common.rs     # Общая логика чтения/записи для текстовых форматов
    │   ├── csv.rs        # Чтение и запись CSV
    │   ├── text.rs       # Чтение и запись текстового формата
    │   └── bin.rs        # Чтение и запись бинарного формата
    └── bin/
        └── comparer.rs   # CLI-утилита comparer
```

## Поддерживаемые форматы

### 1. CSV (`csv`)

Первая строка — строгий заголовок `date,category,kind,amount`, далее записи, разделённые запятой `,`. Пустые строки в конце файла игнорируются, в середине — возвращают ошибку.

```csv
date,category,kind,amount
2026-04-01,salary,income,120000
2026-04-02,rent,expense,40000
```

### 2. Текстовый (`text`)

Без заголовка. Одна строка — одна транзакция, поля разделены точкой с запятой `;`:

```text
2026-04-01;salary;income;120000
2026-04-02;rent;expense;40000
```

### 3. Бинарный (`bin`)

Детерминированный формат для потокового чтения и записи через `Read`/`Write`. Порядок байтов для всех числовых полей — **big-endian**.

**Заголовок файла (8 байт):**

| Поле | Тип / Размер | Описание |
| --- | --- | --- |
| `magic` | `[u8; 4]` (4 байта) | Сигнатура формата: `b"BKTL"` |
| `count` | `u32` (4 байта) | Количество транзакций в файле |

**Запись (повторяется `count` раз):**

| Поле | Тип / Размер | Описание |
| --- | --- | --- |
| `date_len` | `u16` (2 байта) | Длина строки даты в байтах |
| `date` | `[u8; date_len]` | Дата в кодировке UTF-8 (`YYYY-MM-DD`) |
| `category_len` | `u16` (2 байта) | Длина строки категории в байтах |
| `category` | `[u8; category_len]` | Категория в кодировке UTF-8 |
| `kind` | `u8` (1 байт) | Тип операции: `0` — `income`, `1` — `expense` |
| `amount` | `i64` (8 байт) | Сумма операции |


Если после чтения `count` записей в потоке остаются лишние байты, парсер возвращает ошибку `TrailingBytes`.

### Референсы

Бинарный формат `BKTL` разработан специально под задачу и вдохновлён стандартными практиками описания бинарных протоколов и файлов:
- [TLV (Type–Length–Value)](https://en.wikipedia.org/wiki/Type%E2%80%93length%E2%80%93value) — схема кодирования строк переменной длины (`длина + UTF-8 байты`).
- [PNG Specification (Chunk Layout)](https://www.w3.org/TR/png/#5DataRep) — использование сигнатуры (`magic`) в начале файла и явного big-endian порядка байтов.

## Сборка

```bash
cargo build --release
```

## Использование

### Конвертер (`сonventer`)

Читает данные из файла (`--input`) или `stdin` и записывает результат в файл (`--output`) или `stdout`.

```bash
# Из файла csv в бинарный файл
cargo run --bin bank-tools -- --input sample.csv --from csv --to bin --output sample.bin

# Из бинарного файла в текстовый файл (stdout)
cargo run --bin bank-tools -- --input sample.bin --from bin --to text

# Через stdin -> stdout
cat sample.csv | cargo run --bin bank-tools -- --from csv --to text
```

### Компаратор (`comparer`)

Парсит два файла и поэлементно сравнивает полученные списки транзакций с учётом порядка и количества записей.

```bash
cargo run --bin comparer -- --file1 sample.csv --format1 csv --file2 sample.bin --format2 bin
```

При совпадении:

```text
Transactions match (8 records).
```

## Тестирование и проверки

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```