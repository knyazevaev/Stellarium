# STELARIUM

Первая основа браузера STELARIUM на Rust + Tao + Wry (Windows / WebView2).

## Требования
- Windows 10/11
- Rust stable
- Microsoft Edge WebView2 Runtime

## Запуск
Откройте PowerShell в папке проекта и выполните:

```powershell
cargo run
```

Сборка: `cargo build --release`

## Уже есть
- Окно STELARIUM
- Отдельная верхняя панель и область веб-страницы
- Адресная строка: URL или поиск Google
- Назад / вперёд / обновить
- Чёрно-белый интерфейс

## Следующие этапы
Настоящие вкладки, история, закладки, загрузки, настройки, Gemini и менеджер паролей.
Расширения Chrome Web Store не поддерживаются обычным WebView2 автоматически.

Не добавляйте API-ключи в исходный код или GitHub.
