# Ollama MCP Extension 🤖

## 📋 Описание

Мощное расширение для Claude Desktop, предоставляющее полный контроль над Ollama - локальными AI моделями.

## 🛠 Инструменты

### `ollama-control`
Полное управление Ollama с административными правами
- **Сервис:**
  - `start` - Запуск Ollama службы
  - `stop` - Остановка Ollama службы
  - `restart` - Перезапуск Ollama службы
  - `status` - Проверка статуса
  - `install` - Установка Ollama

- **Модели:**
  - `list_models` - Список установленных моделей
  - `pull_model` - Скачивание модели (model="llama2")
  - `remove_model` - Удаление модели

- **AI Инференс:**
  - `generate` - Генерация текста (model="llama2", prompt="...")
  - `chat` - Чат с моделью (model="llama2", messages=[...])

## 📦 Установка

1. **Скачать**: `mcp-ollama.mcpb`
2. **Открыть Claude Desktop**
3. **Установить расширение**

## 🎯 Использование

### Управление сервисом:
```
Используй ollama-control для запуска Ollama: action="start"
Используй ollama-control для проверки статуса: action="status"
```

### Работа с моделями:
```
Используй ollama-control для списка моделей: action="list_models"
Используй ollama-control для скачивания модели: action="pull_model", model="llama2"
```

### AI генерация:
```
Используй ollama-control для генерации: action="generate", model="llama2", prompt="Привет!"
Используй ollama-control для чата: action="chat", model="llama2", prompt="Как дела?"
```

## ⚡ Характеристики

- **Полная интеграция** с Ollama API
- **Административные права** для управления службами
- **Все популярные модели**: llama2, codellama, mistral, etc.
- **Стриминг поддержка** для real-time ответов

## 🔒 Безопасность

⚠️ Требует админ права для управления Ollama службой.

---

**✅ ГОТОВО К ИСПОЛЬЗОВАНИЮ**