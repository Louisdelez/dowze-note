# Dowze Note — Russian catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Форматы

month-long-1 = января
month-long-2 = февраля
month-long-3 = марта
month-long-4 = апреля
month-long-5 = мая
month-long-6 = июня
month-long-7 = июля
month-long-8 = августа
month-long-9 = сентября
month-long-10 = октября
month-long-11 = ноября
month-long-12 = декабря
month-short-1 = янв.
month-short-2 = февр.
month-short-3 = мар.
month-short-4 = апр.
month-short-5 = мая
month-short-6 = июн.
month-short-7 = июл.
month-short-8 = авг.
month-short-9 = сент.
month-short-10 = окт.
month-short-11 = нояб.
month-short-12 = дек.
weekday-long-1 = понедельник
weekday-long-2 = вторник
weekday-long-3 = среда
weekday-long-4 = четверг
weekday-long-5 = пятница
weekday-long-6 = суббота
weekday-long-7 = воскресенье
weekday-short-1 = пн
weekday-short-2 = вт
weekday-short-3 = ср
weekday-short-4 = чт
weekday-short-5 = пт
weekday-short-6 = сб
weekday-short-7 = вс
date-short = { $day } { $month }
date-long = { $day } { $month } { $year } г.
date-weekday = { $weekday }, { $day } { $month }
clock-style = h24
time-am = AM
time-pm = PM
relative-now = только что
relative-minutes-ago = { $count ->
    [one] { $count } минуту назад
    [few] { $count } минуты назад
    [many] { $count } минут назад
   *[other] { $count } минуты назад
}
relative-hours-ago = { $count ->
    [one] { $count } час назад
    [few] { $count } часа назад
    [many] { $count } часов назад
   *[other] { $count } часа назад
}
relative-days-ago = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
    [many] { $count } дней назад
   *[other] { $count } дня назад
}
relative-in-minutes = { $count ->
    [one] через { $count } минуту
    [few] через { $count } минуты
    [many] через { $count } минут
   *[other] через { $count } минуты
}
relative-in-hours = { $count ->
    [one] через { $count } час
    [few] через { $count } часа
    [many] через { $count } часов
   *[other] через { $count } часа
}
relative-in-days = { $count ->
    [one] через { $count } день
    [few] через { $count } дня
    [many] через { $count } дней
   *[other] через { $count } дня
}
relative-today-at = сегодня, { $time }
relative-yesterday-at = вчера, { $time }
relative-tomorrow-at = завтра, { $time }
day-today = Сегодня
day-tomorrow = Завтра
day-yesterday = Вчера
duration-under-minute = меньше минуты
duration-minutes-short = { $count } мин
duration-hours-short = { $count } ч
duration-days-short = { $count } дн.
duration-months = { $count ->
    [one] { $count } месяц
    [few] { $count } месяца
    [many] { $count } месяцев
   *[other] { $count } месяца
}
duration-years = { $count ->
    [one] { $count } год
    [few] { $count } года
    [many] { $count } лет
   *[other] { $count } года
}

## Библиотека

library-all-notes = Все заметки
library-recents = Недавние
library-favorites = Избранное
library-unfiled = Без папки
library-unfiled-one = Без папки
library-trash = Недавно удалённые
library-shared-with-me = Доступные мне
library-my-library = Моя библиотека
library-empty-all = Здесь появятся ваши заметки и импортированные файлы.
library-empty-folder = Папка «{ $name }» пуста.
library-empty-search = По этому запросу ничего не найдено.
library-empty-trash = Удалённые заметки хранятся здесь 30 дней.
library-empty-favorites = Добавляйте заметки в избранное, чтобы находить их здесь.
library-empty-recents = Здесь появятся заметки, которые вы открываете.
library-search-results = Результаты по запросу «{ $query }»
library-untitled-divider = Разделитель без названия
library-untitled-subject = Предмет без названия
library-untitled-folder = Папка без названия
library-untitled-note = Заметка без названия
library-dated-note = Заметка от { $date }
library-untitled = Без названия
library-folders = Папки
library-copy-title = { $title } (копия)
library-export-archive-name = Библиотека Dowze Note.zip
library-folder-not-found = Папка не найдена.
library-folder-too-deep = Папки можно вкладывать друг в друга не более чем на шесть уровней.
library-move-impossible = Невозможно переместить: возникнет цикл или слишком много уровней.

## Редактор

editor-unknown-panel = Это представление больше не существует.
editor-invalid-id = Недопустимый идентификатор.
editor-unknown-sticker = Стикер не найден.
editor-unknown-template = Шаблон не найден.
editor-no-thumbnail = Миниатюра недоступна.
editor-select-two = Выберите не менее двух элементов.
editor-no-group = В выделении нет группы.
editor-empty-selection = Ничего не выбрано.
editor-select-one-image = Выберите одно изображение.
editor-feature-unavailable = Эта функция здесь недоступна.
editor-last-page = Нельзя удалить последнюю страницу.
editor-unknown-page = Страница не найдена.
editor-image-unreadable = Не удаётся прочитать это изображение.
editor-no-strokes-in-image = В изображении не найдено штрихов.
editor-no-image-selected = Изображение не выбрано.
editor-image-missing = Изображение отсутствует в хранилище.
editor-unknown-tool = Неизвестный инструмент.
editor-templates-whiteboard = Шаблоны нельзя применить к доске.
editor-unknown-deck = Колода карточек не найдена.
editor-unknown-card = Карточка не найдена.
editor-no-text-editing = Текст не редактируется.
editor-no-table-cell = Ячейка таблицы не редактируется.
editor-not-a-formula = Это не формула.
editor-pageless-hint = Чтобы писать за пределами страниц, переключитесь на макет без страниц.
editor-read-only = Эта заметка доступна только для чтения.
editor-no-open-note = Нет открытых заметок.

## Аудио

audio-recording-elsewhere = В другой заметке уже идёт запись.
audio-recording-other-tab = В другой вкладке идёт запись.
audio-mic-permission-denied = Dowze Note не может использовать микрофон. Разрешите доступ в системных настройках.
audio-no-microphone = Нет доступного микрофона. Подключите или включите микрофон.
audio-mic-in-use = Микрофон используется другим приложением.
audio-format-unsupported = Этот аудиоформат не поддерживается.
audio-could-not-start = Не удалось начать запись. Попробуйте ещё раз.
audio-mic-muted = Микрофон выключен: ничего не записывается.
audio-mic-unplugged = Микрофон отключён. Запись остановлена и сохранена.
audio-error = Ошибка записи.
audio-error-detail = Ошибка записи: { $detail }
audio-playback-failed = Не удаётся воспроизвести эту запись.
audio-stopped = Запись остановлена.
audio-input-from = Запись с устройства { $device }
audio-poor-input = Низкое качество входящего звука.
audio-no-sound = Звук не поступает.
audio-stopped-silence = Запись остановлена после 15 минут тишины.
audio-stopped-meeting-ended = Встреча закончилась, поэтому запись остановлена.
audio-stopped-note-deleted = Заметка удалена, поэтому запись остановлена.
audio-recording-deleted = Запись удалена.
audio-recovered = Прерванная запись восстановлена.
audio-cannot-delete-recording-note = Нельзя удалить заметку, пока в ней идёт запись.
audio-still-saving = Подождите: запись ещё сохраняется.
audio-recording-in-progress = Идёт запись.
audio-stop-before-update = Остановите запись перед установкой обновления.
audio-system-audio-unavailable = Звук компьютера недоступен. Разрешите доступ для Dowze Note в системных настройках.
audio-unavailable = Аудио недоступно.
audio-unknown-recording = Запись не найдена.

## Расшифровка и распознавание

transcribe-unknown-language = Неизвестный язык.
transcribe-unknown-model = Неизвестная модель расшифровки.
transcribe-no-note = Нет заметки.
transcribe-unknown-recording = Запись не найдена.
transcribe-cut-passage = Фрагмент удалён из записи
transcribe-local-unavailable-web = В веб-версии расшифровка выполняется на сервере.
transcribe-local-unavailable = Расшифровка на устройстве недоступна.
transcribe-audio-missing = Аудио записи отсутствует.
transcribe-not-recording = В этой заметке запись не идёт.
transcribe-auto-detect = Определять автоматически
recognize-no-handwriting = В выделении нет рукописного текста.
recognize-unavailable = Распознавание рукописного текста недоступно на этом устройстве.
recognize-math-disabled = Преобразование формул отключено в настройках.
recognize-nothing = Текст не распознан.
recognize-ocr-unavailable = Распознавание текста на изображениях недоступно.
graph-not-a-function = «{ $expression }» не является функцией от x.
graph-unreadable = Не удаётся прочитать это выражение.
graph-key-root = Корень { $name }
graph-key-minimum = Минимум { $name }
graph-key-maximum = Максимум { $name }
graph-key-intersection = Пересечение { $f } ∩ { $g }

## Синхронизация

sync-disabled = Синхронизация выключена
sync-connecting = Подключение…
sync-synced = Синхронизировано
sync-offline = Нет сети
sync-note-reloaded = Заметка перезагружена с сервера. Откройте её снова.
sync-change-rejected = Сервер отклонил изменение.
sync-connection-error = Не удаётся подключиться: { $detail }

## Учёба

study-due-under-minute = < 1 мин
study-unknown-extension = Неизвестный формат. Используйте файл .txt, .csv или .apkg.

## Шаблоны и инструменты

template-day = День
template-todo = Список дел
template-month = Месяц
template-cornell = Конспект Корнелла
template-timeline = Хронология
template-music = Нотный стан
template-tablature = Табулатура (6 струн)
template-engineering = Инженерная сетка
template-dot-grid = Точечная сетка
template-category-creative = Творчество
template-my-week = Моя неделя
template-my-day = Мой день
template-priorities = Приоритеты
template-deadline = Срок
template-cues = Ключевые слова и вопросы
template-summary = Итоги
template-empty = Этот шаблон пуст.
tool-selection = Выделение
tool-insert = Вставка
tool-study-tape = Лента для заучивания
tool-ruler = Линейка
tool-laser = Лазерная указка
tool-arrow = Стрелка

## Импорт и экспорт

import-pdf-unreadable = Не удаётся открыть этот PDF.
import-ntb-unreadable = Не удаётся открыть этот файл .ntb.
import-legacy-unreadable = Не удаётся открыть эту заметку iOS.
import-image-format = Неизвестный формат изображения.
import-image-format-named = «{ $name }»: неизвестный формат изображения.
import-image-unreadable-named = «{ $name }»: не удаётся прочитать изображение.
import-office-failed = Не удалось преобразовать документ Office.
import-pdf-pending = Импорт PDF скоро появится.
export-pdf-failed = Не удалось экспортировать в PDF.
export-ntb-failed = Не удалось экспортировать в .ntb.
export-render-failed = Не удалось отрисовать страницу.
export-no-image = Нет изображения для экспорта.
export-font-unreadable = Не удалось загрузить шрифт для экспорта.

## ИИ

ai-error-server-missing-title = Сервер не настроен
ai-error-server-missing-body = Чтобы пользоваться ИИ, укажите адрес сервера в разделе Настройки › Синхронизация.
ai-error-offline-title = Нет подключения
ai-error-offline-body = Проверьте подключение и попробуйте ещё раз.
ai-error-session-title = Сеанс истёк
ai-error-session-body = Войдите снова в разделе Настройки › Синхронизация.
ai-error-quota-title = Вы достигли лимита использования ИИ
ai-error-quota-resets = Ваш лимит обновится { $date }.
ai-error-quota-lifetime = Этот лимит не обновляется.
ai-error-capability-title = Эта функция не входит в ваш тариф
ai-error-capability-body = Чтобы ею пользоваться, перейдите на более высокий тариф.
ai-error-disabled-title = ИИ отключён
ai-error-disabled-body = ИИ отключён для этой учётной записи или вашей организацией.
ai-error-context-title = Недостаточно информации
ai-error-context-body = В ваших заметках недостаточно данных для ответа.
ai-error-too-short-title = Слишком коротко
ai-error-too-short-body = Для теста или карточек нужно не менее { $count } слов. Дополните заметку и попробуйте ещё раз.
ai-error-too-long-title = Очень длинная заметка
ai-error-too-long-body = Используются только первые { $count } слов.
ai-error-no-transcript-title = Нет расшифровки
ai-error-no-transcript-body = Чтобы дополнить заметки, запишите и расшифруйте аудио в этой заметке.
ai-error-note-missing-title = Заметки ещё нет на сервере
ai-error-note-missing-body = Синхронизируйте заметку и попробуйте ещё раз.
ai-error-model-title = Модель не ответила
ai-error-model-body = Попробуйте ещё раз через некоторое время.
ai-error-superseded-title = Запрос заменён
ai-error-superseded-body = Его заменил более новый запрос.
ai-error-cancelled = Отменено
ai-error-busy = Сервер сильно загружен. Попробуйте ещё раз позже.
ai-error-turn-conflict-title = Беседа изменена в другом месте
ai-error-turn-conflict-body = Беседа изменилась на другом устройстве и была перезагружена.
ai-error-interrupted-title = Ответ прерван
ai-error-interrupted-body = Соединение прервалось во время ответа.
ai-error-no-captions-title = Нет субтитров
ai-error-no-captions-body = У этого видео нет пригодных субтитров.
ai-error-youtube-off-title = Импорт из YouTube недоступен
ai-error-youtube-off-body = Сервер не настроен для импорта видео.
ai-error-convert-off-title = Преобразование недоступно
ai-error-convert-off-body = Сервер не может преобразовывать документы Office.
ai-error-too-large-title = Файл слишком большой
ai-error-stale-title = Заметка изменилась во время обработки
ai-error-stale-body = Ваши изменения сохранены. Запустите дополнение ещё раз.
ai-error-max-images = Не более четырёх изображений в одном сообщении.
ai-error-images-only-title = Только изображения
ai-error-images-only-body = Другие файлы импортируйте как заметку из библиотеки.
ai-error-image-too-large-title = Изображение слишком большое
ai-error-image-too-large-body = Не более 20 МБ на изображение.
ai-error-uploading-title = Изображения загружаются
ai-error-uploading-body = Дождитесь окончания загрузки изображений.
ai-error-nothing-to-insert-title = Нечего вставить
ai-error-nothing-to-insert-body = Сначала сгенерируйте содержимое.
ai-error-outdated-title = Требуется обновление
ai-error-outdated-body = Эта версия Dowze Note слишком старая для сервера.
ai-error-generic-title = Что-то пошло не так
ai-error-generic-body = Код: { $code }
ai-progress-summary = Составление краткого содержания…
ai-progress-key-points = Поиск ключевых моментов…
ai-progress-actions = Поиск задач…
ai-progress-quiz = Подготовка теста…
ai-progress-flashcards = Подготовка карточек…
ai-progress-blanks = Подготовка заданий с пропусками…
ai-progress-finish = Чтение ваших заметок…
ai-progress-thinking = Размышление…
ai-progress-waiting = Ожидание…
ai-progress-retry = Повторная попытка…
ai-progress-searching = Поиск по заметкам…
ai-progress-indexing = Подготовка заметок для чата…
ai-progress-youtube = Импорт видео…
ai-progress-captions = Чтение субтитров…
ai-progress-upload = Загрузка документа…
ai-progress-convert = Преобразование в PDF…
ai-progress-download = Скачивание PDF…
ai-failed = Ошибка: { $detail }
ai-approve-record = Разрешить чату начать запись?
ai-approve-open-note = Разрешить чату открыть заметку?
ai-approve-create-note-named = Разрешить чату создать заметку «{ $title }»?
ai-approve-create-note = Разрешить чату создать заметку?
ai-approve-read-note = Разрешить чату прочитать заметку?
ai-approve-open-study = Разрешить чату открыть режим учёбы?
ai-approve-tool = Разрешить чату использовать «{ $tool }»?
ai-tool-record-ok = Запись начата
ai-tool-record-denied = Запись отклонена
ai-tool-open-ok = Заметка открыта
ai-tool-open-denied = Открытие отклонено
ai-tool-create-ok = Заметка создана
ai-tool-create-denied = Создание отклонено
ai-tool-read-ok = Заметка прочитана
ai-tool-read-denied = Чтение отклонено
ai-tool-study-ok = Учёба открыта
ai-tool-ok = Действие разрешено
ai-tool-denied = Действие отклонено
ai-usage-actions = Действия ИИ
ai-usage-summaries = Краткие содержания
ai-usage-uploads = Отправленные изображения
ai-usage-youtube = Импорт из YouTube
ai-usage-flashcards = Импортированные карточки
ai-usage-transcription = Расшифровка (секунды)
ai-usage-unlimited = ИИ: без ограничений
ai-new-conversation = Новая беседа
ai-todo = Сделать
ai-youtube-invalid = Эта ссылка на YouTube недействительна.
ai-youtube-imported = Видео импортировано
ai-youtube-imported-body = «{ $title }» импортировано: заметка появится при следующей синхронизации.
ai-document-converted = Документ преобразован
ai-deck-added = { $count ->
    [one] Колода «{ $deck }» ({ $count } карточка) добавлена в заметку и появится при следующей синхронизации.
    [few] Колода «{ $deck }» ({ $count } карточки) добавлена в заметку и появится при следующей синхронизации.
    [many] Колода «{ $deck }» ({ $count } карточек) добавлена в заметку и появится при следующей синхронизации.
   *[other] Колода «{ $deck }» ({ $count } карточки) добавлена в заметку и появится при следующей синхронизации.
}
ai-connector-default-name = Приложение ИИ
ai-connector-scope-search = Поиск по вашим заметкам
ai-connector-scope-read = Чтение ваших заметок и их кратких содержаний
ai-connector-scope-transcripts = Чтение ваших расшифровок
ai-error-busy-title = Сервер занят
ai-index-ready = { $count ->
    [one] 1 заметка готова для чата
   *[other] Заметок, готовых для чата: { $count }
}
ai-notice-prefix = ИИ: { $text }
ai-usage-badge = ИИ: { $used } / { $limit }
ai-usage-other = Счётчик
ai-deck-default-name = Карточки
ai-report-reason-inaccurate = Неточный или вводящий в заблуждение
ai-report-reason-harmful = Опасный
ai-report-reason-offensive = Оскорбительный или разжигающий ненависть
ai-report-reason-sexual = Сексуальный контент
ai-report-reason-self-harm = Самоповреждение
ai-report-reason-privacy = Нарушение конфиденциальности
ai-report-reason-copyright = Авторское право
ai-report-reason-other = Другое
ai-report-unknown-reason = Неизвестная причина жалобы
ai-report-answer-missing-title = Ответ не найден
ai-report-answer-missing-body = Этот ответ ещё не сохранён на сервере.
ai-report-result-missing = Результат не найден
ai-report-sent = Спасибо: жалоба отправлена.
ai-report-already = Вы уже пожаловались на этот ответ.
ai-report-rate-title = Слишком много жалоб
ai-report-rate-body = Вы достигли дневного лимита жалоб. Попробуйте завтра.

## Календарь

calendar-new-course = Новый курс
calendar-meeting = Встреча
calendar-event = Событие
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Задачи от { $date }
calendar-recurrence-daily = каждый день
calendar-recurrence-weekdays = по будням
calendar-recurrence-weekends = по выходным
calendar-recurrence-every-two-weeks = раз в две недели
calendar-recurrence-weekly = каждую неделю
calendar-recurrence-monthly = каждый месяц
calendar-recurrence-yearly = каждый год
calendar-recurrence-frequent = несколько раз в день
calendar-recurrence-recurring = повторяется
calendar-happening-now = Сейчас
calendar-starting-soon = Скоро
calendar-no-more-today = На сегодня больше ничего
calendar-coming-up = Предстоящие
calendar-start-note = Начать заметку
calendar-start-note-for = Начать заметку для «{ $title }»
calendar-open-note = Открыть заметку
calendar-record = Записать
calendar-join = Присоединиться к встрече
calendar-join-prompt = Присоединиться и к встрече?
calendar-reminder-title = Начинается «{ $title }»
calendar-reminder-title-untitled = Начинается звонок
calendar-reminder-subtitle = Запишите его в новую заметку.
calendar-reminder-mute-cant-record = Я не могу записывать
calendar-reminder-mute-no-notes = Мне не нужны заметки
calendar-recording-consent = Начиная запись, вы подтверждаете, что предупредили участников.
calendar-connect-title = Подключить календарь
calendar-connecting = Подключение…
calendar-finish-in-browser = Завершите подключение в браузере и вернитесь сюда.
calendar-connected-as = Подключено к { $service } как { $email }
calendar-link-connected-to = Подключено к { $host }
calendar-sync-complete = Календарь синхронизирован.
calendar-sync-failed = Не удалось синхронизировать календарь.
calendar-disconnect-failed = Не удалось отключиться. Попробуйте ещё раз.
calendar-connect-failed = Не удалось начать подключение. Попробуйте ещё раз.
calendar-microsoft-revoke-hint = Чтобы полностью отозвать доступ, откройте настройки учётной записи Microsoft.
calendar-link-invalid = Эта ссылка недействительна.
calendar-link-not-calendar = Эта ссылка открывает веб-страницу. Вставьте ссылку, которая заканчивается на .ics.
calendar-link-failed = Не удалось загрузить календарь. Попробуйте ещё раз.
calendar-link-too-large = Этот календарь слишком большой.
calendar-state-not-connected = Подключите календарь, чтобы получать заметку для каждого занятия или встречи.
calendar-state-no-calendar = Нет календаря? Добавьте события вручную.
calendar-state-loading = Загрузка событий…
calendar-state-no-events = В этом календаре нет событий.
calendar-state-no-access = Dowze Note не видит ваш календарь. Подключите его снова и разрешите доступ к календарю.
calendar-state-reconnect = Подключите календарь снова, чтобы видеть события.
calendar-state-load-failed = Не удалось загрузить календарь. Попробуйте ещё раз.
calendar-form-missing-name = Укажите название события.
calendar-form-missing-time = Выберите время.
calendar-form-missing-date = Выберите дату или дни повтора.
calendar-error-server-required = Войдите, чтобы пользоваться этой функцией.
calendar-error-unknown-event = Событие не найдено.
calendar-error-unknown-course = Курс не найден.
calendar-error-empty-name = Название не может быть пустым.
calendar-error-past-date = Эта дата уже прошла.
calendar-error-folder-not-created = Не удалось создать папку.
calendar-error-no-card = Нет показанных напоминаний.
calendar-error-no-file = Файл не выбран.
calendar-error-no-retry = Повторить попытку невозможно.
calendar-error-no-review = Нечего проверять.
calendar-error-nothing-to-add = Нечего добавить.
calendar-error-adding = Добавление…
calendar-error-folder-deleted = Папка удалена.
syllabus-analyzing-title = Чтение учебной программы…
syllabus-analyzing-body = Поиск занятий, экзаменов и сроков.
syllabus-not-syllabus-title = Это не похоже на учебную программу
syllabus-not-syllabus-body = Попробуйте документ с расписанием занятий, экзаменами или сроками.
syllabus-invalid-pdf-title = Не удаётся прочитать файл
syllabus-invalid-pdf-body = Этот файл не открывается как PDF. Экспортируйте его снова или выберите другой.
syllabus-too-large-title = Файл слишком большой
syllabus-too-large-body = Размер учебной программы — не более { $limit }.
syllabus-rate-limited-title = Достигнут часовой лимит
syllabus-rate-limited-body = Вы импортировали много учебных программ за короткое время.
syllabus-retry-at = Повторите попытку после { $time }.
syllabus-unavailable-title = Недоступно
syllabus-unavailable-body = Импорт учебных программ недоступен для этой учётной записи.
syllabus-busy-title = Серверы загружены
syllabus-busy-body = Сейчас обрабатывается много учебных программ. Попробуйте ещё раз позже.
syllabus-network-blocked = Возможно, ваша сеть блокирует импорт. Попробуйте другую сеть.
syllabus-generic-error = Что-то пошло не так. Попробуйте ещё раз.
syllabus-import-anyway = Импортировать документ как заметку
syllabus-report = Сообщить о проблеме
syllabus-banner-review = Проверьте курс и даты: они будут добавлены в ваш календарь.
syllabus-banner-all-past = Всё уже прошло: ничего не будет добавлено.
syllabus-banner-no-dates = Проверьте название курса.
syllabus-no-classes = Занятия не найдены.
syllabus-classes-all-past = Эти занятия уже закончились.
syllabus-no-dates = Нет предстоящих дат.
syllabus-dates-all-past = Все даты уже прошли.
syllabus-end-before-start = Время окончания должно быть позже времени начала.
syllabus-fill-required = Чтобы сохранить, заполните обязательные поля.
syllabus-add-course = Добавить курс

## Тарифы и покупки

billing-current-plan = Текущий тариф
billing-renews-on = Автоматически продлевается { $date }
billing-expires-on = Истекает { $date }
billing-ends-on = Заканчивается { $date }
billing-trial-ends = { $count ->
    [one] Пробный период: остался { $count } день
    [few] Пробный период: осталось { $count } дня
    [many] Пробный период: осталось { $count } дней
   *[other] Пробный период: осталось { $count } дня
}
billing-trial-ends-today = Ваш пробный период заканчивается сегодня.
billing-payment-issue = Платёж не прошёл. Обновите способ оплаты до { $date }.
billing-manage = Управлять подпиской
billing-managed-by-apple = Этой подпиской управляет Apple — в настройках вашей учётной записи Apple.
billing-managed-by-google = Эта подписка управляется в Google Play.
billing-contact-admin = Обратитесь к администратору вашей организации.
billing-note-limit = Лимит заметок
billing-note-count = Заметки: { $used } / { $limit }
billing-note-limit-reached = Вы достигли лимита заметок для вашего тарифа.
billing-ai-usage = Использование ИИ
billing-ai-usage-percent = Использовано { $percent } %
billing-ai-resets-on = Обновится { $date }
billing-ai-never-resets = Не обновляется
billing-upgrade = Повысить тариф
billing-restore = Восстановить покупки
billing-start-trial = Попробовать бесплатно
billing-subscribed-title = Добро пожаловать в { $plan }
billing-activating = Активация подписки…
billing-pending = Покупка ожидает одобрения.
billing-org-inactive-title = Подписка вашей организации неактивна
billing-org-inactive-owner = Чтобы продолжить, обновите платёжные данные.
billing-org-inactive-member = Обратитесь к владельцу организации.
billing-org-inactive-notes = Вы по-прежнему можете просматривать свои заметки.
paywall-note-limit-title = Достигнут лимит заметок
paywall-note-limit-body = { $allowed ->
    [0] Чтобы создавать больше заметок, перейдите на более высокий тариф.
    [one] Вы можете создать ещё { $allowed } заметку. Повысьте тариф, чтобы снять ограничение.
    [few] Вы можете создать ещё { $allowed } заметки. Повысьте тариф, чтобы снять ограничение.
    [many] Вы можете создать ещё { $allowed } заметок. Повысьте тариф, чтобы снять ограничение.
   *[other] Вы можете создать ещё { $allowed } заметки. Повысьте тариф, чтобы снять ограничение.
}
paywall-recover-blocked = Эти заметки нельзя восстановить, пока достигнут лимит.
paywall-capability-title = Доступно на более высоких тарифах
paywall-quota-monthly = Вы израсходовали лимит этого месяца. Он обновится { $date }.
paywall-quota-lifetime = Вы израсходовали свой лимит, и он не обновляется.
paywall-history-locked = { $days ->
    [one] Ваш тариф включает историю за { $days } день.
    [few] Ваш тариф включает историю за { $days } дня.
    [many] Ваш тариф включает историю за { $days } дней.
   *[other] Ваш тариф включает историю за { $days } дня.
}
paywall-flashcard-limit = { $remaining ->
    [one] Вы можете импортировать ещё { $remaining } карточку.
    [few] Вы можете импортировать ещё { $remaining } карточки.
    [many] Вы можете импортировать ещё { $remaining } карточек.
   *[other] Вы можете импортировать ещё { $remaining } карточки.
}
purchase-error-cancelled = Покупка отменена.
purchase-error-not-allowed = Покупки отключены на этом устройстве.
purchase-error-unavailable = Этот продукт недоступен.
purchase-error-other-account = Эта покупка принадлежит другой учётной записи Dowze Note.
purchase-error-invalid = Не удалось проверить покупку.
purchase-error-store = Магазин приложений не отвечает.
purchase-error-network = Для покупки нужно подключение к интернету.
purchase-error-session-expired = Сеанс оплаты истёк. Начните заново.
purchase-error-no-subscription = Нет подписки для управления.

## Инструменты, фигуры и шаблоны (подписи)

tool-pen = Ручка
tool-pencil = Карандаш
tool-highlighter = Маркер
tool-calligraphy = Каллиграфическое перо
tool-eraser = Ластик
tool-shapes = Фигуры
tool-text = Текст
tool-hand = Перемещение
tool-zoom = Лупа
tool-comment = Комментарий
tool-record = Запись
shape-line = Линия
shape-rectangle = Прямоугольник
shape-ellipse = Эллипс
shape-triangle = Треугольник
shape-star = Звезда
shape-diamond = Ромб
shape-polygon = Многоугольник
template-week = Неделя
template-hexagons = Шестиугольники
template-storyboard = Раскадровка
template-category-organization = Планирование
template-category-study = Учёба
template-category-music = Музыка
template-category-grids = Сетки

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Сеанс истёк
sync-update-required = Требуется обновление
sync-asset-rejected = Сервер отклонил вложение.
sync-asset-retry = Вложение пришло не полностью; повторная попытка.
sync-request-failed = Запрос синхронизации не выполнен (статус { $status }).
sync-log-unreadable = Не удаётся прочитать журнал синхронизации.
editor-sample-outside-stroke = Эта точка не относится к текущему штриху.
recognize-language-unsupported = Язык { $language } не поддерживается.
recognize-math-blocks-unavailable = Математические блоки недоступны в этой версии.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Бесплатный
plan-name-notes = Заметки
plan-name-study = Учёба
plan-name-study-max = Учёба Max
plan-name-team = Команда
plan-name-team-max = Команда Max
plan-name-school = Школа
plan-name-perpetual = Разовая покупка
plan-name-unlimited = Собственный сервер
recognize-model-too-long = { $file }: ответ длиннее ожидаемого
recognize-model-incomplete = { $file }: загрузка не завершена ({ $have } / { $size } байт)
recognize-model-checksum = Контрольная сумма не совпадает: { $file }
