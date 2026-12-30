# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Russian).

## Общее
common-ok = ОК
common-cancel = Отменить
common-close = Закрыть
common-later = Позже
settings-title = Настройки

## Вход
auth-title = Вход
auth-intro = Войдите, чтобы синхронизировать заметки и пользоваться Learn, чатом и календарём.
auth-server = Сервер Dowze Note
auth-server-missing = Сначала укажите адрес сервера Dowze Note.
auth-email = Адрес электронной почты
auth-send-link = Прислать ссылку для входа на почту
auth-link-sent = Ссылка отправлена на { $email }: откройте её на этом устройстве.
auth-apple = Продолжить с Apple
auth-or = или
auth-signing-in = Вход…
auth-signed-in = Вы вошли как { $email }.
auth-invalid-email = Недопустимый адрес электронной почты.
auth-offline = Не удаётся связаться с сервером. Проверьте подключение и адрес сервера.
auth-sso-required = Ваша организация требует собственный способ входа (SSO).
auth-link-expired = Срок действия ссылки истёк, или она уже использована. Запросите новую.
auth-not-supported = Этот сервер пока не поддерживает такой способ входа.
auth-too-many = Слишком много попыток. Повторите через несколько минут.
auth-failed = Не удалось войти.
auth-apple-failed = Вход с Apple не завершён.
auth-session-expired = Сеанс истёк: войдите снова.

## Учётная запись (настройки)
account-header = Учётная запись
account-signed-in-as = Выполнен вход: { $email }
account-signed-out = Вход не выполнен
account-sign-in = Войти…
account-sign-out = Выйти
account-sign-out-title = Выйти?
account-sign-out-message = Ваши заметки останутся на этом устройстве; синхронизация остановится до следующего входа.
account-delete = Удалить учётную запись…
account-delete-title = Удалить учётную запись?
account-delete-message = Ваша учётная запись и все ваши данные на сервере (заметки, записи, связанная подписка) будут безвозвратно удалены через { $days ->
    [one] { $days } день
    [few] { $days } дня
    [many] { $days } дней
   *[other] { $days } дня
}. Будет выполнен выход на всех ваших устройствах. До этого момента просто войдите снова, чтобы отменить удаление. Подписка App Store отменяется в настройках подписок Apple.
account-delete-confirm = Удалить
account-delete-scheduled = Удаление запланировано на { $date }.
account-delete-cancel-hint = Войдите снова до этой даты, чтобы отменить удаление.
account-delete-cancel = Отменить удаление (войти)…
account-delete-failed = Не удалось запросить удаление: { $reason }
account-subscriptions = Управлять подпиской App Store

## Согласие на ИИ
consent-title-learn = Learn использует ИИ
consent-title-chat = Чат использует ИИ
consent-title-syllabus = Анализ учебной программы использует ИИ
consent-body = Для ответа нужное содержимое (текст заметок, расшифровки, ваш вопрос, документ с учебной программой) отправляется на наш сервер, а затем в Anthropic, где обрабатывается для подготовки ответа. Anthropic не использует его для обучения своих моделей. Вы можете отозвать это согласие в любой момент в разделе Настройки › Учётная запись.
consent-body-minor = В вашей учётной записи ИИ по умолчанию выключен. Если вы его включите, нужное содержимое будет отправляться в Anthropic для обработки.
consent-accept = Я согласен
consent-enable = Включить ИИ
consent-decline = Не использовать ИИ
consent-blocked-minor = Функции ИИ недоступны для вашей возрастной группы.
consent-blocked-org = Ваше учебное заведение отключило функции ИИ.
consent-settings = Функции ИИ (Learn, чат, учебная программа)
consent-on = Согласие дано { $date }
consent-off = Нет согласия
consent-withdraw = Отозвать согласие
consent-withdrawn = Согласие отозвано: содержимое больше не отправляется в ИИ.
consent-grant = Дать согласие…

## Жалоба на ответ ИИ
report-button = Пожаловаться на ответ
report-title = Почему вы жалуетесь на этот ответ?
report-reason-inaccurate = Неточный или вводящий в заблуждение
report-reason-harmful = Вредный
report-reason-offensive = Оскорбительный
report-reason-sexual = Сексуальный контент
report-reason-self-harm = Самоповреждение или суицид
report-reason-privacy = Нарушение конфиденциальности
report-reason-copyright = Нарушение авторских прав
report-reason-other = Другое
report-comment = Подробности (необязательно)
report-send = Отправить
report-thanks = Спасибо: жалоба отправлена.
report-queued = Жалоба сохранена: она будет отправлена при первой возможности.

## Редактор и библиотека
editor-assets-loading = { $count ->
    [one] Загружается { $count } элемент…
    [few] Загружается { $count } элемента…
    [many] Загружается { $count } элементов…
   *[other] Загружается { $count } элемента…
}
library-duplicate-remote = Копия появится после синхронизации.
transcribe-disk-full = Недостаточно места: нужно { $needed } МБ, доступно { $free } МБ.
billing-restore-none = Нет покупок для восстановления.
billing-restore-failed = Не удалось восстановить покупки: { $reason }

## Интерфейс оболочки (перенесённые строки, ключи ios-<экран>-…)
ios-app-defaut = По умолчанию
ios-app-import-impossible = Не удалось импортировать
ios-app-ouvrir-note = Открыть заметку
ios-app-presentation = Презентация
ios-audio-aucun-enregistrement-cette-note = В этой заметке нет записей.
ios-audio-avancer-10-secondes = Вперёд на 10 секунд
ios-audio-exporter-wav = Экспорт (WAV)…
ios-audio-lire = Воспроизвести
ios-audio-masquer-encre-venir = Скрыть будущие штрихи
ios-audio-montrer-encre-venir = Показать будущие штрихи
ios-audio-passer-decompte = Пропустить обратный отсчёт
ios-audio-pause = Пауза
ios-audio-reculer-10-secondes = Назад на 10 секунд
ios-audio-renommer-enregistrement = Переименовать запись
ios-audio-reprendre = Продолжить
ios-audio-transcriptions = Расшифровки…
ios-audio-vitesse = Скорость
ios-audio-vitesse-lecture = Скорость воспроизведения
ios-billing-abonnement = Подписка
ios-billing-abonnement-gere-par-votre-organisation = Подпиской управляет ваша организация: обратитесь к администратору.
ios-billing-abonnement-indisponible = Подписка недоступна.
ios-billing-abonnement-votre-organisation-n-est = Подписка вашей организации больше не активна.
ios-billing-achat-attente-autorisation = Покупка ожидает одобрения.
ios-billing-activation-abonnement = Активация подписки…
ios-billing-actualiser = Обновить
ios-billing-code-offre = Код предложения
ios-billing-gere-par-apple = Управляется Apple
ios-billing-gerer-abonnement = Управлять подпиской
ios-billing-ne-se-reinitialise-jamais = , не обновляется
ios-billing-offres = Тарифы
ios-billing-ouverture-app-store = Открытие App Store…
ios-billing-plus-tard = Позже
ios-billing-restaurer-achats = Восстановить покупки
ios-billing-utiliser-code = Активировать код
ios-billing-valider = Активировать
ios-billing-verification-achat = Проверка покупки…
ios-billing-vie = бессрочно
ios-billing-voir-offres = Посмотреть тарифы
ios-calendar-acces-calendrier-expire-reconnectez = Доступ к календарю истёк: подключите его снова.
ios-calendar-ajout-cours = Добавление курса…
ios-calendar-ajouter-cours = Добавить курс
ios-calendar-ajouter-url-calendrier = Добавить URL календаря…
ios-calendar-analyse-syllabus-echoue = Не удалось проанализировать учебную программу.
ios-calendar-aucun-evenement-venir = Нет предстоящих событий.
ios-calendar-calendrier = Календарь
ios-calendar-calendrier-indisponible = Календарь недоступен.
ios-calendar-chargement-evenements = Загрузка событий…
ios-calendar-compte-connecte-ne-donne-pas = Подключённая учётная запись не даёт доступа к своему календарю: подключите её снова и отметьте пункт «Календарь».
ios-calendar-comptes = Учётные записи
ios-calendar-connecte = Подключено
ios-calendar-connecter-google-agenda = Подключить Google Календарь
ios-calendar-connecter-outlook-microsoft = Подключить Outlook (Microsoft)
ios-calendar-cours = Курсы
ios-calendar-cours-2 = Сейчас идёт
ios-calendar-deconnecter = Отключить
ios-calendar-deconnecter-ce-calendrier = Отключить этот календарь?
ios-calendar-evenements-ce-compte-ne-seront = События этой учётной записи больше не будут отображаться.
ios-calendar-fermer = Закрыть
ios-calendar-flux-ics-webcal = Канал ICS или webcal
ios-calendar-ignorer = Скрыть
ios-calendar-importer-syllabus = Импортировать учебную программу…
ios-calendar-impossible-charger-evenements = Не удалось загрузить события.
ios-calendar-jour-precedent = Предыдущий день
ios-calendar-jour-suivant = Следующий день
ios-calendar-nom-cours = Название курса
ios-calendar-nom-cours-toucher-modifier = Название курса (коснитесь, чтобы изменить)
ios-calendar-ouvre-note-lance-enregistrement = Открывает заметку и начинает запись
ios-calendar-pdf-plan-cours = PDF с планом курса
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Не забудьте предупредить участников перед записью.
ios-calendar-reconnecter = Нужно подключить снова
ios-calendar-rejoindre-reunion = Присоединиться к встрече
ios-calendar-sans-acces-agenda = Нет доступа к календарю
ios-calendar-synchronisation = Синхронизация…
ios-calendar-synchroniser = Синхронизировать
ios-calendar-termine = Завершено
ios-calendar-toucher-retirer = Коснитесь, чтобы убрать
ios-calendar-toute-journee = Весь день
ios-calendar-url-calendrier = URL календаря
ios-canvas-aucun-format-surface = нет формата поверхности
ios-canvas-ecrivez-avec-apple-pencil-pincez = Пишите с помощью Apple Pencil. Сведите пальцы для масштабирования.
ios-canvas-page-note = Страница заметки
ios-canvas-surface-non-prise-charge = поверхность не поддерживается
ios-common-ajouter = Добавить
ios-common-ajouter-page = Добавить страницу
ios-common-annuler = Отменить
ios-common-application-non-prete = приложение не готово
ios-common-arreter-enregistrement = Остановить запись
ios-common-bibliotheque = Библиотека
ios-common-calendrier = Календарь…
ios-common-desactive = Выкл.
ios-common-dupliquer = Дублировать
ios-common-ecriture = Письмо
ios-common-enregistrer = Записать
ios-common-export-impossible = Не удалось экспортировать
ios-common-image = Изображение
ios-common-inserer = Вставить
ios-common-langue = Язык
ios-common-legal-us = US Legal
ios-common-lettre-us = US Letter
ios-common-ligne = В линейку
ios-common-modeles = Шаблоны
ios-common-note-fermee = заметка закрыта
ios-common-note-sans-titre = Заметка без названия
ios-common-ok = ОК
ios-common-ouvrir-nouvelle-fenetre = Открыть в новом окне
ios-common-palette = Палитра
ios-common-papier = Бумага
ios-common-pointille = В точку
ios-common-quadrille = В клетку
ios-common-reessayer = Повторить
ios-common-reglages = Настройки
ios-common-renommer = Переименовать
ios-common-renommer-2 = Переименовать…
ios-common-retirer = Убрать
ios-common-supprimer = Удалить
ios-common-transcriptions = Расшифровки
ios-common-uni = Чистый лист
ios-editor-arreter-presentation = Остановить показ
ios-editor-aucun-ecran-externe = Нет внешнего дисплея
ios-editor-audio-note = Аудио заметки…
ios-editor-autocollants = Стикеры…
ios-editor-autorisez-encre-utiliser-micro-reglages = Разрешите Dowze Note использовать микрофон в разделе Настройки › Конфиденциальность.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Подключите дисплей или выберите «Повтор экрана» на телевизор с AirPlay, затем повторите попытку.
ios-editor-cartes-etude = Карточки для учёбы…
ios-editor-changer-note = Сменить заметку…
ios-editor-conversion-impossible = Не удалось преобразовать
ios-editor-disposition = Макет
ios-editor-enregistrement-impossible = Запись невозможна
ios-editor-enregistrer-fichiers = Сохранить в Файлы
ios-editor-formule = Формула
ios-editor-gestionnaire-pages = Управление страницами
ios-editor-graphique = График…
ios-editor-image-depuis-fichiers = Изображение из Файлов…
ios-editor-image-encre-depuis-fichiers = Изображение → штрихи из Файлов…
ios-editor-learn-chat = Learn и чат…
ios-editor-micro-non-autorise = Нет доступа к микрофону
ios-editor-mode-concentration = Режим фокусировки
ios-editor-modele = Шаблон…
ios-editor-modeles-page = Шаблоны страниц…
ios-editor-ntb-fichiers = .ntb в Файлы…
ios-editor-options-note = Параметры заметки
ios-editor-page-vierge = Пустая страница
ios-editor-papier-format = Бумага и размер…
ios-editor-partager-exporter = Поделиться и экспортировать
ios-editor-pdf-fichiers = PDF в Файлы…
ios-editor-photo = Фото…
ios-editor-photo-encre = Фото → штрихи…
ios-editor-photos-pages = Фото как страницы…
ios-editor-presenter-ecran-externe = Показать на внешнем дисплее
ios-editor-quitter-mode-concentration = Выйти из режима фокусировки
ios-editor-rechercher-note = Найти в заметке…
ios-editor-retablir = Повторить
ios-editor-tableau = Таблица
ios-editor-zone-texte = Текстовое поле
ios-features-aucun-autocollant-selectionnez-encre-puis = Нет стикеров. Выделите штрихи, затем выберите «Сохранить как стикер».
ios-features-autocollant = Стикер
ios-features-autocollants = Стикеры
ios-features-modele = Шаблон
ios-features-nouvel-autocollant = Новый стикер
ios-features-nouvelle-page = Новая страница
ios-features-recherche = Поиск
ios-features-rechercher = Найти
ios-features-rechercher-note = Найти в заметке
ios-files-creation-impossible = не удалось создать
ios-files-identifiant-invalide = недопустимый идентификатор
ios-files-note-introuvable = заметка не найдена
ios-files-notes-note-ne-sont-pas = Файлы .note пока нельзя импортировать на iPad (функция старых заметок).
ios-files-url-sans-chemin = URL без пути
ios-graph-active = Вкл.
ios-graph-ajouter-fonction = Добавить функцию
ios-graph-axes = Оси
ios-graph-bornes-x = Диапазон x
ios-graph-bornes-y = Диапазон y
ios-graph-convertir-aussi-formules = Преобразовывать и формулы
ios-graph-courbes-seules = Только кривые
ios-graph-ecriture-manuscrite = Рукописный текст
ios-graph-exemples-x-2-sin-x = Примеры: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Функция
ios-graph-fonctions = Функции
ios-graph-graduations = Деления кратные π
ios-graph-graphique = График
ios-graph-indexer-ecriture-recherche = Индексировать рукописный текст для поиска
ios-graph-langue-ecriture = Язык рукописного текста
ios-graph-modifier-graphique = Изменить график
ios-graph-nouvelle-fonction = Новая функция
ios-graph-placer = Разместить
ios-graph-points-remarquables = Особые точки
ios-graph-quadrillage = Сетка
ios-graph-reconnaissance-indisponible-cet-appareil = Распознавание недоступно на этом устройстве.
ios-graph-reconnaissance-utilise-apple-vision-appareil = Распознавание выполняется на устройстве с помощью Apple Vision. Индексация идёт в режиме простоя, по одной странице.
ios-keys-affichage = Вид
ios-learn-actions-mener = Задачи
ios-learn-ajoute-note = , добавлена в заметку
ios-learn-annule = Отменено
ios-learn-arreter = Остановить
ios-learn-autoriser = Разрешить
ios-learn-commencer-quiz = Начать тест
ios-learn-completer-mes-notes = Дополнить мои заметки
ios-learn-conversations-precedentes = Предыдущие беседы
ios-learn-discuter-cette-note = Обсудить эту заметку
ios-learn-discuter-toutes-mes-notes = Обсудить все мои заметки
ios-learn-ecrire-message = Написать сообщение…
ios-learn-envoyer = Отправить
ios-learn-etudier-cette-note = Изучить эту заметку
ios-learn-explique-moi = Объясни
ios-learn-fermer-quiz = Закрыть тест
ios-learn-fiches = Карточки
ios-learn-learn-chat-utilisent-serveur-encre = Learn и чат работают через сервер Dowze Note: войдите в разделе Настройки › Учётная запись.
ios-learn-message = Сообщение
ios-learn-nouvelle-conversation = Новая беседа
ios-learn-passer = Пропустить
ios-learn-points-cles = Ключевые моменты
ios-learn-pret = Готово
ios-learn-question-precedente = Предыдущий вопрос
ios-learn-question-suivante = Следующий вопрос
ios-learn-quota-ia-atteint-cette-periode = Лимит ИИ на этот период исчерпан.
ios-learn-recommencer = Начать заново
ios-learn-refuser = Отклонить
ios-learn-synthese = Краткое содержание
ios-learn-textes-trous = Заполните пропуски
ios-learn-vous = Вы
ios-library-ajouter-aux-favorites = Добавить в избранное
ios-library-cette-action-est-irreversible = Это действие нельзя отменить.
ios-library-corbeille = Корзина
ios-library-date-creation = Дата создания
ios-library-date-modification = Дата изменения
ios-library-deplacer-vers = Переместить в
ios-library-deplier = Развернуть
ios-library-discuter-mes-notes = Обсудить мои заметки…
ios-library-dossiers = Папки
ios-library-favorite = В избранном
ios-library-favorites = Избранное
ios-library-grille = Сетка
ios-library-importer = Импортировать…
ios-library-impossible-ouvrir-note = Не удалось открыть заметку
ios-library-liste = Список
ios-library-mettre-corbeille = Переместить в корзину
ios-library-non-classees = Без папки
ios-library-notes-seront-supprimees-definitivement = Заметки будут удалены безвозвратно.
ios-library-nouveau-dossier = Новая папка
ios-library-nouveau-separateur = Новый разделитель
ios-library-nouveau-sujet = Новый предмет
ios-library-nouveau-sujet-separateur = Новый предмет или разделитель
ios-library-nouvelle-note = Новая заметка
ios-library-ouvrir = Открыть
ios-library-partager-ntb = Поделиться как .ntb…
ios-library-partager-pdf = Поделиться как PDF…
ios-library-presentation-tri = Вид и сортировка
ios-library-recentes = Недавние
ios-library-rechercher-notes = Поиск заметок
ios-library-recuperer = Восстановить
ios-library-renommer-dossier = Переименовать папку
ios-library-renommer-note = Переименовать заметку
ios-library-replier = Свернуть
ios-library-retirer-favorites = Убрать из избранного
ios-library-sujets = Предметы
ios-library-supprimees-recemment = Недавно удалённые
ios-library-supprimer = Удалить…
ios-library-supprimer-definitivement = Удалить безвозвратно?
ios-library-supprimer-definitivement-2 = Удалить безвозвратно…
ios-library-supprimer-dossier = Удалить папку?
ios-library-titre = Название
ios-library-touchez-deux-fois-ouvrir-actions = Коснитесь дважды, чтобы открыть. Действия — в роторе.
ios-library-trier-par = Сортировать по
ios-library-vider = Очистить
ios-library-vider-corbeille = Очистить корзину?
ios-library-vider-corbeille-2 = Очистить корзину…
ios-pages-pages = Страницы
ios-pages-pivoter-droite = Повернуть вправо
ios-pages-pivoter-gauche = Повернуть влево
ios-pages-signet = , в закладках
ios-pages-signet-2 = Закладка
ios-pages-supprimer-page = Удалить страницу
ios-pages-touchez-deux-fois-y-aller = Коснитесь дважды, чтобы перейти.
ios-paper-cette-page = Эта страница
ios-paper-toutes-pages = Все страницы
ios-photos-aucun-trait-insere = Штрихи не вставлены.
ios-photos-aucun-trait-reconnu-image = В изображении не найдено штрихов.
ios-photos-image-illisible = нечитаемое изображение
ios-photos-photos-indisponibles = Фото недоступны
ios-photos-selecteur-photos-n-est-pas = Выбор фото недоступен на этом устройстве.
ios-services-achats-desactives-cet-appareil = Покупки отключены на этом устройстве.
ios-services-calendrier-synchronise = Календарь синхронизирован.
ios-services-connexion-calendrier-impossible = Не удалось подключить календарь.
ios-services-deconnexion-impossible = Не удалось отключиться.
ios-services-lien-calendrier-illisible = Нечитаемая ссылка на календарь.
ios-services-produit-indisponible-app-store = Продукт недоступен в App Store.
ios-services-rejoindre = Присоединиться
ios-services-retirez-aussi-acces-encre-votre = Также отзовите доступ Dowze Note в своей учётной записи Microsoft.
ios-services-synchronisation-calendrier-echoue = Не удалось синхронизировать календарь.
ios-settings-abonnement = Подписка…
ios-settings-apercu-pointe-survol = Предпросмотр кончика при наведении
ios-settings-apparence = Оформление
ios-settings-clair = Светлое
ios-settings-comme-reglages-systeme = Как в системных настройках
ios-settings-dessiner-doigt = Рисовать пальцем
ios-settings-double-tap = Двойное касание
ios-settings-exporter-bibliotheque = Экспортировать библиотеку…
ios-settings-format = Размер
ios-settings-formes-parfaites-tracer-puis-maintenir = Идеальные фигуры (нарисуйте и удерживайте)
ios-settings-gestes = Жесты
ios-settings-gomme-temporaire = Временный ластик
ios-settings-importer-notes-pdf-images-cartes = Импорт (заметки, PDF, изображения, карточки, архив)…
ios-settings-nouvelles-notes = Новые заметки
ios-settings-outil-actuel-gomme = Текущий инструмент ↔ ластик
ios-settings-outil-actuel-precedent = Текущий инструмент ↔ предыдущий
ios-settings-outil-precedent = Предыдущий инструмент
ios-settings-outil-precedent-temporaire = Временно предыдущий инструмент
ios-settings-palette-couleurs = Цветовая палитра
ios-settings-prediction-trait = Предсказание штриха
ios-settings-pression-breve-pencil-pro = Сжатие (Pencil Pro)
ios-settings-pression-maintenue = Сжатие с удержанием
ios-settings-propos = О программе
ios-settings-reconnaissance-ecriture = Распознавание рукописного текста…
ios-settings-scribble-zones-texte = Scribble в текстовых полях
ios-settings-sombre = Тёмное
ios-settings-style-outil = Стиль инструмента
ios-settings-synchronisation = Синхронизация
ios-settings-synchroniser-maintenant = Синхронизировать сейчас
ios-settings-systeme = Системное
ios-settings-theme = Тема
ios-settings-toucher-deux-doigts-annuler = Касание двумя пальцами для отмены
ios-settings-toucher-trois-doigts-retablir = Касание тремя пальцами для повтора
ios-share-export = Экспорт
ios-share-image-non-inseree = Изображение не вставлено
ios-share-import-cartes = Импорт карточек
ios-share-import-incomplet = Импорт не завершён
ios-share-lecture-impossible = Не удаётся прочитать файл
ios-share-rien-exporter = Нечего экспортировать.
ios-study-afficher-reponse = Показать ответ
ios-study-ajouter-carte = Добавить карточку…
ios-study-aucun-paquet-cette-note = В этой заметке нет колод.
ios-study-cartes-etude = Карточки для учёбы
ios-study-creer = Создать
ios-study-exporter-csv = Экспортировать в CSV…
ios-study-importer-cartes = Импортировать карточки…
ios-study-nouveau-paquet = Новая колода
ios-study-nouveau-paquet-2 = Новая колода…
ios-study-recto = Лицевая сторона
ios-study-renommer-paquet = Переименовать колоду
ios-study-reviser = Повторить
ios-study-revision = Повторение
ios-study-seance-terminee = Сеанс завершён.
ios-study-suivant = Далее
ios-study-supprimer-paquet = Удалить колоду
ios-study-terminer = Готово
ios-study-toutes-cartes-jour-sont-revues = Все карточки на сегодня повторены.
ios-study-txt-csv-apkg-3-000 = TXT, CSV или .apkg (до 3000 карточек)
ios-study-verso = Оборотная сторона
ios-switcher-aucune-note = Нет заметок.
ios-switcher-changer-note = Сменить заметку
ios-switcher-rechercher-note = Найти заметку
ios-toolbox-bas = Снизу
ios-toolbox-boite-outils = Панель инструментов
ios-toolbox-droite = Справа
ios-toolbox-gauche = Слева
ios-toolbox-haut = Сверху
ios-toolbox-position-boite-outils = Положение панели инструментов
ios-tools-autre-couleur = Другой цвет
ios-tools-autre-couleur-2 = Другой цвет…
ios-tools-couleur = Цвет
ios-tools-epaisseur = Толщина
ios-tools-fixe = Фиксированная
ios-tools-forme = Фигура
ios-tools-formes = Фигуры
ios-tools-gomme = Ластик
ios-tools-lasso-libre = Произвольное лассо
ios-tools-mode = Режим
ios-tools-partielle = Частично
ios-tools-plume = Перо
ios-tools-points = Точки
ios-tools-rectangle = Прямоугольник
ios-tools-selection = Выделение
ios-tools-stabilisation = Стабилизация
ios-tools-taille = Размер
ios-tools-texte = Текст
ios-tools-tirets = Пунктир
ios-tools-touchez-page-creer-zone-texte = Коснитесь страницы, чтобы создать текстовое поле, или пишите в нём с помощью Pencil (Scribble).
ios-tools-trait = Штрих
ios-tools-trait-entier = Весь штрих
ios-transcript-actives-pendant-enregistrements = Включены во время записи
ios-transcript-aucun-enregistrement-transcrire = Нет записей для расшифровки.
ios-transcript-desactives = Выкл.
ios-transcript-detection-automatique = Автоопределение
ios-transcript-direct = В реальном времени
ios-transcript-ecoute = Слушаю…
ios-transcript-interrompre = Приостановить
ios-transcript-langue-parlee = Язык речи
ios-transcript-modeles-sont-telecharges-fois-puis = Модели скачиваются один раз, затем расшифровка выполняется на устройстве.
ios-transcript-moteur-local-indisponible-transcription-passe = Локальный движок недоступен: расшифровка выполняется на сервере.
ios-transcript-sous-titres-direct = Субтитры в реальном времени
ios-transcript-telecharger = Скачать
ios-transcript-transcription-direct-interrompue = Расшифровка в реальном времени прервана.
ios-transcript-transcrire = Расшифровать
ios-transcript-utiliser-ce-modele = Использовать эту модель
ios-billing-prix-indisponible = цена недоступна
ios-settings-indisponible = Недоступно
ios-learn-interrompu = (прервано)
ios-learn-recherche-notes = (поиск по вашим заметкам)

## Сообщения с аргументами
ios-learn-note-created = Заметка «{ $title }» создана.
ios-calendar-ics-connected = Календарь { $host } добавлен.
ios-files-unsupported = Неподдерживаемый формат: { $name }
ios-files-not-a-note = { $name }: это не заметка
ios-features-preview = Предпросмотр: { $name }
ios-features-find-none = «{ $query }»: совпадений нет.
ios-features-find-count = «{ $query }»: { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
}. ⌘G — следующее, ⇧⌘G — предыдущее.
ios-billing-renews = Автоматически продлевается { $date }
ios-billing-expires = Истекает { $date }
ios-billing-ends = Заканчивается { $date }
ios-billing-trial-ends = Пробный период: до { $date } ({ $days } дн.)
ios-billing-payment-issue = Обновите способ оплаты до { $date }
ios-billing-failed = Покупка не удалась ({ $error }).
ios-billing-welcome = Добро пожаловать в тариф { $plan }!
ios-billing-plan = Тариф { $plan }
ios-billing-note-limit = Лимит заметок · { $used }/{ $limit }
ios-billing-resets = , обновится { $date }
ios-billing-ai-usage = Использование ИИ · { $percent }%{ $reset }
ios-billing-current = { $price } · текущий тариф
ios-learn-quota = Тариф { $plan } · { $badge }
ios-learn-deck = Колода «{ $name }»: { $count ->
    [one] { $count } карточка
    [few] { $count } карточки
    [many] { $count } карточек
   *[other] { $count } карточки
}{ $added }
ios-learn-insert = Вставить «{ $kind }» в заметку
ios-learn-quiz-progress = Тест · { $index }/{ $total }
ios-learn-score = Результат: { $percent }% (верно: { $correct }, неверно: { $incorrect }, пропущено: { $skipped })
ios-learn-turns = { $count ->
    [one] { $count } обмен
    [few] { $count } обмена
    [many] { $count } обменов
   *[other] { $count } обмена
}
ios-library-folder-count = { $title }, { $count ->
    [one] { $count } заметка
    [few] { $count } заметки
    [many] { $count } заметок
   *[other] { $count } заметки
}
ios-library-folder-delete-notes = { $count ->
    [one] { $count } заметка будет перемещена
    [few] { $count } заметки будут перемещены
    [many] { $count } заметок будут перемещены
   *[other] { $count } заметки будут перемещены
} в «Недавно удалённые».
ios-transcript-speaker = Говорящий { $n }
ios-study-deck-stats = Карточек: { $cards } · новых: { $new } · изучаемых: { $learning } · к повторению: { $review }
ios-graph-range-prompt = { $label } (пусто: автоматически)
ios-graph-engine = Движок: { $engine }
ios-calendar-in-minutes = Через { $minutes } мин
ios-calendar-upcoming = Предстоящие · { $day }
ios-calendar-connecting = Завершите подключение { $provider } в окне входа.
ios-calendar-connect-error = Не удалось подключиться ({ $reason }).
ios-calendar-ics-link = Ссылка ICS · { $host }
ios-calendar-last-update = Последнее обновление: { $time }
ios-calendar-parsing = Анализ «{ $name }»…
ios-settings-about = Dowze Note { $version } — движок PDF: { $engine }
ios-pages-page = Страница { $n }
ios-audio-recording-in = Запись в «{ $note }»

## Логика оболочки (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Коснитесь дважды, чтобы включить или выключить.
ios-a11y-outil-actif-touchez-deux-fois = Активный инструмент. Коснитесь дважды, чтобы настроить его стиль.
ios-a11y-outil-actif = Активный инструмент.
ios-a11y-touchez-deux-fois-choisir-cet = Коснитесь дважды, чтобы выбрать этот инструмент.
ios-a11y-note-sans-titre = Заметка без названия
ios-a11y-encre-noire = Чёрные чернила
ios-a11y-ardoise = Грифельный
ios-a11y-sarcelle = Сине-зелёный
ios-a11y-bleu = Синий
ios-a11y-violet = Фиолетовый
ios-a11y-framboise = Малиновый
ios-a11y-rouge = Красный
ios-a11y-orange = Оранжевый
ios-a11y-jaune = Жёлтый
ios-a11y-vert = Зелёный
ios-a11y-brun = Коричневый
ios-a11y-blanc = Белый
ios-bar-enregistrement = Запись
ios-bar-pause = Пауза
ios-bar-ecriture = Сохранение…
ios-menu-appliquer-rognage = Применить обрезку
ios-menu-image-entiere = Всё изображение
ios-menu-annuler = Отменить
ios-menu-coller = Вставить
ios-menu-deverrouiller-page = Разблокировать страницу
ios-menu-couper = Вырезать
ios-menu-copier = Копировать
ios-menu-dupliquer = Дублировать
ios-menu-couleur = Цвет
ios-menu-grouper = Сгруппировать
ios-menu-degrouper = Разгруппировать
ios-menu-ordre = Порядок
ios-menu-premier-plan = На передний план
ios-menu-avancer = Переместить вперёд
ios-menu-reculer = Переместить назад
ios-menu-arriere-plan = На задний план
ios-menu-verrouiller = Заблокировать
ios-menu-enregistrer-comme-autocollant = Сохранить как стикер…
ios-menu-modifier-graphique = Изменить график…
ios-menu-convertir = Преобразовать
ios-menu-texte = В текст
ios-menu-formule-latex = В формулу (LaTeX)
ios-menu-graphique = В график
ios-menu-rogner = Обрезать
ios-menu-pivoter-gauche = Повернуть влево
ios-menu-pivoter-droite = Повернуть вправо
ios-menu-miroir-horizontal = Отразить по горизонтали
ios-menu-miroir-vertical = Отразить по вертикали
ios-menu-supprimer = Удалить
ios-export-note-encre-ntb = Заметка Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = Форматированный текст (RTF)
ios-export-texte-brut = Простой текст
ios-export-images-png-pages = Изображения PNG (страницы)
ios-export-images-jpeg-pages = Изображения JPEG (страницы)
ios-graph-minimum-doit-etre-inferieur-maximum = Минимум должен быть меньше максимума.
ios-graph-automatique = Автоматически
ios-graph-saisissez-expression-par-exemple-x = Введите выражение, например x^2 или sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Не более двух функций на график.
ios-paywall-fonction-offre-superieure = Функция более высокого тарифа
ios-paywall-cette-fonction-n-est-pas = Эта функция не входит в ваш тариф.
ios-paywall-quota-atteint = Лимит исчерпан
ios-paywall-vous-avez-utilise-tout-quota = Вы израсходовали весь лимит на этот период.
ios-paywall-contactez-administrateur-votre-organisation = Обратитесь к администратору вашей организации.
ios-reminder-evenement = Событие
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Начинается сейчас — коснитесь «Записать», чтобы вести заметки.
ios-reminder-commence-1-minute = Начнётся через 1 минуту.
ios-shortcut-nouvelle-note = Новая заметка
ios-shortcut-nouvelle-note-depuis-modele = Новая заметка из шаблона
ios-shortcut-nouvelle-fenetre = Новое окно
ios-shortcut-reglages = Настройки
ios-shortcut-afficher-masquer-bibliotheque = Показать или скрыть библиотеку
ios-shortcut-aide = Справка
ios-shortcut-rechercher = Найти
ios-shortcut-resultat-suivant = Следующий результат
ios-shortcut-resultat-precedent = Предыдущий результат
ios-shortcut-dupliquer = Дублировать
ios-shortcut-mettre-corbeille = Переместить в корзину
ios-shortcut-annuler = Отменить
ios-shortcut-retablir = Повторить
ios-shortcut-imprimer = Печать
ios-shortcut-partager = Поделиться
ios-shortcut-gestionnaire-pages = Управление страницами
ios-shortcut-selecteur-notes = Выбор заметки
ios-shortcut-mode-concentration = Режим фокусировки
ios-shortcut-mode-nuit = Ночной режим
ios-shortcut-zoom-100 = Масштаб 100%
ios-shortcut-zoom-avant = Увеличить
ios-shortcut-zoom-arriere = Уменьшить
ios-shortcut-page-precedente = Предыдущая страница
ios-shortcut-page-suivante = Следующая страница
ios-shortcut-vue-suivante = Следующее представление
ios-shortcut-vue-precedente = Предыдущее представление
ios-shortcut-zone-texte = Текстовое поле
ios-shortcut-photo = Фото
ios-shortcut-maths = Математика
ios-shortcut-graphe = График
ios-shortcut-audio-10-s = Аудио −10 с
ios-shortcut-audio-10-s-2 = Аудио +10 с
ios-shortcut-enregistrer = Записать
ios-shortcut-fermer = Закрыть
ios-shortcut-copier = Копировать
ios-shortcut-couper = Вырезать
ios-shortcut-coller = Вставить
ios-shortcut-tout-selectionner = Выбрать все
ios-shortcut-supprimer-selection = Удалить выделенное
ios-shortcut-gras = Жирный
ios-shortcut-italique = Курсив
ios-shortcut-souligne = Подчёркнутый
ios-shortcut-augmenter-retrait = Увеличить отступ
ios-shortcut-diminuer-retrait = Уменьшить отступ
ios-shortcut-terminer-saisie = Завершить ввод
ios-shortcut-supprimer = Удалить
ios-shortcut-outil-1 = Инструмент 1
ios-shortcut-outil-2 = Инструмент 2
ios-shortcut-outil-3 = Инструмент 3
ios-shortcut-outil-4 = Инструмент 4
ios-shortcut-outil-5 = Инструмент 5
ios-shortcut-outil-6 = Инструмент 6
ios-shortcut-outil-7 = Инструмент 7
ios-shortcut-outil-8 = Инструмент 8
ios-shortcut-outil-9 = Инструмент 9
ios-store-transaction-sans-identifiant = транзакция без идентификатора
ios-store-achat-refuse-par-app-store = покупка отклонена App Store
ios-study-revoir = Снова
ios-study-difficile = Трудно
ios-study-bien = Хорошо
ios-study-facile = Легко
ios-sync-adresse-doit-commencer-par-ws = Адрес должен начинаться с ws:// или wss://
ios-sync-adresse-incomplete = Неполный адрес
ios-sync-desactivee-vos-notes-restent-cet = Выключена — ваши заметки остаются на этом устройстве.
ios-transcript-file-attente = В очереди
ios-transcript-chargement-modele = Загрузка модели…
ios-transcript-prete = Готово
ios-transcript-aucune-parole-detectee = Речь не обнаружена
ios-transcript-echec = Ошибка
ios-transcript-annulee = Отменено
ios-transcript-pas-encore-transcrit = Ещё не расшифровано
ios-transcript-model-ready = готова
ios-transcript-model-failed = ошибка
ios-transcript-model-to-download = нужно скачать

## Логика оболочки: сообщения с аргументами
ios-paywall-note-limit-title = Достигнут лимит заметок
ios-paywall-note-limit = { $limit ->
    [one] Ваш тариф допускает { $limit } заметку.
    [few] Ваш тариф допускает { $limit } заметки.
    [many] Ваш тариф допускает { $limit } заметок.
   *[other] Ваш тариф допускает { $limit } заметки.
}
ios-paywall-recover-title = Восстановление невозможно
ios-paywall-recover = { $limit ->
    [one] Ваш тариф допускает { $limit } заметку: освободите место или смените тариф.
    [few] Ваш тариф допускает { $limit } заметки: освободите место или смените тариф.
    [many] Ваш тариф допускает { $limit } заметок: освободите место или смените тариф.
   *[other] Ваш тариф допускает { $limit } заметки: освободите место или смените тариф.
}
ios-paywall-history-title = Ограниченная история
ios-paywall-history = { $days ->
    [one] Ваш тариф хранит историю за { $days } день.
    [few] Ваш тариф хранит историю за { $days } дня.
    [many] Ваш тариф хранит историю за { $days } дней.
   *[other] Ваш тариф хранит историю за { $days } дня.
}
ios-paywall-cards-title = Лимит карточек
ios-paywall-cards = { $remaining ->
    [one] Вы можете импортировать ещё { $remaining } карточку.
    [few] Вы можете импортировать ещё { $remaining } карточки.
    [many] Вы можете импортировать ещё { $remaining } карточек.
   *[other] Вы можете импортировать ещё { $remaining } карточки.
}
ios-reminder-starts-in = { $minutes ->
    [one] Начнётся через { $minutes } минуту.
    [few] Начнётся через { $minutes } минуты.
    [many] Начнётся через { $minutes } минут.
   *[other] Начнётся через { $minutes } минуты.
}
ios-transcript-downloading-model = Скачивание модели… { $pct }%
ios-transcript-transcribing = Расшифровка… { $pct }%
ios-transcript-failed-reason = Ошибка: { $error }
ios-transcript-model-paused = приостановлено на { $pct }%
ios-transcript-model-downloading = скачивание… { $pct }%
ios-transcript-model-line = { $id } — { $size } МБ, { $state }
ios-a11y-page-zoom = Страница { $page } из { $pages }, масштаб { $zoom }%
ios-a11y-favorite = в избранном
ios-a11y-color-hex = Цвет #{ $hex }
ios-sync-pending = { $count ->
    [one] { $count } изменение ожидает отправки
    [few] { $count } изменения ожидают отправки
    [many] { $count } изменений ожидают отправки
   *[other] { $count } изменения ожидают отправки
}
ios-sync-peers = { $count ->
    [one] Подключено { $count } устройство
    [few] Подключено { $count } устройства
    [many] Подключено { $count } устройств
   *[other] Подключено { $count } устройства
}
ios-graph-two-numbers = «{ $input }»: ожидаются два числа, например −10, 10

## Веб-оболочка (apps/dowze-note-web), ключи `web-<module>-…`; добавлено 14 ноября 2026 г.

# web : account
web-account-connexion-impossible = Не удалось войти
web-account-lien-ne-correspond-demande = Эта ссылка не соответствует запросу на вход из этого браузера.
web-account-connecte-bibliotheque-compte-arrive = Вход выполнен на { $server } ({ $email }): библиотека вашей учётной записи загрузится через синхронизацию.
web-account-jeton-absent = отсутствует токен
web-account-appareil-non-enregistre = устройство не зарегистрировано
web-account-deconnecte-notes-restent-cet = Вы вышли: ваши заметки остаются на этом устройстве.

# web : audio
web-audio-audio-non-disponible-version = Аудио недоступно в этой версии.
web-audio-enregistrement-impossible = Не удалось записать
web-audio-micro-indisponible = Микрофон недоступен: { $e }
web-audio-audio = Аудио
web-audio-enregistrement-cours-autre-note = Идёт запись в другой заметке
web-audio-depart = Начало через { $countdown }
web-audio-reprendre-enregistrement = Продолжить запись
web-audio-mettre-enregistrement-pause = Приостановить запись
web-audio-arreter = Остановить
web-audio-reculer-10-secondes = Назад на 10 секунд
web-audio-pause = Пауза
web-audio-lire = Воспроизвести
web-audio-avancer-10-secondes = Вперёд на 10 секунд
web-audio-position-lecture = Позиция воспроизведения
web-audio-vitesse-lecture = Скорость воспроизведения
web-audio-pendant-lecture-encre-ecrite = Во время воспроизведения штрихи, нарисованные позже, затеняются или скрываются
web-audio-encre-venir-masquee = Будущие штрихи скрыты
web-audio-encre-venir-attenuee = Будущие штрихи затенены
web-audio-enregistrements = Записи
web-audio-nouvel-enregistrement = Новая запись
web-audio-lire-2 = Воспроизвести { $name }
web-audio-nom-enregistrement = Название записи
web-audio-exporter-ogg = Экспорт (Ogg)
web-audio-exporter-ogg-2 = Экспортировать { $name } в Ogg
web-audio-exporter-wav = Экспорт (WAV)
web-audio-exporter-wav-2 = Экспортировать { $name } в WAV
web-audio-transcrire = Расшифровать
web-audio-transcrire-2 = Расшифровать { $name }
web-audio-supprimer = Удалить { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Обратитесь к администратору вашей организации.
web-billing-fonction-desactivee-organisation = Функция отключена вашей организацией.
web-billing-limite-notes-atteinte = Достигнут лимит заметок
web-billing-offre-permet-notes-vous =
    Ваш тариф допускает { $limit ->
        [one] { $limit } заметку
        [few] { $limit } заметки
        [many] { $limit } заметок
       *[other] { $limit } заметки
    }: можно создать ещё { $allowed }.
web-billing-offre-permet-notes-passez =
    Ваш тариф допускает { $limit ->
        [one] { $limit } заметку
        [few] { $limit } заметки
        [many] { $limit } заметок
       *[other] { $limit } заметки
    }. Повысьте тариф, чтобы создавать больше.
web-billing-restauration-impossible = Не удалось восстановить
web-billing-offre-permet-notes =
    Ваш тариф допускает { $limit ->
        [one] { $limit } заметку
        [few] { $limit } заметки
        [many] { $limit } заметок
       *[other] { $limit } заметки
    }.
web-billing-fonction-offre-superieure = Функция более высокого тарифа
web-billing-chat-avec-notes-fait = Чат с заметками входит в более высокий тариф.
web-billing-syntheses-ia-font-partie = Сводки ИИ входят в более высокий тариф.
web-billing-quiz-fiches-ia-font = Тесты и карточки ИИ входят в более высокий тариф.
web-billing-transcription-fait-partie-offre = Расшифровка входит в более высокий тариф.
web-billing-conversion-maths-fait-partie = Преобразование формул входит в более высокий тариф.
web-billing-fonction-fait-partie-offre = Эта функция ({ $c }) входит в более высокий тариф.
web-billing-quota-atteint = Квота исчерпана
web-billing-vous-avez-utilise-tout = Вы использовали всю квоту бесплатного тарифа.
web-billing-quota-se-reinitialise = Квота обновится { $v0 }.
web-billing-quota-epuise-periode = Квота на этот период исчерпана.
web-billing-historique-limite = Ограниченная история
web-billing-offre-garde-jours-historique =
    Ваш тариф хранит историю за { $unlocked_days ->
        [one] { $unlocked_days } день
        [few] { $unlocked_days } дня
        [many] { $unlocked_days } дней
       *[other] { $unlocked_days } дня
    }.
web-billing-limite-cartes = Лимит карточек
web-billing-vous-pouvez-encore-importer =
    Можно импортировать ещё { $remaining ->
        [one] { $remaining } карточку
        [few] { $remaining } карточки
        [many] { $remaining } карточек
       *[other] { $remaining } карточки
    }.
web-billing-fermer = Закрыть
web-billing-organisation-gere-abonnement-contactez = Вашей подпиской управляет организация: обратитесь к её администратору.
web-billing-compris = Понятно
web-billing-passer = Перейти на { $plan }
web-billing-voir-offres = Посмотреть тарифы
web-billing-renouvellement-automatique = Автоматическое продление { $v0 }
web-billing-expire = Истекает { $v0 }
web-billing-se-termine = Заканчивается { $v0 }
web-billing-essai-se-termine-j = Пробный период: заканчивается { $v0 } ({ $days_left } дн.)
web-billing-paiement-refuse-mettez-jour = Платёж отклонён: обновите способ оплаты до { $v0 }
web-billing-ouverture-paiement = Открытие оплаты…
web-billing-activation-abonnement = Активация подписки…
web-billing-paiement-attente = Платёж ожидает обработки
web-billing-achat-impossible = Не удалось совершить покупку ({ $error })
web-billing-abonnement-actif-merci = Подписка { $plan } активна. Спасибо!
web-billing-abonnement = Подписка
web-billing-payant = Платный
web-billing-gerer-abonnement = Управлять подпиской
web-billing-utilisation-ia = Использование ИИ · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Подарочный или промокод
web-billing-utiliser = Активировать
web-billing-actualiser = Обновить

# web : calendar
web-calendar-calendrier-synchronise = Календарь синхронизирован.
web-calendar-synchronisation-calendrier-impossible = Не удалось синхронизировать календарь.
web-calendar-deconnexion-impossible-reessayez = Не удалось отключить: попробуйте ещё раз.
web-calendar-lien-calendrier-refuse = Ссылка на календарь отклонена ({ $v0 }).
web-calendar-calendrier-ajoute = Календарь { $v0 } добавлен.
web-calendar-connexion-calendrier-impossible = Не удалось подключить календарь.
web-calendar-pensez-aussi-retirer-acces = Не забудьте также отозвать доступ Dowze Note в своей учётной записи Microsoft.
web-calendar-min-ouvrez-encre-prendre = Через { $minutes_until_start } мин · откройте Dowze Note, чтобы делать заметки
web-calendar-maintenant-ouvrez-encre-prendre = Сейчас · откройте Dowze Note, чтобы делать заметки
web-calendar-commande-illisible = нечитаемая команда: { $e }
web-calendar-toute-journee = Весь день
web-calendar-cours = Сейчас
web-calendar-bientot = Скоро
web-calendar-termine = Завершено
web-calendar-ouvrir-note = Открыть заметку
web-calendar-enregistrer = Записать
web-calendar-prendre-notes = Делать заметки
web-calendar-rejoindre = Присоединиться
web-calendar-rappel-active = Напоминание включено
web-calendar-rappel-desactive = Напоминание выключено
web-calendar-rappel-avant-evenement = Напоминание перед событием
web-calendar-venir = Предстоящие
web-calendar-calendrier = Календарь
web-calendar-connectez-calendrier-retrouver-cours = Подключите календарь, чтобы видеть здесь занятия и встречи с готовой заметкой для каждого.
web-calendar-connecter-calendrier = Подключить календарь
web-calendar-je-ai-calendrier = У меня нет календаря
web-calendar-ajoutez-cours-main-ou = Добавьте занятия вручную или импортируйте учебную программу из календаря.
web-calendar-chargement-evenements = Загрузка событий…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note не может получить доступ к календарю: подключите его снова и разрешите чтение.
web-calendar-connexion-calendrier-expire = Срок подключения календаря истёк.
web-calendar-reconnecter = Подключить снова
web-calendar-evenements-indisponibles = События недоступны.
web-calendar-reessayer = Повторить
web-calendar-rien-prevu-prochains-jours = На ближайшие дни ничего не запланировано.
web-calendar-min = Через { $minutes_until_start } мин
web-calendar-maintenant = Сейчас
web-calendar-rappel = Напоминание
web-calendar-ignorer-rappel = Скрыть напоминание
web-calendar-demandez-accord-participants-avant = Перед записью спросите согласия участников.
web-calendar-ne-plus-prevenir = Больше не напоминать
web-calendar-recevoir-aussi-notification-systeme = Также получать системное уведомление
web-calendar-synchronisation = Синхронизация…
web-calendar-synchroniser = Синхронизировать
web-calendar-journee = День
web-calendar-jour-precedent = Предыдущий день
web-calendar-jour-suivant = Следующий день
web-calendar-plus-evenements-aujourd-hui = На сегодня событий больше нет.
web-calendar-aucun-evenement-jour = В этот день нет событий.
web-calendar-sources-evenements = Источники и события
web-calendar-sources = Источники
web-calendar-connectez-vous-compte-encre = Войдите в учётную запись Dowze Note (Настройки → Учётная запись), чтобы подключить Google Календарь или Outlook.
web-calendar-deconnecter = Отключить
web-calendar-connexion = Подключение…
web-calendar-acces-agenda-refuse = Доступ к календарю запрещён.
web-calendar-connexion-impossible = Не удалось подключиться.
web-calendar-google-agenda = Google Календарь
web-calendar-outlook = Outlook
web-calendar-retirer = Убрать
web-calendar-lien-calendrier-ics = Ссылка на календарь ICS
web-calendar-ajouter = Добавить
web-calendar-ajouter-evenement = Добавить событие
web-calendar-nom-cours-reunion = Название (занятие, встреча…)
web-calendar-nom-evenement = Название события
web-calendar-date = Дата
web-calendar-heure = Время
web-calendar-chaque-semaine = {" "}Каждую неделю
web-calendar-syllabus = Учебная программа
web-calendar-analyse-syllabus = Анализ учебной программы…
web-calendar-ajout-cours = Добавление курса…
web-calendar-echec-analyse-syllabus = Не удалось проанализировать учебную программу
web-calendar-importez-syllabus-cours-pdf = Импортируйте учебную программу курса (PDF): Dowze Note предложит занятия и экзамены для добавления.
web-calendar-importer-syllabus = Импортировать учебную программу…
web-calendar-cours-2 = Курсы
web-calendar-exporter-seances-ics = Экспортировать занятия (ICS)
web-calendar-nom-cours = Название курса
web-calendar-ajouter-cours = Добавить курс
web-calendar-annuler = Отменить

# web : canvas
web-canvas-surface-non-configurable = не удаётся настроить поверхность

# web : capture
web-capture-webaudio-indisponible = WebAudio недоступен

# web : core
web-core-identifiant-invalide = недопустимый идентификатор
web-core-ouverture-impossible = Не удаётся открыть
web-core-encre-ouverte-ecriture-autre = Dowze Note открыт для редактирования в другой вкладке.
web-core-creation-impossible = Не удаётся создать
web-core-note-placee-supprimees-recemment = Заметка перемещена в «Недавно удалённые».
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } заметка перемещена
        [few] { $n } заметки перемещены
        [many] { $n } заметок перемещено
       *[other] { $n } заметки перемещено
    } в «Недавно удалённые».
web-core-suppression-impossible = Не удаётся удалить

# web : io
web-io-import = Импорт «{ $name }» ({ $v1 }/{ $n })…
web-io-import-2 = Импорт «{ $name }»…
web-io-import-incomplet = Импорт не завершён
web-io-importe = Импортировано: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] Импортирован { $len } файл
        [few] Импортировано { $len } файла
        [many] Импортировано { $len } файлов
       *[other] Импортировано { $len } файла
    }.
web-io-documents-ne-peuvent-encore = документы пока нельзя размещать на доске; импортируйте документ в новую заметку
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] добавлена { $n } страница
        [few] добавлено { $n } страницы
        [many] добавлено { $n } страниц
       *[other] добавлено { $n } страницы
    })
web-io-note-ios-illisible = Нечитаемая заметка iOS: { $e }
web-io-image-illisible-png-jpeg = нечитаемое изображение (PNG, JPEG, GIF или WebP)
web-io-aucune-note-ouverte = нет открытой заметки
web-io-format-non-pris-charge = неподдерживаемый формат (PDF, изображения, .ntb, .note)
web-io-files = Файлы
web-io-note = Заметка
web-io-format-non-pris-charge-2 = неподдерживаемый формат
web-io-export = Экспорт…
web-io-exporte = Экспортировано: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] Экспортирован { $n } файл
        [few] Экспортировано { $n } файла
        [many] Экспортировано { $n } файлов
       *[other] Экспортировано { $n } файла
    }
web-io-export-impossible = Не удалось экспортировать
web-io-note-exportee = Заметка экспортирована.
web-io-notes-exportees =
    { $len ->
        [one] Экспортирована { $len } заметка
        [few] Экспортировано { $len } заметки
        [many] Экспортировано { $len } заметок
       *[other] Экспортировано { $len } заметки
    }.
web-io-export-incomplet = Экспорт не завершён
web-io-impression-impossible = Не удаётся напечатать
web-io-archive-bibliotheque = Архив библиотеки…
web-io-archive-exportee-ko = Архив экспортирован ({ $v0 } КБ)
web-io-archive-impossible = Не удалось создать архив
web-io-restauration = Восстановление…
web-io-bibliotheque-restauree-note-deja =
    Библиотека восстановлена: { $restored ->
        [one] { $restored } заметка
        [few] { $restored } заметки
        [many] { $restored } заметок
       *[other] { $restored } заметки
    }, уже имеются: { $skipped }

# web : learn
web-learn-note-ouverte = Заметка открыта
web-learn-note-inconnue = Неизвестная заметка
web-learn-enregistrement-demarre = Запись начата
web-learn-learn-ouvert = Learn открыт
web-learn-outil-indisponible-web = Инструмент { $other } недоступен в веб-версии
web-learn-note-creee-elle-arrive = Заметка «{ $title }» создана: она появится через синхронизацию.
web-learn-aucun-resultat-inserer = Нечего вставить.
web-learn-note-change-depuis-demande = Заметка изменилась после запроса: снова запустите «Дополнить мои заметки».
web-learn-regenerer = Создать заново
web-learn-generer = Создать
web-learn-ajoute-note = Добавлено в заметку.
web-learn-inserer-note = Вставить в заметку
web-learn-bonnes-reponses-erreurs-passees = Верно: { $correct }, неверно: { $incorrect }, пропущено: { $skipped }.
web-learn-recommencer = Начать заново
web-learn-question = Вопрос { $v0 } из { $total }
web-learn-precedente = Назад
web-learn-passer = Пропустить
web-learn-explication = Объяснение…
web-learn-terminer = Завершить
web-learn-suivante = Далее
web-learn-quiz-choix-multiples-contenu = Тест с вариантами ответов по содержимому заметки.
web-learn-nouveau-quiz = Новый тест
web-learn-creer-quiz = Создать тест
web-learn-commencer-questions =
    Начать ({ $n ->
        [one] { $n } вопрос
        [few] { $n } вопроса
        [many] { $n } вопросов
       *[other] { $n } вопроса
    })
web-learn-portee-discussion = Охват беседы
web-learn-note = Эта заметка
web-learn-toutes-notes = Все заметки
web-learn-discussions-precedentes = Предыдущие беседы
web-learn-discussions = Беседы…
web-learn-historique = История
web-learn-posez-question-notes-assistant = Задайте вопрос по заметкам: помощник ссылается на используемые заметки и спрашивает разрешения, прежде чем что-либо сделать.
web-learn-recherche-notes = Поиск по заметкам
web-learn-autoriser = Разрешить
web-learn-refuser = Отклонить
web-learn-note-citee = Цитируемая заметка
web-learn-quota-messages-atteint = Квота сообщений исчерпана
web-learn-question-2 = Ваш вопрос…
web-learn-message = Сообщение
web-learn-envoyer = Отправить
web-learn-learn = Learn
web-learn-utilisation-ia = Использование ИИ
web-learn-fermer-learn = Закрыть Learn
web-learn-chargement-learn = Загрузка Learn…
web-learn-learn-chat-passent-serveur = Learn и чат работают через сервер Dowze Note: войдите (Настройки → Учётная запись).
web-learn-se-connecter = Войти
web-learn-synthese = Сводка
web-learn-quiz = Тест
web-learn-fiches = Карточки
web-learn-chat = Чат
web-learn-points-cles = Ключевые моменты
web-learn-actions = Задачи
web-learn-completer-mes-notes = Дополнить мои заметки
web-learn-fiches-question-reponse-tirees = Карточки «вопрос — ответ» на основе заметки, добавляются в её карточки для учёбы.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } карточка
        [few] { $card_count } карточки
        [many] { $card_count } карточек
       *[other] { $card_count } карточки
    } в «{ $deck_name }»
web-learn-cours-synchronisation = {" "}(синхронизация)
web-learn-reviser = Повторить
web-learn-creer-fiches = Создать карточки

# web : pdfimport
web-pdfimport-pdf-illisible = Нечитаемый PDF: { $e }
web-pdfimport-pdf-illisible-aucune-page = Нечитаемый PDF: нет страниц
web-pdfimport-modele-inconnu = неизвестный шаблон
web-pdfimport-modele-vide = пустой шаблон
web-pdfimport-page-inconnue = неизвестная страница
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] Добавлена { $n } страница
        [few] Добавлено { $n } страницы
        [many] Добавлено { $n } страниц
       *[other] Добавлено { $n } страницы
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Не удалось вставить: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = Обработчик PDF недоступен
web-pdfworker-worker-pdf-interrompu = Обработчик PDF прерван
web-pdfworker-apercu-vide = пустой предпросмотр
web-pdfworker-stockage-indisponible = хранилище недоступно
web-pdfworker-document-pdf-absent = PDF-документ отсутствует
web-pdfworker-page-vide = пустая страница

# web : persist
web-persist-echec-requete-indexeddb = Ошибка запроса IndexedDB
web-persist-transaction-indexeddb-echec = Ошибка транзакции IndexedDB
web-persist-transaction-indexeddb-annulee-quota = Транзакция IndexedDB прервана (квота?)
web-persist-indexeddb-indisponible = IndexedDB недоступна

# web : present
web-present-presentation-impossible = Не удаётся показать презентацию
web-present-navigateur-bloque-fenetre-presentation = Браузер заблокировал окно презентации (всплывающие окна).
web-present-presentation-deplacez-fenetre-autre = Презентация: перенесите окно на другой экран (Esc — остановить).
web-present-presentation-autre-ecran-echap = Презентация на другом экране (Esc — остановить).
web-present-presentation-seul-ecran-detecte = Презентация: обнаружен только один экран; окно остаётся здесь.
web-present-document = нет документа
web-present-encre-presentation = Dowze Note — презентация
web-present-body = нет body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = обработчик распознавания недоступен
web-recognize-worker-interrompu = обработчик прерван
web-recognize-formule-non-lue = формула не распознана
web-recognize-selection-ne-contient-ecriture = В выделении нет рукописного текста
web-recognize-conversion-maths-serveur-connectez = Формулы преобразует сервер: войдите (Настройки → Учётная запись) или включите локальную модель (Настройки → Рукописный ввод и рисование).
web-recognize-conversion-impossible = не удалось преобразовать
web-recognize-rien-ete-reconnu = Ничего не распознано
web-recognize-ecriture-convertie-texte = Рукописный текст преобразован в текст.
web-recognize-formule-convertie-latex-modifiable = Формула преобразована (редактируемый LaTeX).
web-recognize-graphique-cree = График создан.
web-recognize-texte-reconnu-page-il =
    Текст распознан на { $n ->
        [one] { $n } странице
        [few] { $n } страницах
        [many] { $n } страницах
       *[other] { $n } страницы
    }: теперь по нему можно искать.
web-recognize-image-absente = изображение отсутствует
web-recognize-reconnaissance-ecriture = Распознавание рукописного текста
web-recognize-convertir-ecriture-texte-chercher = Преобразование рукописного текста в текст, поиск по рукописям и сканированным PDF. Открытые модели PP-OCRv5 работают в браузере (≈ 21 МБ, загружаются один раз).
web-recognize-langue-ecriture = Язык рукописного текста
web-recognize-recherche-ecriture = Поиск по рукописному тексту
web-recognize-pages-reconnues-repos-fois = Страницы распознаются в режиме простоя, по одной.
web-recognize-modeles-presents-cet-appareil = Модели есть на этом устройстве.
web-recognize-modele-ecriture-present-detecteur = Модель рукописного текста есть; детектор (OCR) ещё нужно загрузить.
web-recognize-modeles-non-telecharges = Модели не загружены.
web-recognize-telechargement-mo-fichiers =
    Загрузка… { $v0 } МБ ({ $files ->
        [one] { $files } файл
        [few] { $files } файла
        [many] { $files } файлов
       *[other] { $files } файла
    })
web-recognize-telechargement-impossible = Не удалось загрузить: { $e }
web-recognize-telecharger-21-mo = Загрузить (≈ 21 МБ)
web-recognize-conversion-maths-appareil = Преобразование формул на устройстве
web-recognize-modele-pix2text-120-mo = Модель Pix2Text (≈ 120 МБ). Иначе формулу распознаёт сервер Dowze Note (нужна учётная запись).
web-recognize-modele-maths-indisponible = Модель формул недоступна: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Загрузка модели распознавания… { $v0 } МБ
web-recognize-reconnaissance = Распознавание…
web-recognize-bornes-ecrivez-min-max = Границы «{ $s }»: укажите «min ; max»
web-recognize-ecrivez-moins-fonction-exemple = Укажите хотя бы одну функцию (например, «x^2» или «y = sin x»).
web-recognize-deux-fonctions-plus = Не более двух функций.
web-recognize-modifier-graphique = Изменить график
web-recognize-graphique = График
web-recognize-fonction = Функция
web-recognize-seconde-fonction-facultative = Вторая функция (необязательно)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Сетка
web-recognize-points-remarquables = {" "}Ключевые точки
web-recognize-graduations = {" "}Деления π
web-recognize-placer = Разместить

# web : services
web-services-services-indisponibles-module-non = Сервисы недоступны (модуль не загружен).
web-services-module-services-non-charge = модуль сервисов не загружен

# web : text
web-text-occupe = занято
web-text-lien-non-pris-charge = Ссылка не поддерживается.

# web : transcribe
web-transcribe-aucune-parole-detectee = Речь не обнаружена
web-transcribe-audio-illisible-serveur = Сервер не может прочитать аудио
web-transcribe-quota-transcription-epuise = Квота расшифровки исчерпана
web-transcribe-serveur-pu-transcrire-cet = Серверу не удалось расшифровать эту запись
web-transcribe-serveur-occupe-reessayez-plus = Сервер занят: повторите позже
web-transcribe-echec-transcription = Не удалось расшифровать
web-transcribe-echec-transcription-2 = Не удалось расшифровать ({ $c })
web-transcribe-serveur-injoignable = Сервер недоступен
web-transcribe-note-absente-serveur-attendez = Заметки ещё нет на сервере: дождитесь окончания синхронизации
web-transcribe-erreur-serveur = Ошибка сервера ({ $status })
web-transcribe-connectez-vous-compte-encre = Войдите в учётную запись Dowze Note (Настройки → Учётная запись), чтобы расшифровывать на сервере.
web-transcribe-audio-enregistrement-introuvable-cet = Аудио записи не найдено на этом устройстве.
web-transcribe-compte-deconnecte = Выполнен выход из учётной записи
web-transcribe-reponse-serveur-illisible = Нечитаемый ответ сервера
web-transcribe-delai-depasse = Время ожидания истекло
web-transcribe-transcription-terminee-aucune-parole = Расшифровка завершена: речь не обнаружена.
web-transcribe-transcription-terminee-segments =
    Расшифровка завершена ({ $n ->
        [one] { $n } сегмент
        [few] { $n } сегмента
        [many] { $n } сегментов
       *[other] { $n } сегмента
    }).
web-transcribe-transcription-copiee = Расшифровка скопирована.
web-transcribe-transcriptions = Расшифровки
web-transcribe-transcription = Расшифровка
web-transcribe-langue-transcription = Язык расшифровки
web-transcribe-copier-toute-transcription = Скопировать всю расшифровку
web-transcribe-rechercher-transcription = Поиск в расшифровке
web-transcribe-resultats = Результаты
web-transcribe-aucun-passage-trouve = Ничего не найдено
web-transcribe-file-serveur = В очереди на сервере…
web-transcribe-transcription-cours = Расшифровка…
web-transcribe-lire-partir = Воспроизвести с { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Удалить эту заметку навсегда?
web-dialogs-supprimer-definitivement-notes =
    Удалить навсегда { $len ->
        [one] { $len } заметку
        [few] { $len } заметки
        [many] { $len } заметок
       *[other] { $len } заметки
    }?
web-dialogs-action-definitive-note-fichiers = Это действие нельзя отменить: заметка и её файлы будут стёрты с этого устройства.
web-dialogs-supprimer-definitivement = Удалить навсегда
web-dialogs-supprimee-definitivement = Удалено навсегда.
web-dialogs-supprimer = Удалить «{ $title }»?
web-dialogs-sous-dossiers-sont-supprimes =
    Вложенные папки будут удалены, а { $n ->
        [one] { $n } заметка будет перемещена
        [few] { $n } заметки будут перемещены
        [many] { $n } заметок будут перемещены
       *[other] { $n } заметки будут перемещены
    } в «Недавно удалённые» (30 дней).
web-dialogs-dossier-sous-dossiers-sont = Папка и вложенные папки будут удалены.
web-dialogs-supprimer-2 = Удалить
web-dialogs-vider-supprimees-recemment = Очистить «Недавно удалённые»?
web-dialogs-toutes-notes-corbeille-seront = Все заметки в корзине будут безвозвратно стёрты с этого устройства.
web-dialogs-vider = Очистить
web-dialogs-corbeille-videe = Корзина очищена.
web-dialogs-passer-disposition-paginee = Перейти на постраничный макет?
web-dialogs-contenu-suit-marges-limites = Содержимое подстроится под поля и границы страниц. Всё, что выходит за них, будет скрыто, но ничего не потеряется.
web-dialogs-continuer-paginee = Продолжить постранично
web-dialogs-disposition-paginee-appliquee = Постраничный макет применён.
web-dialogs-passer-disposition-sans-pages = Перейти на макет без страниц?
web-dialogs-plus-limites-page-contenu = Границ страниц больше не будет: содержимое может немного сместиться, но ничего не потеряется.
web-dialogs-continuer-sans-pages = Продолжить без страниц
web-dialogs-disposition-sans-pages-appliquee = Макет без страниц применён.
web-dialogs-renommer-note = Переименовать заметку
web-dialogs-titre = Название
web-dialogs-renommer = Переименовать
web-dialogs-modifier-dossier = Изменить папку
web-dialogs-nom = Имя
web-dialogs-couleur = Цвет
web-dialogs-aucune-couleur = Без цвета
web-dialogs-emoji-facultatif = Эмодзи (необязательно)
web-dialogs-modification-impossible = Не удалось изменить
web-dialogs-deplacer-note = Переместить заметку
web-dialogs-deplacer-notes =
    Переместить { $n ->
        [one] { $n } заметку
        [few] { $n } заметки
        [many] { $n } заметок
       *[other] { $n } заметки
    }
web-dialogs-destination = Куда
web-dialogs-deplacee-non-classees = Перемещено в «Без папки».
web-dialogs-non-classees = Без папки
web-dialogs-deplacee = Перемещено в «{ $t }».
web-dialogs-ouvrez-note-personnaliser-boite = Откройте заметку, чтобы настроить панель инструментов.
web-dialogs-personnaliser-boite-outils = Настроить панель инструментов
web-dialogs-position = Положение
web-dialogs-position-boite-outils = Положение панели инструментов
web-dialogs-haut = Сверху
web-dialogs-bas = Снизу
web-dialogs-outils-affiches = Показанные инструменты
web-dialogs-monter = Переместить «{ $label }» выше
web-dialogs-descendre = Переместить «{ $label }» ниже
web-dialogs-dupliquer = Дублировать «{ $label }»
web-dialogs-masquer = Скрыть «{ $label }»
web-dialogs-outils-masques = Скрытые инструменты
web-dialogs-afficher = Показать «{ $label }»

# web : editor
web-editor-sans-titre = Без названия
web-editor-element-deverrouille =
    { $value ->
        [one] Разблокирован { $value } элемент
        [few] Разблокировано { $value } элемента
        [many] Разблокировано { $value } элементов
       *[other] Разблокировано { $value } элемента
    }
web-editor-canevas-ecriture = холст для рукописного ввода
web-editor-pages-note-ecrivez-stylet = Страницы заметки. Пишите стилусом, мышью или пальцем; колёсико — прокрутка, ⌘ + колёсико — масштаб.
web-editor-saisie-texte-zone-selectionnee = Ввод текста в выбранное поле
web-editor-notes-ouvertes = Открытые заметки
web-editor-fermer-onglet = Закрыть вкладку { $title }
web-editor-ouvrir-note-k = Открыть заметку (⌘K)
web-editor-ouvrir-note = Открыть заметку
web-editor-panneau-droite-actif = Активна правая панель
web-editor-panneau-gauche-actif = Активна левая панель
web-editor-echanger-panneaux = Поменять панели местами
web-editor-echanger-deux-notes-vue = Поменять местами две заметки в разделённом режиме
web-editor-echanger = Поменять
web-editor-fermer-vue-partagee = Закрыть разделённый режим
web-editor-vue-simple = Одна заметка
web-editor-barre-note = Панель заметки
web-editor-bibliotheque = Библиотека
web-editor-retour-bibliotheque = Назад в библиотеку
web-editor-masquer-bibliotheque = Скрыть библиотеку
web-editor-afficher-bibliotheque = Показать библиотеку
web-editor-titre-note = Название заметки
web-editor-lecture-seule = Только чтение
web-editor-paginee = Постранично
web-editor-sans-pages = Без страниц
web-editor-tableau-blanc = Доска
web-editor-pages-p = Страницы (⌥⌘P)
web-editor-gestionnaire-pages = Менеджер страниц
web-editor-inserer = Вставить
web-editor-learn-chat = Learn и чат
web-editor-rechercher-note-f = Поиск в заметке (⌘F)
web-editor-rechercher-note = Поиск в заметке
web-editor-vue-partagee-ouvrir-autre = Разделённый режим: открыть другую заметку справа
web-editor-vue-partagee = Разделённый режим
web-editor-mode-concentration = Режим фокусировки
web-editor-arreter-presentation = Остановить презентацию
web-editor-presenter-autre-ecran = Показать на другом экране
web-editor-presentation = Презентация
web-editor-options-note = Параметры заметки
web-editor-plus-options = Другие параметры
web-editor-affichage = Вид
web-editor-disposition = Макет
web-editor-tableau-blanc-infini = Бесконечная доска
web-editor-niveaux-zoom = Уровни масштаба
web-editor-reinitialiser-zoom = Сбросить масштаб
web-editor-exporter-pdf = Экспортировать в PDF
web-editor-exporter-ntb = Экспортировать в .ntb
web-editor-exporter-texte-markdown = Экспортировать текст (Markdown)
web-editor-exporter-texte-rtf = Экспортировать текст (RTF)
web-editor-exporter-texte-txt = Экспортировать текст (TXT)
web-editor-exporter-pages-png = Экспортировать страницы в PNG
web-editor-exporter-pages-jpeg = Экспортировать страницы в JPEG
web-editor-impression-impossible-tableau-blanc = Доску нельзя напечатать: экспортируйте её в PDF.
web-editor-imprimer = Печать
web-editor-papier-page = Бумага страницы…
web-editor-inserer-page-modele = Вставить страницу из шаблона…
web-editor-cartes-etude = Карточки для учёбы
web-editor-personnaliser-boite-outils = Настроить панель инструментов…
web-editor-copie-ouverte = Копия открыта.
web-editor-dupliquer = Дублировать
web-editor-reglages-encre = Настройки Dowze Note
web-editor-canevas-ne-peut-afficher = Не удаётся отобразить холст
web-editor-navigateur-ni-webgpu-ni = В этом браузере нет рабочего WebGPU или WebGL 2 (аппаратное ускорение выключено?).
web-editor-recharger-note = Перезагрузить заметку
web-editor-quitter-mode-concentration-echap = Выйти из режима фокусировки (Esc)
web-editor-quitter-concentration = Выйти из фокусировки
web-editor-telechargement-cours = { $label }: загрузка
web-editor-passer-sans-pages = Перейти на макет без страниц
web-editor-navigation-pages = Навигация по страницам
web-editor-page-courante = Текущая страница из { $pages }
web-editor-zoom = Масштаб
web-editor-zoom-arriere = Уменьшить
web-editor-zoom-reinitialiser-100 = Масштаб { $zoom } %: сбросить до 100 %
web-editor-zoom-avant = Увеличить
web-editor-selection-objets =
    Выделение: { $count ->
        [one] { $count } объект
        [few] { $count } объекта
        [many] { $count } объектов
       *[other] { $count } объекта
    }
web-editor-couper = Вырезать
web-editor-copier = Копировать
web-editor-copie = Скопировано.
web-editor-coller = Вставить
web-editor-grouper = Сгруппировать
web-editor-degrouper = Разгруппировать
web-editor-premier-plan = На передний план
web-editor-avancer = Переместить вперёд
web-editor-avancer-plan = Переместить на один слой вперёд
web-editor-reculer = Переместить назад
web-editor-reculer-plan = Переместить на один слой назад
web-editor-arriere-plan = На задний план
web-editor-verrouiller = Закрепить
web-editor-verrouiller-clic-droit-page = Закрепить (щелчок правой кнопкой по странице — открепить)
web-editor-verrouille-clic-droit-page = Закреплено — щёлкните страницу правой кнопкой, чтобы открепить.
web-editor-epaisseur-pt = Толщина { $w } pt
web-editor-rogner = Обрезать
web-editor-rogner-image = Обрезать изображение
web-editor-pivoter = Повернуть
web-editor-pivoter-quart-tour = Повернуть на четверть оборота
web-editor-miroir-horizontal = Отразить по горизонтали
web-editor-miroir-vertical = Отразить по вертикали
web-editor-convertir-encre = Преобразовать в штрихи
web-editor-convertir-image-encre = Преобразовать изображение в штрихи
web-editor-enregistrer-comme-autocollant = Сохранить как стикер
web-editor-convertir-ecriture = Преобразовать рукописный текст
web-editor-convertir-texte = Преобразовать в текст
web-editor-convertir-ecriture-texte = Преобразовать рукописный текст в текст
web-editor-convertir-formule-latex = Преобразовать в формулу (LaTeX)
web-editor-convertir-ecriture-formule = Преобразовать рукописный текст в формулу
web-editor-convertir-graphique = Преобразовать в график
web-editor-convertir-fonction-ecrite-graphique = Преобразовать написанную функцию в график
web-editor-couleur-selection = Цвет выделения
web-editor-rognage-image = Обрезка изображения
web-editor-tirez-poignees-rogner = Потяните за маркеры, чтобы обрезать
web-editor-reinitialiser = Сбросить

# web : extras
web-extras-ouvrir-droite-vue-partagee = Открыть справа (разделённый режим)
web-extras-titre-ou-contenu = Название или содержимое…
web-extras-rechercher-note = Найти заметку
web-extras-ouvrir-ouvrir-droite-vue = ⏎ открыть · ⌥⏎ открыть справа (разделённый режим)
web-extras-notes = Заметки
web-extras-ouverte = Открыта
web-extras-ouvrir-droite = Открыть справа
web-extras-ouvrir-droite-2 = Открыть { $title } справа
web-extras-modeles-page-appliquent-notes = Шаблоны страниц применяются к постраничным заметкам.
web-extras-modele = Шаблон
web-extras-modele-applique = Шаблон «{ $name }» применён
web-extras-modele-impossible = Не удалось применить шаблон
web-extras-nouvelle-note-partir-modele = Новая заметка из шаблона
web-extras-inserer-page-modele = Вставить страницу из шаблона
web-extras-orientation = Ориентация
web-extras-portrait = Книжная
web-extras-paysage = Альбомная
web-extras-modele-2 = Шаблон { $name }
web-extras-pdf-ou-image = PDF или изображение…
web-extras-image-convertie-encre = Изображение в штрихи…
web-extras-tableau-3-3 = Таблица (3 × 3)
web-extras-graphique = График…
web-extras-page-modele = Страница из шаблона…
web-extras-autocollants = Стикеры
web-extras-selectionnez-traits-lasso-puis = Выделите штрихи лассо, затем выберите «Сохранить как стикер».
web-extras-inserer-autocollant = Вставить стикер { $name }
web-extras-autocollant-introuvable = Стикер не найден.
web-extras-autocollant = Стикер { $v0 }
web-extras-enregistre-inserer-autocollants = «{ $name }» сохранён (Вставить ▸ Стикеры)
web-extras-selectionnez-abord-traits-ou = Сначала выделите штрихи или фигуры.
web-extras-image-encre = Изображение в штрихи
web-extras-image-illisible-ou-sans = Нечитаемое изображение или нет подходящих линий.
web-extras-aucun-trace-trouve-image = На изображении не найдено линий
web-extras-trait-cree-partir-image =
    { $n ->
        [one] Создан { $n } штрих
        [few] Создано { $n } штриха
        [many] Создано { $n } штрихов
       *[other] Создано { $n } штриха
    } из изображения
web-extras-image-absente-stockage = Изображение отсутствует в хранилище.

# web : find
web-find-aucun-resultat = Нет результатов
web-find-resultat =
    { $n ->
        [one] { $n } результат
        [few] { $n } результата
        [many] { $n } результатов
       *[other] { $n } результата
    }
web-find-precedent = Назад (⇧⏎)
web-find-occurrence-precedente = Предыдущее совпадение
web-find-suivant = Далее (⏎)
web-find-occurrence-suivante = Следующее совпадение
web-find-respecter-casse = С учётом регистра
web-find-aa = Aa
web-find-mot-entier = Слово целиком
web-find-mot = Слово
web-find-masquer-remplacement = Скрыть замену
web-find-remplacer = Заменить…
web-find-remplacer-2 = Заменить
web-find-fermer-recherche = Закрыть поиск
web-find-remplacer-3 = Заменить на
web-find-tout-remplacer = Заменить все
web-find-lien = Ссылка
web-find-adresse = Адрес
web-find-texte = Текст
web-find-retirer-lien = Удалить ссылку
web-find-appliquer = Применить
web-find-mise-forme-texte = Форматирование текста
web-find-gras-b = Жирный (⌘B)
web-find-gras = Жирный
web-find-italique-i = Курсив (⌘I)
web-find-italique = Курсив
web-find-souligne-u = Подчёркнутый (⌘U)
web-find-souligne = Подчёркнутый
web-find-barre = Зачёркнутый
web-find-liste-puces = Маркированный список
web-find-liste-numerotee = Нумерованный список
web-find-cases-cocher = Флажки
web-find-taille-pt = Размер { $s } pt
web-find-couleur-texte = Цвет текста
web-find-lien-k = Ссылка (⌘K)
web-find-rechercher-f = Поиск (⌘F)
web-find-ligne-dessous = Строка ниже
web-find-colonne-droite = Столбец справа
web-find-supprimer-ligne = Удалить строку
web-find-supprimer-colonne = Удалить столбец
web-find-tete = Заголовок
web-find-commandes = Команды
web-find-emojis = Эмодзи

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Светлая тема
web-library-theme-sombre = Тёмная тема
web-library-passer-theme-clair = Включить светлую тему
web-library-passer-theme-sombre = Включить тёмную тему
web-library-reglages = Настройки (⌘,)
web-library-reglages-2 = Настройки
web-library-collections = Коллекции
web-library-dossiers = Папки
web-library-nouveau-dossier = Новая папка
web-library-rangez-notes-dossiers = Распределяйте заметки по папкам.
web-library-enregistre-cet-appareil = Сохранено на этом устройстве
web-library-hors-ligne-enregistre-cet = Нет сети — сохранено на этом устройстве
web-library-stockage-persistant = {" "}· постоянное хранилище
web-library-rechercher-titre = Поиск по названию
web-library-rechercher-notes-dossiers = Поиск заметок и папок
web-library-effacer-recherche = Очистить поиск
web-library-recherches-recentes = Недавние запросы
web-library-retirer = Убрать «{ $r }»
web-library-note-deplacee = Заметка перемещена.
web-library-deplacement-impossible = Не удаётся переместить
web-library-separateur = Разделитель { $title }
web-library-options-separateur = Параметры разделителя { $title }
web-library-deplacement-refuse-profondeur-maximale = Перемещение отклонено (максимальная вложенность или родительская папка).
web-library-replier = Свернуть
web-library-deplier = Развернуть
web-library-nom-dossier = Название папки
web-library-options-dossier = Параметры папки { $title }
web-library-date-creation = Дата создания
web-library-date-modification = Дата изменения
web-library-actions-liste = Действия со списком
web-library-trier-actuellement = Сортировка (сейчас: { $sort_label })
web-library-afficher-liste = Показать списком
web-library-afficher-grille = Показать сеткой
web-library-selectionner-notes = Выбрать заметки
web-library-importer-pdf-images-ntb = Импорт (PDF, изображения, .ntb, .note)
web-library-importer-fichiers = Импортировать файлы
web-library-nouvelle-note = Новая заметка
web-library-autres-creations = Другие варианты создания
web-library-dossiers-trouves = Найденные папки
web-library-creer-note = Создать заметку
web-library-importer-pdf = Импортировать PDF
web-library-supprimee-definitivement-j = { $folder } · будет удалена навсегда через { $d } дн.
web-library-trouve = Найдено в: { $source }
web-library-note-recuperee-non-classees = Заметка восстановлена в «Без папки» или в свою папку.
web-library-recuperer = Восстановить
web-library-options = Параметры «{ $title }»
web-library-notes-selectionnees = Выбранные заметки
web-library-1-note-selectionnee = Выбрана 1 заметка
web-library-notes-selectionnees-2 =
    { $count ->
        [one] Выбрана { $count } заметка
        [few] Выбрано { $count } заметки
        [many] Выбрано { $count } заметок
       *[other] Выбрано { $count } заметки
    }
web-library-tout-selectionner-deselectionner = Выбрать все / снять выбор
web-library-favori = Избранное
web-library-deplacer = Переместить
web-library-exporter = Экспортировать
web-library-decroissant = по убыванию
web-library-trier = Сортировать по
web-library-nouveau-tableau-blanc = Новая доска
web-library-nouvelle-note-avec-papier = Новая заметка с бумагой…
web-library-importer = Импортировать…
web-library-ouvrir = Открыть
web-library-retirer-favoris = Убрать из избранного
web-library-ajouter-favoris = Добавить в избранное
web-library-deplacer-2 = Переместить…
web-library-creer = Создать
web-library-dossier = Папка
web-library-sujet = Предмет
web-library-separateur-2 = Разделитель
web-library-profondeur-maximale-atteinte-6 = Достигнута максимальная вложенность (6 уровней).
web-library-nouveau-sous-dossier = Новая вложенная папка
web-library-nouvelle-note-ici = Новая заметка здесь
web-library-modifier-couleur-emoji = Изменить (цвет, эмодзи)…
web-library-importer-ici = Импортировать сюда…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note открыт в другой вкладке: эта вкладка доступна только для чтения.
web-app-utiliser-ici = Использовать здесь
web-app-enregistrement-impossible = Не удаётся сохранить: { $e }
web-app-nouvelle-version-encre-prete = Готова новая версия Dowze Note.
web-app-mettre-jour = Обновить
web-app-bienvenue-encre = Добро пожаловать в Dowze Note
web-app-prenez-notes-manuscrites-annotez = Делайте рукописные заметки, комментируйте PDF и находите всё, даже без сети.
web-app-ecriture-fluide-stylet-souris = Плавное письмо стилусом, мышью или пальцем
web-app-import-pdf-images-notes = Импорт PDF, изображений и заметок .ntb / .note
web-app-notes-restent-cet-appareil = Ваши заметки остаются на этом устройстве (учётная запись не нужна)
web-app-commencer = Начать
web-app-comptes-synchronisation-arriveront-avec = Войдите в учётную запись Dowze Note в настройках, чтобы синхронизировать заметки.
web-app-deposez-importer-pdf-images = Перетащите сюда для импорта (PDF, изображения, .ntb, .note)

# web : pages
web-pages-vierge = Чистый лист
web-pages-lignes = В линейку
web-pages-carreaux = В клетку
web-pages-points = В точку
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = Страница { $v0 }
web-pages-page-pdf = , страница PDF { $p }
web-pages-page-affichee = , показана страница
web-pages-pages = Страницы
web-pages-fermer-gestionnaire-pages = Закрыть менеджер страниц
web-pages-pages-note-alt-fleches = Страницы заметки (Alt + стрелки — переместить)
web-pages-pdf-p = PDF с. { $p }
web-pages-retirer-signet-page = Удалить закладку со страницы { $v0 }
web-pages-ajouter-signet-page = Добавить закладку на страницу { $v0 }
web-pages-faire-pivoter-page = Повернуть страницу { $v0 }
web-pages-inserer-page-apres-page = Вставить страницу после страницы { $v0 }
web-pages-inserer-page-apres = Вставить страницу после
web-pages-dupliquer-page = Дублировать страницу { $v0 }
web-pages-supprimer-page = Удалить страницу { $v0 }
web-pages-page-supprimee-z-annuler = Страница удалена (⌘Z — отменить).
web-pages-ajouter-page = Добавить страницу
web-pages-modele = Шаблон…
web-pages-papier = Бумага…
web-pages-papier-page = Бумага страницы
web-pages-papier-2 = Бумага
web-pages-format = Формат
web-pages-appliquer-toutes-pages = Применить ко всем страницам
web-pages-utiliser-nouvelles-notes = Использовать для новых заметок
web-pages-creer-note = Создать заметку

# web : settings
web-settings-cours-reunions-venir-note = Предстоящие занятия и встречи, готовая заметка для каждого, напоминания, импорт учебной программы.
web-settings-ouvrir-calendrier = Открыть календарь
web-settings-archive-bibliotheque = Архив библиотеки
web-settings-toutes-notes-ntb-dossiers = Все заметки (.ntb), папки и записи в одном zip-файле; при восстановлении существующие заметки сохраняются.
web-settings-exporter-bibliotheque = Экспортировать библиотеку
web-settings-restaurer-archive = Восстановить из архива…
web-settings-theme = Тема
web-settings-clair = Светлая
web-settings-sombre = Тёмная
web-settings-systeme = Системная
web-settings-papier-nouvelles-notes = Бумага для новых заметок
web-settings-format-pages = Формат страниц
web-settings-titre-date = Название с датой
web-settings-note-13-nov-2026 = «Заметка от 13 нояб. 2026 г.» вместо «Заметка без названия».
web-settings-bibliotheque-cote-note = Библиотека рядом с заметкой
web-settings-grand-ecran = На больших экранах.
web-settings-formes-parfaites = Идеальные фигуры
web-settings-tracer-puis-maintenir-forme = Нарисуйте и задержите: фигура будет перерисована.
web-settings-lignes-droites = Прямые линии
web-settings-tracer-puis-maintenir-redresse = Нарисуйте и задержите, чтобы выпрямить штрих.
web-settings-prediction-trait = Предсказание штриха
web-settings-reduit-retard-percu-encre = Уменьшает заметную задержку штриха за кончиком.
web-settings-ecrire-avec-souris-ou = Писать мышью или пальцем
web-settings-sinon-seul-stylet-ecrit = Иначе пишет только стилус, а мышь и палец прокручивают.
web-settings-stabilisation-defaut = Стабилизация по умолчанию
web-settings-aucune = Нет
web-settings-faible = Слабая
web-settings-moyenne = Средняя
web-settings-forte = Сильная
web-settings-affichage-notes = Вид заметок
web-settings-grille = Сетка
web-settings-liste = Список
web-settings-effacer = Стереть
web-settings-notes-supprimees-restent-30 = Удалённые заметки хранятся 30 дней в «Недавно удалённых», затем стираются.
web-settings-1-note-trouve-actuellement = Сейчас там 1 заметка.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] Сейчас там { $n } заметка.
        [few] Сейчас там { $n } заметки.
        [many] Сейчас там { $n } заметок.
       *[other] Сейчас там { $n } заметки.
    }
web-settings-ouvrir-supprimees-recemment = Открыть «Недавно удалённые»
web-settings-sections-reglages = Разделы настроек
web-settings-fermer-reglages = Закрыть настройки
web-settings-stockage = Хранилище
web-settings-utilise-mo-go-disponibles = Использовано: { $v0 } МБ из { $v1 } ГБ доступных.
web-settings-stockage-persistant-accorde-navigateur = Постоянное хранилище предоставлено: браузер не сотрёт его, чтобы освободить место.
web-settings-stockage-persistant-non-accorde = Постоянное хранилище не предоставлено: установите Dowze Note (PWA), чтобы запросить снова.
web-settings-hayro-web-worker = hayro, в Web Worker
web-settings-encre-web = Dowze Note { $v0 } (веб)
web-settings-coquille-dioxus-web-canevas = Веб-оболочка Dioxus, холст nb-render (wgpu), текст nb-text, PDF nb-pdf ({ $pdf }), хранилище nb-store (IndexedDB).
web-settings-mesures-session = Измерения сеанса: { $lat }
web-settings-licences = Лицензии
web-settings-icones-lucide-isc-polices = Значки Lucide (ISC). Шрифты Inter, JetBrains Mono, Noto Sans Arabic и Hebrew (SIL OFL 1.1). Движки: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = Синхронизация работает только во вкладке, где Dowze Note открыт для редактирования.
web-settings-statut = Состояние
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } операция ожидает отправки
        [few] { $pending_ops } операции ожидают отправки
        [many] { $pending_ops } операций ожидают отправки
       *[other] { $pending_ops } операции ожидают отправки
    }
web-settings-presents = В сети:{" "}
web-settings-serveur = Сервер
web-settings-jeton-acces = Токен доступа
web-settings-synchronisation-desactivee = Синхронизация выключена
web-settings-synchronisation-configuree = Синхронизация настроена
web-settings-desactiver = Выключить
web-settings-compte-encre = Учётная запись Dowze Note
web-settings-compte = Учётная запись
web-settings-apparence = Оформление
web-settings-editeur-notes = Редактор заметок
web-settings-ecriture-dessin = Рукописный ввод и рисование
web-settings-synchronisation = Синхронизация
web-settings-supprimees-recemment = Недавно удалённые
web-settings-propos = О программе
web-settings-serveur-notes-compte-apparaissent = Сервер { $srv } · заметки учётной записи появляются в библиотеке и синхронизируются при открытии.
web-settings-mode-local = Локальный режим
web-settings-encre-fonctionne-sans-compte = Dowze Note работает без учётной записи: заметки сохраняются в этом браузере (IndexedDB) и доступны без сети.
web-settings-lien-connexion-envoye-adresse = Ссылка для входа будет отправлена на ваш адрес; откройте её в этом браузере. Затем синхронизация включится сама.
web-settings-envoi-lien-impossible = Не удаётся отправить ссылку

# web : study
web-study-cartes-importees = Карточки импортированы
web-study-revision = Повторение
web-study-revision-2 = Повторение · { $deck_name }
web-study-terminer-seance = Завершить сеанс
web-study-revisee-restante = Повторено: { $done } · осталось: { $remaining }
web-study-seance-terminee-bravo = Сеанс завершён. Отлично!
web-study-afficher-reponse-espace = Показать ответ (пробел)
web-study-difficulte = Сложность
web-study-revoir = Снова
web-study-difficile = Трудно
web-study-correct = Хорошо
web-study-facile = Легко
web-study-fermer-cartes-etude = Закрыть карточки для учёбы
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } карточка
        [few] { $cards } карточки
        [many] { $cards } карточек
       *[other] { $cards } карточки
    } · новых: { $new } · изучаемых: { $learning } · к повторению: { $review }
web-study-aucun-paquet-note = В этой заметке нет колод.
web-study-nouveau-paquet = Новая колода
web-study-nom-nouveau-paquet = Название новой колоды
web-study-retour-paquets = Назад к колодам
web-study-reactiver = Возобновить
web-study-suspendre = Приостановить
web-study-reactiver-carte = Возобновить карточку
web-study-suspendre-carte = Приостановить карточку
web-study-supprimer-carte = Удалить карточку
web-study-recto = Лицевая сторона
web-study-recto-nouvelle-carte = Лицевая сторона новой карточки
web-study-verso = Оборотная сторона
web-study-verso-nouvelle-carte = Оборотная сторона новой карточки
web-study-ajouter-carte = Добавить карточку
web-study-exporter-csv = Экспортировать в CSV
web-study-supprimer-paquet = Удалить колоду

# web : toolbox
web-toolbox-boite-outils = Панель инструментов
web-toolbox-annuler-z = Отменить (⌘Z)
web-toolbox-retablir-z = Повторить (⇧⌘Z)
web-toolbox-retablir = Повторить
web-toolbox-couleur-prise = Выбран цвет: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Пипетка: коснитесь цвета на странице.
web-toolbox-touchez-page-creer-zone = Коснитесь страницы, чтобы создать текстовое поле. Коснитесь существующего поля, чтобы изменить его.
web-toolbox-reglages = Настройки: { $label }
web-toolbox-couleurs = Цвета
web-toolbox-couleurs-recentes = Недавние цвета
web-toolbox-palette-compacte = Компактная палитра
web-toolbox-plus-couleurs = Больше цветов
web-toolbox-palette-etendue = Расширенная палитра
web-toolbox-palette = Палитра
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Недопустимый шестнадцатеричный код (6 символов).
web-toolbox-pipette = Пипетка
web-toolbox-pipette-prendre-couleur = Пипетка: выбрать цвет
web-toolbox-epaisseur = Толщина
web-toolbox-cran = Шаг { $step_label }
web-toolbox-style = Стиль
web-toolbox-style-trait = Стиль штриха
web-toolbox-pression = Нажим
web-toolbox-fixe = Фиксированная
web-toolbox-tirets = Пунктир
web-toolbox-stabilisation = Стабилизация
web-toolbox-plateau-styles = Лоток стилей
web-toolbox-plateau = Лоток
web-toolbox-style-deja-present-ou = Стиль уже есть или лоток заполнен (8).
web-toolbox-retirer-style = Убрать стиль { $v0 }
web-toolbox-type-gomme = Тип ластика
web-toolbox-trait-entier = Весь штрих
web-toolbox-partielle = Частично
web-toolbox-taille = Размер
web-toolbox-cran-12 = Шаг { $v0 } из 12
web-toolbox-mode-selection = Режим выделения
web-toolbox-main-levee = Произвольно
web-toolbox-rectangle = Прямоугольник
web-toolbox-entourez-objets-puis-glissez = Обведите объекты, затем перетащите их за внутреннюю область.
web-toolbox-forme = Фигура
web-toolbox-remplissage = Заливка
web-toolbox-astuce-avec-stylo-tracez = Совет: нарисуйте фигуру пером и задержите, чтобы сделать её идеальной.
web-toolbox-image-ou-pdf = Изображение или PDF…
web-settings-langue = Язык
web-settings-langue-navigateur = Язык браузера

# web : live
web-live-transcription-direct = Расшифровка в реальном времени
web-live-en-direct = В эфире
web-live-connexion = Подключение к расшифровке в реальном времени…
web-live-interrompue = Расшифровка в реальном времени прервана ({ $reason })
web-live-enregistree =
    Расшифровка в реальном времени сохранена ({ $n ->
        [one] { $n } сегмент
        [few] { $n } сегмента
        [many] { $n } сегментов
       *[other] { $n } сегмента
    }).

## Оболочка для компьютера (apps/dowze-note-desktop), ключи `desktop-<module>-…`; подписка (экран 43).
desktop-billing-per-month = / месяц
desktop-billing-per-year = / год
desktop-billing-price-at-checkout = Цена будет показана при оплате
desktop-billing-link-unknown = Неизвестная ссылка на оплату.
desktop-billing-browser-opened = Страница оплаты открыта в браузере.
desktop-billing-error-other = Не удалось совершить покупку ({ $code }).
desktop-billing-hidden = Эта функция отключена вашей организацией.
desktop-billing-quota-title = Лимит достигнут
desktop-billing-upgrade-body = Выберите подходящий тариф: оплата проходит в браузере, а тариф активируется, как только вы вернётесь.
desktop-billing-free-desc = Базовые функции, редактируемых заметок: { $limit }, без синхронизации и автоматического резервного копирования.
desktop-billing-free-desc-unlimited = Ограниченный доступ к расширенным функциям.
desktop-billing-opening-checkout = Открытие оплаты…
desktop-billing-verifying = Проверка покупки…
desktop-billing-refreshing = Обновление тарифа…
desktop-billing-bullets-notes = Неограниченное число заметок | Синхронизация и резервное копирование | Поиск по рукописному тексту
desktop-billing-bullets-study = Всё из тарифа «Заметки» | Сводки, тесты и карточки ИИ | Расшифровка записей
desktop-billing-bullets-study-max = Всё из тарифа «Учёба» | Без месячного лимита ИИ | Расшифровка в реальном времени | Чат со всей библиотекой
desktop-billing-welcome-notes = Теперь ваши заметки не ограничены, синхронизируются и резервно копируются.
desktop-billing-welcome-study = Сводки, тесты, карточки и расшифровки готовы: откройте заметку, чтобы начать.
desktop-billing-welcome-study-max = Весь ИИ Dowze Note без месячного лимита, включая расшифровку в реальном времени.
desktop-billing-welcome-generic = Новый тариф активен на всех ваших устройствах.
desktop-billing-cap-generic = Эта функция не входит в ваш текущий тариф.
desktop-billing-cap-ai-chat = Чат с заметками входит в тарифы «Учёба».
desktop-billing-cap-ai-summaries = Сводки ИИ входят в тарифы «Учёба».
desktop-billing-cap-ai-study = Тесты и карточки ИИ входят в тарифы «Учёба».
desktop-billing-cap-ai-realtime-notes = «Дополнить мои заметки» входит в тарифы «Учёба».
desktop-billing-cap-live-transcription = Расшифровка в реальном времени входит в тариф «Учёба Max».
desktop-billing-cap-youtube-import = Обучение по видео YouTube входит в тарифы «Учёба».
desktop-billing-cap-link-sharing = Для доступа по ссылке нужен платный тариф.
desktop-billing-cap-live-collaboration = Для совместной работы в реальном времени нужен платный тариф.

# web : a11y (специальные возможности, этап 7)
web-a11y-aller-contenu = Перейти к содержимому
web-a11y-editeur-note = Редактор заметки
web-a11y-plan-note = Структура заметки
web-a11y-texte-note = Текст заметки
web-a11y-page = Страница { $n }
web-a11y-page-courante = (текущая страница)
web-a11y-page-pdf = (страница PDF)
web-a11y-page-signet = (в закладках)
web-a11y-aller-page = Показать эту страницу
web-a11y-traits =
    { $n ->
        [one] { $n } рукописный штрих.
        [few] { $n } рукописных штриха.
        [many] { $n } рукописных штрихов.
       *[other] { $n } рукописного штриха.
    }
web-a11y-ecriture-reconnue = Распознанный рукописный текст:
web-a11y-ecriture-non-reconnue = Рукописный текст ещё не распознан (Настройки → Рукописный ввод и рисование → Распознавание).
web-a11y-ajouter-bloc-texte = Добавить текстовый блок
web-a11y-bloc-texte-ajoute = Текстовый блок добавлен: введите текст, Esc — завершить.
web-a11y-modifier = Изменить
web-a11y-modifier-bloc = Изменить — { $text }
web-a11y-objets-page = Объекты на странице
web-a11y-objet-texte = Текстовый блок: { $text }
web-a11y-objet-image = Изображение
web-a11y-objet-forme = Фигура
web-a11y-objet-formule = Формула: { $latex }
web-a11y-objet-tableau = Таблица
web-a11y-objet-enregistrement = Аудиозапись
web-a11y-objet-selectionne = Объект выбран на холсте.
web-a11y-sans-titre = Без названия
web-a11y-resume-note = Заметка «{ $title }», { $pages ->
        [one] { $pages } страница
        [few] { $pages } страницы
        [many] { $pages } страниц
       *[other] { $pages } страницы
    }, показана страница { $page }; { $strokes ->
        [one] { $strokes } штрих
        [few] { $strokes } штриха
        [many] { $strokes } штрихов
       *[other] { $strokes } штриха
    }, { $objects ->
        [one] { $objects } объект
        [few] { $objects } объекта
        [many] { $objects } объектов
       *[other] { $objects } объекта
    }. Нажмите Tab, чтобы перейти к структуре заметки: она зачитывает текст и перечисляет объекты.
web-a11y-synchronisation = Синхронизация: { $status }
web-a11y-synchronisation-erreur = Ошибка синхронизации: { $error }
web-a11y-enregistrement-demarre = Запись начата
web-a11y-enregistrement-pause = Запись приостановлена
web-a11y-enregistrement-arrete = Запись остановлена
web-a11y-raccourcis-clavier = Сочетания клавиш
web-a11y-raccourcis-general = Общие
web-a11y-raccourcis-editeur = Редактор
web-a11y-raccourcis-audio = Аудио
web-a11y-raccourcis-lettres-canevas = Однобуквенные сочетания (инструменты) работают, только когда фокус на холсте.
web-a11y-raccourci-nouvelle-note = Новая заметка
web-a11y-raccourci-ouvrir-note = Открыть заметку
web-a11y-raccourci-rechercher = Поиск (в библиотеке или заметке)
web-a11y-raccourci-reglages = Настройки
web-a11y-raccourci-aide = Этот список сочетаний клавиш
web-a11y-raccourci-echap = Закрыть диалог, меню или снять выделение
web-a11y-raccourci-tab = Перейти к следующему или предыдущему элементу управления
web-a11y-raccourci-fleches-barres = Перемещение по панели инструментов или меню
web-a11y-raccourci-annuler = Отменить · повторить
web-a11y-raccourci-tout-selectionner = Выбрать всё на странице
web-a11y-raccourci-copier = Копировать · вырезать · вставить
web-a11y-raccourci-dupliquer = Дублировать выделенное
web-a11y-raccourci-grouper = Сгруппировать · разгруппировать
web-a11y-raccourci-outil-numero = Выбрать инструмент на панели по его позиции
web-a11y-raccourci-zoom = Увеличить · уменьшить · 100 %
web-a11y-raccourci-imprimer = Печать · презентация
web-a11y-raccourci-pages = Предыдущая · следующая страница
web-a11y-raccourci-defiler = Прокрутить заметку (холст)
web-a11y-raccourci-supprimer = Удалить выделенное
web-a11y-raccourci-espace = Удерживайте, чтобы перемещать вид
web-a11y-raccourci-lettres = Инструменты: перо, маркер, ластик, текст…
web-a11y-raccourci-enregistrer = Начать · остановить запись
web-a11y-raccourci-lecture = Воспроизвести · пауза
web-a11y-raccourci-sauter = Назад · вперёд на 10 с
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Пробел
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down
## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Общий язык
desktop-recognize-ecriture-reconnaissance = Рукописный текст и распознавание
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = Распознавание рукописного текста не входит в эту версию.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Нет движка рукописного текста: скачайте модель PP-OCRv5 ниже.
desktop-recognize-langue-ecriture = ЯЗЫК РУКОПИСНОГО ТЕКСТА
desktop-recognize-defaut = По умолчанию
desktop-recognize-convertir-formules-latex = Преобразовывать формулы в LaTeX
desktop-recognize-indexer-ecriture-documents = Индексировать рукописный текст и документы
desktop-recognize-indexation-tourne-repos-rend-ecriture = Индексация выполняется, пока приложение простаивает, и делает доступными для поиска рукописный текст, отсканированные PDF и изображения.
desktop-recognize-modeles = МОДЕЛИ
desktop-recognize-telecharges-demande-cache-encre-jamais = Скачиваются по запросу в кэш Dowze Note; никогда не входят в состав приложения.
desktop-recognize-installe = Установлено
desktop-recognize-modele-installe = Модель установлена.
desktop-recognize-nouveau-graphe = Новый график
desktop-recognize-modifier-graphe = Изменить график
desktop-recognize-fonctions = ФУНКЦИИ
desktop-recognize-bornes = ДИАПАЗОНЫ
desktop-recognize-axe-x-automatique = Автоматическая ось x
desktop-recognize-x = x от / до
desktop-recognize-axe-y-automatique = Автоматическая ось y
desktop-recognize-y = y от / до
desktop-recognize-affichage = ОТОБРАЖЕНИЕ
desktop-recognize-courbes-seules-sans-axes = Только кривые (без осей)
desktop-recognize-axe-x = Ось x
desktop-recognize-etiquette = подпись
desktop-recognize-axe-y = Ось y
desktop-recognize-apercu = ПРЕДПРОСМОТР
desktop-recognize-apercu-graphe = Предпросмотр графика
desktop-recognize-points-remarquables = ХАРАКТЕРНЫЕ ТОЧКИ
desktop-learn-passez-offre-superieure-continuer = Чтобы продолжить, перейдите на более высокий тариф.
desktop-learn-fonction-non-incluse-offre = Не входит в ваш тариф.
desktop-learn-fermer-etude = Закрыть учёбу
desktop-learn-fonctions-etude-ia-passent-serveur = Функции учёбы с ИИ работают через сервер Dowze Note. Укажите его адрес в разделе Настройки › Синхронизация.
desktop-learn-ouvrir-reglages = Открыть настройки
desktop-learn-bonne-reponse = , верный ответ
desktop-learn-reponse-incorrecte = , неверный ответ
desktop-learn-explication-cours = Объяснение…
desktop-learn-explication = ОБЪЯСНЕНИЕ
desktop-learn-precedent = Назад
desktop-learn-continuer = Продолжить
desktop-learn-parfait = Отлично!
desktop-learn-bien-joue = Молодец!
desktop-learn-continuez-reviser = Продолжайте заниматься
desktop-learn-resume-note-ses-points-cles = Сводка заметки, её ключевые моменты и задачи.
desktop-learn-points-cles = КЛЮЧЕВЫЕ МОМЕНТЫ
desktop-learn-faire = ЗАДАЧИ
desktop-learn-questions-choix-multiple-vous-tester = Вопросы с выбором ответа для самопроверки (не менее 250 слов).
desktop-learn-fiches-recto-verso-generees-depuis = Двусторонние карточки, созданные по заметке и добавленные в её карточки для учёбы.
desktop-learn-ouvrir-cartes-etude = Открыть карточки для учёбы
desktop-learn-reunit-notes-transcription-enregistrement-notes = Объединяет ваши заметки и расшифровку записи в полные заметки; ваш собственный текст остаётся жирным.
desktop-learn-completer = Дополнить
desktop-learn-discuter-avec-notes = Чат с заметками
desktop-learn-posez-question-note-toute-bibliotheque = Задайте вопрос об этой заметке или обо всей библиотеке.
desktop-learn-cours = Выполняется…
desktop-learn-renvoyer = Отправить снова
desktop-learn-discussion = Чат
desktop-learn-conversations = Беседы
desktop-learn-fermer-discussion = Закрыть чат
desktop-learn-discussion-passe-serveur-encre-indiquez = Чат работает через сервер Dowze Note. Укажите его адрес в разделе Настройки › Синхронизация.
desktop-learn-aucune-conversation = Нет бесед.
desktop-learn-supprimer-conversation = Удалить беседу
desktop-learn-posez-question-toute-bibliotheque = Задайте вопрос обо всей библиотеке.
desktop-learn-posez-question-note = Задайте вопрос об этой заметке.
desktop-learn-assistant-repond-partir-notes-demande = Ассистент отвечает на основе ваших заметок и спрашивает разрешения, прежде чем что-либо делать.
desktop-learn-limite-usage-ia-atteinte = Достигнут лимит использования ИИ
desktop-learn-quota-discussions-epuise-periode = Вы исчерпали лимит чата на этот период.
desktop-learn-envoi-cours = , отправляется
desktop-learn-echec = , ошибка
desktop-learn-envoi = Отправка…
desktop-learn-joindre-image-4-plus = Прикрепить изображение (до 4)
desktop-learn-limite-usage-atteinte = Достигнут лимит использования
desktop-learn-demandez-notes = Спросите свои заметки…
desktop-learn-arreter-reponse = Остановить ответ
desktop-library-modifier-dossier = Изменить папку…
desktop-library-inserer-dossier = Вставить папку
desktop-library-inserer-sujet = Вставить предмет
desktop-library-barre-laterale-bibliotheque = Боковая панель библиотеки
desktop-library-favorite = , в избранном
desktop-library-deplacer-vers = Переместить в…
desktop-library-exporter = Экспортировать…
desktop-library-terminer-selection = Завершить выбор
desktop-library-discuter-avec-toute-bibliotheque = Чат со всей библиотекой
desktop-library-nouvelle-note-avec-enregistrement = Новая заметка с записью
desktop-library-nouveau = Создать
desktop-library-nouvelle-note-depuis-modele = Новая заметка из шаблона…
desktop-library-importer-fichier = Импортировать файл
desktop-library-notes-sont-supprimees-definitivement-apres = Заметки удаляются безвозвратно через 30 дней.
desktop-library-vider-corbeille = Очистить корзину
desktop-library-dossiers = ПАПКИ
desktop-library-aucune-note-selectionnee = Заметки не выбраны
desktop-library-tout-deselectionner = Снять выбор со всех
desktop-library-ordre-croissant = По возрастанию
desktop-library-ordre-decroissant = По убыванию
desktop-audio-extra-niveau-micro = Уровень микрофона
desktop-audio-extra-niveau-son-ordinateur = Уровень звука компьютера
desktop-audio-extra-enregistrer = ЗАПИСЬ
desktop-audio-extra-micro = Микрофон
desktop-audio-extra-son-ordinateur = Звук компьютера
desktop-audio-extra-visioconference-video = Видеозвонок, видео
desktop-audio-extra-micro-ordinateur = Микрофон + компьютер
desktop-audio-extra-reunion-voix-celle-autres = Встреча: ваш голос и голоса остальных
desktop-audio-extra-acces-son-ordinateur-refuse = Доступ к звуку компьютера запрещён.
desktop-audio-extra-ouvrir-reglages-systeme = Открыть Системные настройки
desktop-audio-extra-sources = ИСТОЧНИКИ
desktop-audio-extra-ordinateur = Компьютер
desktop-audio-extra-gain-micro = Усиление микрофона
desktop-audio-extra-gain-ordinateur = Усиление компьютера
desktop-audio-extra-gain-son-ordinateur = Усиление звука компьютера
desktop-audio-extra-j-utilise-ecouteurs = Я в наушниках
desktop-audio-extra-voix-n-jamais-attenuee = Ваш голос никогда не приглушается.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Без наушников микрофон приглушается, пока компьютер воспроизводит звук (чтобы не было эха).
desktop-audio-extra-pret = , готово
desktop-audio-extra-equilibre = сбалансированная
desktop-audio-extra-precis = точная
desktop-audio-extra-pret-utilise = Готово · используется
desktop-audio-extra-modeles-transcription = Модели расшифровки
desktop-audio-extra-transcription-se-fait-cet-ordinateur = Расшифровка выполняется на этом компьютере. Модели скачиваются при первом использовании в кэш Dowze Note (и никуда не отправляются); чем больше модель, тем она точнее и медленнее.
desktop-audio-extra-transcrit = Расшифровано
desktop-audio-extra-transcription-indisponible-version = Расшифровка недоступна в этой версии.
desktop-audio-extra-modeles = Модели…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = На этом устройстве нет движка: расшифровка выполняется на сервере.
desktop-audio-extra-direct = В ЭФИРЕ
desktop-audio-extra-transcription-direct-interrompue = Расшифровка в реальном времени остановлена
desktop-audio-extra-aucun-passage-trouve = Фрагменты не найдены.
desktop-audio-extra-aucun-enregistrement-transcrire-note = В этой заметке нет записей для расшифровки.
desktop-audio-extra-relancer = Повторить
desktop-settings-language = Язык
desktop-settings-language-hint = Язык интерфейса сразу применяется ко всем окнам.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Инструменты панели
desktop-app-outils-masques = СКРЫТЫЕ ИНСТРУМЕНТЫ
desktop-app-titre-dossier = Название папки
desktop-app-emoji = Эмодзи
desktop-app-facultatif-remplace-couleur = (необязательно, заменяет цвет)
desktop-app-papier-format = Бумага и размер
desktop-app-page-courante = Текущая страница
desktop-app-passer-tableau-blanc = Перейти на доску?
desktop-app-contenu-suivra-marges-limites-pages = Содержимое будет следовать полям и границам страниц. Всё, что выходит за них, будет скрыто, но его можно восстановить.
desktop-app-limites-page-disparaissent-contenu-peut = Границы страниц исчезнут. Содержимое может немного переместиться; ничего не потеряется.
desktop-app-note-devient-surface-infinie = Заметка станет бесконечным холстом.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Перетаскивайте маркер, чтобы изменить порядок. Дублируйте ручку, чтобы сохранить две настройки; скройте редко используемые инструменты. ⌘1…⌘9 следуют этому порядку.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Заметка Dowze Note / Notability (.ntb)
desktop-app-images-png = Изображения PNG
desktop-app-images-jpeg = Изображения JPEG
desktop-app-texte-note-zones-corps-tableaux = Текст заметки (блоки, основной текст, таблицы, формулы)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Найти заметку…
desktop-app-ouvrir-ici = Открыть здесь
desktop-app-ajouter-page-depuis-modele = Добавить страницу из шаблона
desktop-app-format-celui-reglages = Размер: как в настройках
desktop-app-connexion-reussie = Подключено
desktop-app-demande-refusee = Запрос отклонён
desktop-app-application-non-verifiee-n-autorisez = Непроверенное приложение: разрешайте доступ, только если доверяете ему.
desktop-app-creer-notes-accorde = Создавать заметки (разрешено)
desktop-app-ne-pourra-rien-creer-modifier = Не сможет ничего создавать, изменять или удалять
desktop-app-autoriser-aussi-creation-notes = Также разрешить создание заметок
desktop-app-annuler-revenir-arriere = Отменить и вернуться
desktop-app-signalement-aide-ameliorer-reponses-ia = Ваша жалоба помогает улучшать ответы ИИ. Фрагмент ответа отправляется на проверку.
desktop-app-motif = ПРИЧИНА
desktop-app-commentaire-facultatif = Комментарий (необязательно)
desktop-app-importer-video-youtube = Импортировать видео YouTube
desktop-app-encre-cree-note-avec-transcription = Dowze Note создаёт заметку с расшифровкой видео и отметками времени (если доступны субтитры).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Импортировать
desktop-app-audio-transcription = Аудио и расшифровка
desktop-app-ia-apps-ia = ИИ и приложения ИИ
desktop-app-afficher-bibliotheque-cote-editeur = Показывать библиотеку рядом с редактором
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Распознавание фигур (нарисуйте и удерживайте)
desktop-app-ecrire-avec-souris-trackpad-sinon = Писать мышью или трекпадом (иначе — прокрутка)
desktop-app-titre-defaut-date = Название по умолчанию с датой
desktop-app-tri = Сортировка
desktop-app-archive = Архив
desktop-app-toute-bibliotheque-fichier-zip-notes = Вся библиотека в одном файле .zip (заметки .ntb, папки, записи, повторения), который можно восстановить здесь или на другом устройстве. Уже существующая заметка восстанавливается как копия.
desktop-app-audio-indisponible-cet-ordinateur = Аудио недоступно на этом компьютере.
desktop-app-transcription = РАСШИФРОВКА
desktop-app-sous-titres-direct-pendant-enregistrement = Субтитры в реальном времени во время записи
desktop-app-modeles-telecharges-premier-usage-cache = Модели (скачиваются в кэш Dowze Note при первом использовании)
desktop-app-desactivee-defaut-notes-restent-cet = По умолчанию выключено: заметки остаются на этом устройстве, пока не указан сервер.
desktop-app-adresse-serveur = Адрес сервера
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (пусто = выключено)
desktop-app-jeton = Токен
desktop-app-presents-note = Сейчас в этой заметке
desktop-app-demarrage = Запуск
desktop-app-ouvrir-encre-ouverture-session = Открывать Dowze Note при входе в систему
desktop-app-icone-barre-menus-reunions-enregistrement = Значок в строке меню (встречи, запись)
desktop-app-sans-icone-encre-ne-s = Без значка Dowze Note не открывается при входе в систему и завершает работу вместе с последним окном.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Не давать компьютеру засыпать во время записи
desktop-app-mises-jour = Обновления
desktop-app-canal = Канал
desktop-app-stable = Стабильный
desktop-app-beta = Бета
desktop-app-rechercher-mises-jour = Проверить обновления
desktop-app-redemarrer-mettre-jour = Перезапустить для обновления
desktop-app-services-systeme-inactifs-session-captures = Системные службы отключены в этом сеансе (снимки экрана или тесты).
desktop-app-ia = ИИ
desktop-app-fonctions-ia-passent-serveur-encre = Функции ИИ работают через сервер Dowze Note: укажите его адрес в разделе «Синхронизация».
desktop-app-apps-ia = Приложения ИИ
desktop-app-apps-ia-peuvent-chercher-lire = Приложения ИИ могут искать и читать ваши заметки, но не изменять их.
desktop-app-revoquer = Отозвать
desktop-app-aucune-app-connectee = Нет подключённых приложений.
desktop-app-autoriser-app-lien-encre-mcp = Разрешить приложение (ссылка dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Показать удалённые заметки
desktop-app-prise-notes-manuscrites-icones-lucide = Рукописные заметки. Значки Lucide (лицензия ISC).
desktop-app-fichier = Файл
desktop-app-imprimer = Печать…
desktop-app-exporter-pages-images = Экспортировать страницы как изображения…
desktop-app-importer-video-youtube-2 = Импортировать видео YouTube…
desktop-app-convertir-document-office-serveur = Преобразовать документ Office (сервер)…
desktop-app-reglages = Настройки…
desktop-app-fermer-fenetre = Закрыть окно
desktop-app-edition = Правка
desktop-app-taille-reelle = Фактический размер
desktop-app-etude-ia = Учёба (ИИ)
desktop-app-basculer-clair-sombre = Светлая / тёмная тема
desktop-app-propos-encre = О программе Dowze Note
desktop-app-retourner-note = Вернуться к заметке
desktop-app-enregistrement-cours = Идёт запись
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = Перед закрытием окна запись будет остановлена и сохранена в заметке.
desktop-app-continuer-enregistrement = Продолжить запись
desktop-app-arreter-fermer = Остановить и закрыть
desktop-editor-retirer-plateau = Убрать из лотка
desktop-editor-autres-outils = Другие инструменты
desktop-editor-roue-chromatique-teinte-saturation = Цветовой круг: тон и насыщенность
desktop-editor-luminosite = Яркость
desktop-editor-roue = Круг
desktop-editor-pipette-prendre-couleur-page = Пипетка: взять цвет со страницы
desktop-editor-palette-14-teintes-5-nuances = Палитра: 14 тонов × 5 оттенков
desktop-editor-code-hexadecimal = Шестнадцатеричный код
desktop-editor-ajouter-plateau = Добавить в лоток
desktop-editor-cotes-polygone = Стороны многоугольника
desktop-editor-moins-cotes = Меньше сторон
desktop-editor-plus-cotes = Больше сторон
desktop-editor-image-cours-telechargement = Изображение скачивается
desktop-editor-chargement-page = Загрузка страницы…
desktop-editor-telechargement-image = Скачивание изображения…
desktop-editor-g = Ж
desktop-editor-i = К
desktop-editor-s = Ч
desktop-editor-b = S̶
desktop-editor-ligne = +строка
desktop-editor-ajouter-ligne-dessous = Добавить строку ниже
desktop-editor-col = +столб.
desktop-editor-ajouter-colonne-droite = Добавить столбец справа
desktop-editor-ligne-2 = −строка
desktop-editor-col-2 = −столб.
desktop-editor-ligne-tete = Строка заголовка
desktop-editor-avec-signet = , в закладках
desktop-editor-monter-page = Переместить страницу вверх
desktop-editor-descendre-page = Переместить страницу вниз
desktop-editor-dupliquer-page = Дублировать страницу
desktop-editor-pivoter-page = Повернуть страницу
desktop-editor-enregistrement-cours-ecriture = Запись сохраняется
desktop-editor-enregistrer-audio-r = Записать аудио (⌘R)
desktop-editor-mettre-pause-espace = Пауза (пробел)
desktop-editor-lire-audio-espace = Воспроизвести аудио (пробел)
desktop-editor-telechargement-enregistrement = Скачивание записи…
desktop-editor-mettre-pause = Пауза
desktop-editor-lire-audio = Воспроизвести аудио
desktop-editor-vitesse = СКОРОСТЬ
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Обычная
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = ЗВУК
desktop-editor-amplification-voix = Усиление голоса
desktop-editor-egaliseur-neutre = Нейтральный эквалайзер
desktop-editor-microphone = МИКРОФОН
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Нет записей. Кнопка «Записать» на верхней панели записывает звук, пока вы пишете; ваши штрихи будут с ним синхронизированы.
desktop-editor-monter = Переместить вверх
desktop-editor-descendre = Переместить вниз
desktop-editor-modifier-extrait = Изменить фрагмент
desktop-editor-rogner-faites-glisser-debut-fin = Обрезка: перетащите начало и конец.
desktop-editor-debut = Начало
desktop-editor-debut-extrait = Начало фрагмента
desktop-editor-fin = Конец
desktop-editor-fin-extrait = Конец фрагмента
desktop-editor-scinder-ici = Разделить здесь
desktop-editor-exporter-ogg = Экспорт в OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Объединить записи
desktop-editor-enregistrement-commence = Запись начнётся через
desktop-editor-demarrer-maintenant = Начать сейчас
desktop-editor-terminee = готово
desktop-editor-seance-terminee-cartes-reviendront-leur = Сеанс завершён. Карточки вернутся, когда придёт время их повторить.
desktop-editor-arreter-seance = Завершить сеанс
desktop-editor-paquets = КОЛОДЫ
desktop-editor-aucun-paquet-creez-importez-fichier = Нет колод. Создайте колоду или импортируйте файл TXT, CSV или Anki (.apkg).
desktop-editor-exporter-csv = Экспорт в CSV…
desktop-editor-reviser-paquet = Повторить эту колоду
desktop-editor-cartes = КАРТОЧКИ
desktop-editor-recto-terme-question = Лицевая сторона (термин, вопрос)
desktop-editor-verso-definition-reponse = Оборотная сторона (определение, ответ)
desktop-editor-barre-superieure-note = Верхняя панель заметки
desktop-editor-local = Локально
desktop-editor-changer-note-k = Сменить заметку (⌘K)
desktop-editor-vue-partagee-deux-notes = Разделённый режим (две заметки)
desktop-editor-intervertir-notes = Поменять заметки местами
desktop-editor-mode-concentration = Режим фокусировки (⌘.)
desktop-editor-statistiques-rendu = Статистика отрисовки
desktop-editor-partager-bientot-disponible = Поделиться (скоро)
desktop-editor-lecture-seule-acces-ecriture-note = Только чтение — доступ на запись к этой заметке отозван. Её можно читать, просматривать и копировать.
desktop-editor-separateur-vue-partagee = Разделитель разделённого режима
desktop-editor-navigateur-pages = Навигатор страниц
desktop-editor-page = Страница
desktop-editor-menu-selection = Меню выделения
desktop-editor-convertir-latex = Преобразовать в LaTeX
desktop-editor-convertir-graphe = Преобразовать в график
desktop-editor-recolorer = Перекрасить
desktop-editor-https = https://…
desktop-editor-adresse-lien = Адрес ссылки
desktop-editor-texte-affiche = Отображаемый текст
desktop-editor-texte-lien = Текст ссылки
desktop-editor-tout = Все
desktop-editor-nouvelle-formule = Новая формула
desktop-editor-latex-apercu-direct-page = LaTeX (предпросмотр на странице в реальном времени)
desktop-editor-source-latex-formule = Исходный код LaTeX формулы
desktop-editor-moins-lignes = Меньше строк
desktop-editor-plus-lignes = Больше строк
desktop-editor-colonnes = Столбцы
desktop-editor-moins-colonnes = Меньше столбцов
desktop-editor-plus-colonnes = Больше столбцов
desktop-editor-inserer-tableau = Вставить таблицу
desktop-editor-quitter-concentration-echap = Выйти из режима фокусировки (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Пипетка: нажмите на цвет, чтобы взять его (Esc — отмена)
desktop-editor-document-pdf = Документ PDF…
desktop-editor-image = Изображение…
desktop-editor-graphe = График…
desktop-editor-tableau = Таблица…
desktop-editor-formule = Формула…
desktop-editor-image-encre = Изображение в штрихи…
desktop-editor-page-depuis-modele = Страница из шаблона…
desktop-editor-autocollant = Стикер…
desktop-editor-reinitialiser-0 = Сбросить (⌘0)
desktop-editor-langue-ecriture = Язык рукописного текста…
desktop-editor-disposition = МАКЕТ
desktop-editor-completer-mes-notes-ia = Дополнить мои заметки (ИИ)
desktop-editor-imprimer-p = Печать… (⌘P)
desktop-editor-recopie-note-gauche = Дублирование: левая заметка
desktop-editor-recopie-note-droite = Дублирование: правая заметка
desktop-editor-reglages-application = Настройки приложения
desktop-calendar-ne-plus-me-prevenir-cet = Не напоминать об этом событии
desktop-calendar-me-prevenir-avant-cet-evenement = Напомнить перед этим событием
desktop-calendar-options-calendrier = Параметры календаря
desktop-calendar-plus-rien-prevu-aujourd-hui = На сегодня больше ничего не запланировано.
desktop-calendar-importer-syllabus = Импортировать учебную программу
desktop-calendar-mettre-jour-evenements = Обновить события…
desktop-calendar-cours-examens = Курсы и экзамены…
desktop-calendar-ajouter-evenement = Добавить событие…
desktop-calendar-connecter-calendrier = Подключить календарь…
desktop-calendar-note-cours-reunion-rappel-moment = Заметка для каждого занятия или встречи и напоминание, когда пора начинать запись.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google и Microsoft работают через ваш сервер Dowze Note: укажите его в разделе Настройки ▸ Синхронизация.
desktop-calendar-lien-ics = ССЫЛКА ICS
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Занятие по химии, встреча команды…
desktop-calendar-se-repete-chaque-semaine = Повторяется каждую неделю
desktop-calendar-date-aaaa-mm-jj = Дата (ГГГГ-ММ-ДД)
desktop-calendar-jours = Дни
desktop-calendar-heure-hh-mm = Время (ЧЧ:ММ)
desktop-calendar-duree-minutes = Длительность (минуты)
desktop-calendar-mettre-jour-evenements-2 = Обновить события
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Выберите, какие события показывать в разделе «Предстоящие» и о каких напоминать.
desktop-calendar-aucun-evenement-instant = Событий пока нет.
desktop-calendar-prevenir = Напоминать
desktop-calendar-supprimer-evenement = Удалить событие
desktop-calendar-enregistrer-modifications = Сохранить изменения
desktop-calendar-cours-examens-2 = Курсы и экзамены
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Нет курсов. Добавьте курс или импортируйте учебную программу.
desktop-calendar-ouvrir-dossier = Открыть папку
desktop-calendar-creer-dossier = Создать папку
desktop-calendar-supprimer-cours = Удалить курс
desktop-calendar-ajouter-examen = Добавить экзамен
desktop-calendar-ajouter-seances = Добавить занятия
desktop-calendar-modifier-date = Изменить дату
desktop-calendar-ajouter-date = Добавить дату
desktop-calendar-partiel-rendu-devoir = Промежуточный экзамен, сдача задания…
desktop-calendar-heure-facultative = Время (необязательно)
desktop-calendar-hh-mm = ЧЧ:ММ
desktop-calendar-modifier-seances = Изменить занятия
desktop-calendar-cours-magistral-td = Лекция, семинар…
desktop-calendar-debut-hh-mm = Начало (ЧЧ:ММ)
desktop-calendar-fin-hh-mm = Конец (ЧЧ:ММ)
desktop-calendar-lieu-facultatif = Место (необязательно)
desktop-calendar-verifier-cours = Проверить курс
desktop-calendar-import-syllabus = Импорт учебной программы
desktop-calendar-seances = ЗАНЯТИЯ
desktop-calendar-ajouter-seance = Добавить занятие
desktop-calendar-dates = ДАТЫ
desktop-calendar-cours-n-pas-pu-etre = Не удалось добавить курс. Повторите попытку.
desktop-calendar-ajout = Добавление…
desktop-calendar-encre-rappel = Dowze Note — напоминание
desktop-calendar-enregistrez-sa-note = Запишите его в соответствующую заметку.
desktop-billing-conseillee = Рекомендуется
desktop-billing-offre = Ваш тариф
desktop-billing-offre-geree-organisation-contactez-son = Вашим тарифом управляет ваша организация: чтобы перейти на более высокий тариф, обратитесь к её администратору.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Оплата открывается в браузере (безопасный платёж). Затем вы автоматически вернётесь в Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Подключите учётную запись Dowze Note (Настройки ▸ Синхронизация), чтобы сменить тариф.
desktop-billing-toujours-cours-paiement-bien-recu = Ещё обрабатывается: платёж получен, активация может занять минуту.
desktop-billing-instant-nous-confirmons-paiement = Минутку, подтверждаем ваш платёж.
desktop-billing-abonnement-lie-compte-encre-sans = Подписка привязана к вашей учётной записи Dowze Note. Без учётной записи (сервер не указан в разделе Настройки ▸ Синхронизация) Dowze Note работает на этом устройстве без ограничения числа заметок; для функций ИИ и синхронизации нужна учётная запись.
desktop-billing-offre-actuelle = ТЕКУЩИЙ ТАРИФ
desktop-billing-abonne = Подписка оформлена
desktop-billing-allez-plus-loin-avec-notes = Больше возможностей для ваших заметок
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Неограниченное число заметок, синхронизация, сводки, тесты и расшифровка — в зависимости от тарифа.
desktop-billing-code-essai = КОД ИЛИ ПРОБНЫЙ ПЕРИОД
desktop-billing-actualiser-mes-droits = Обновить мой тариф
desktop-billing-questions-frequentes = ЧАСТЫЕ ВОПРОСЫ
desktop-billing-abonnement-suit-compte-encre-connectez = • Подписка привязана к вашей учётной записи Dowze Note: войдите в ту же учётную запись на других устройствах.
desktop-billing-vous-avez-paye-mais-offre = • Оплатили, но тариф не изменился? Нажмите «Обновить мой тариф»; если не поможет, обратитесь в поддержку.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Переместить { $a }
desktop-app-dupliquer = Дублировать { $a }
desktop-app-masquer = Скрыть { $a }
desktop-app-ajouter = Добавить { $a }
desktop-app-papier = Бумага { $a }
desktop-app-exporter = Экспортировать «{ $a }»
desktop-app-ouverte = { " " }· открыта
desktop-app-modele = Шаблон { $a }, { $b }
desktop-app-connecter-encre = Подключить { $a } к Dowze Note
desktop-app-pourra = { $a } СМОЖЕТ:
desktop-app-autoriser = Разрешить { $a }
desktop-app-retournez-continuer = Вернитесь в { $a }, чтобы продолжить.
desktop-app-modification = Изменено
desktop-app-creation = Создано
desktop-app-modification-s-attente-envoi = Изменений, ожидающих отправки: { $a }
desktop-app-serveur = Сервер: { $a }
desktop-app-usage-mois-ci = Использовано в этом месяце: { $a }
desktop-app-note-s-recuperables-pendant-30 = Заметок: { $a }. Их можно восстановить в течение 30 дней, затем они удаляются безвозвратно. Восстановленная заметка возвращается в свою папку или в «Без папки».
desktop-app-enregistrement-cours-2 = Идёт запись в { $a }
desktop-app-enregistrement-cours-3 = Идёт запись в «{ $a }» · { $b }
desktop-audio-extra-source-enregistrement = Источник записи: { $a }
desktop-audio-extra-autorise = Разрешено
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Запрещено: разрешите доступ для Dowze Note в Системных настройках
desktop-audio-extra-pas-encore-demande-systeme-demandera = Ещё не запрошено: система спросит при первой записи
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Проверяется при записи (система не позволяет приложениям узнать это заранее)
desktop-audio-extra-indisponible-cet-ordinateur = Недоступно на этом компьютере
desktop-audio-extra-db = { $a } дБ
desktop-audio-extra-telechargement = , скачивание { $a }%
desktop-audio-extra-telechargement-2 = Скачивание… { $a }%
desktop-audio-extra-telechargement-interrompu-reprise-possible = Скачивание приостановлено на { $a }% (можно возобновить)
desktop-audio-extra-supprimer-modele = Удалить модель { $a }
desktop-audio-extra-langue-transcription = Язык расшифровки: { $a }
desktop-audio-extra-telechargement-modele = Скачивание модели… { $a }%
desktop-audio-extra-transcription = Расшифровка… { $a }%
desktop-audio-extra-modele = Модель: { $a }
desktop-audio-extra-lire-passage = Воспроизвести с { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Субтитры в реальном времени: { $a }
desktop-billing-mensuel = Ежемесячно
desktop-billing-annuel = Ежегодно
desktop-billing-choisir = Выбрать { $a }
desktop-calendar-connecte = Подключено к { $a }
desktop-calendar-ajoute-vous = { " " }· добавлено вами
desktop-calendar-supprimer = Удалить «{ $a }»
desktop-calendar-examen = Экзамен
desktop-calendar-termine = { " " }· завершено
desktop-calendar-modifier = Изменить «{ $a }»
desktop-calendar-retirer = Убрать «{ $a }»
desktop-editor-style-favori = Избранный стиль { $a }
desktop-editor-couleur-recente = Недавний цвет { $a }
desktop-editor-teinte-nuance = Тон { $a }, оттенок { $b }
desktop-editor-page-note = Страница заметки { $a }
desktop-editor-taille = Размер { $a }
desktop-editor-page-2 = Страница { $a }
desktop-editor-arreter-enregistrement = Остановить запись, { $a }
desktop-editor-vitesse-2 = Скорость { $a }
desktop-editor-pause = Пауза ·{ " " }
desktop-editor-enregistrement = Запись ·{ " " }
desktop-editor-graves = Низкие
desktop-editor-bas-mediums = Нижние средние
desktop-editor-mediums = Средние
desktop-editor-aigus = Высокие
desktop-editor-brillance = Яркость
desktop-editor-microphone-2 = Микрофон { $a }
desktop-editor-enregistrement-commence-2 = Запись начнётся через { $a }
desktop-editor-restante-s = Осталось: { $a }
desktop-editor-vue-s = Просмотрено: { $a }
desktop-editor-cartes-2 = { $a }, карточек: { $b }
desktop-editor-carte-s = Карточек: { $a }
desktop-editor-nouvelle-s = Новых: { $a }
desktop-editor-cours-apprentissage = Изучается: { $a }
desktop-editor-revoir = К повторению: { $a }
desktop-editor-supprimer-carte = Удалить карточку { $a }
desktop-editor-modification-s-attente = , изменений в ожидании: { $a }
desktop-editor-synthese-quiz-fiches = Сводка, тест, карточки
desktop-editor-etude-ia-serveur-non-configure = Учёба с ИИ: сервер не настроен
desktop-editor-discussion-serveur-non-configure = Чат: сервер не настроен
desktop-editor-fermer-onglet = Закрыть вкладку { $a }
desktop-editor-zoom = Масштаб { $a }
desktop-editor-convertir-texte-indisponible-version = Преобразование в текст: недоступно в этой версии
desktop-editor-convertir-latex-indisponible-version = Преобразование в LaTeX: недоступно в этой версии
desktop-editor-convertir-graphe-indisponible-version = Преобразование в график: недоступно в этой версии
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Нет стикеров. Выделите штрихи лассо, затем выберите «Сохранить как стикер».
desktop-editor-autocollant-2 = Стикер { $a }
desktop-learn-usage-ia = Использование ИИ: { $a }
desktop-learn-question = Вопрос { $a } из { $b }
desktop-learn-score = Результат: { $a }%
desktop-learn-juste-s-fausse-s-passee = Верно: { $a } · неверно: { $b } · пропущено: { $c }
desktop-learn-courte = Краткая
desktop-learn-longue = Подробная
desktop-learn-synthese = Сводка { $a }
desktop-learn-questions-pretes = Вопросов готово: { $a }
desktop-learn-paquet-fiches-ajoute-note-il = Колода «{ $a }» (карточек: { $b }) добавлена в заметку: она появится после синхронизации.
desktop-learn-fiches-generees-note-lecture-seule = Создано карточек: { $a } (заметка только для чтения: не добавлены).
desktop-learn-inserer-quand-meme = Всё равно вставить
desktop-learn-vous = Вы: { $a }
desktop-learn-image-s-jointe-s = Прикреплено изображений: { $a }
desktop-learn-interrompu = { " " }(остановлено)
desktop-learn-assistant = Ассистент: { $a }
desktop-learn-sources-note-s-citee-s = Источники: процитировано заметок — { $a }
desktop-learn-toute-bibliotheque = Вся библиотека
desktop-learn-retirer = Убрать { $a }
desktop-library-separateur = Разделитель { $a }
desktop-library-dossier-notes = Папка { $a }, заметок: { $b }
desktop-library-note = Заметка { $a }, { $b }
desktop-library-supprimee-j-restants = Удалена · осталось дней: { $a }
desktop-library-pages = { $a } стр.
desktop-library-page = { $a } стр.
desktop-library-menu-note = Меню заметки { $a }
desktop-library-notes-selectionnees = Выбрано заметок: { $a }
desktop-library-trier = Сортировать по: { $a }
desktop-recognize-langue-globale-2 = Общий язык ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(не поддерживается этим движком)
desktop-recognize-langue-ecriture-note = Язык рукописного текста заметки: { $a }
desktop-recognize-langue-ecriture-2 = Язык рукописного текста: { $a }
desktop-recognize-moteur-ecriture = Движок рукописного текста: { $a }
desktop-recognize-mo = { $a } · { $b } МБ
desktop-recognize-echec = Ошибка: { $a }
desktop-recognize-telecharger = Скачать { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Размер: { $a } МБ · сохраняется в кэше Dowze Note (используется повторно, можно удалить в настройках).
desktop-recognize-telechargement-mo = Скачивание… { $a }% ({ $b } / { $c } МБ)
desktop-recognize-apercu-indisponible = Предпросмотр недоступен: { $a }
desktop-audio-extra-transcrit-2 = Расшифровано · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Запись экспортирована
desktop-calendar-cours = КУРСЫ
desktop-calendar-examens-echeances = ЭКЗАМЕНЫ И СРОКИ
desktop-calendar-autres = ДРУГОЕ
desktop-calendar-min = { $a } · через { $b } мин
desktop-calendar-1-min = { $a } · через 1 мин
desktop-calendar-commence-maintenant = { $a } · начинается сейчас
desktop-calendar-cours-ajoute-calendrier = Курс добавлен в календарь.
desktop-engines-copie-arrive = Копия скоро появится…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Копии созданы; синхронизированные заметки скоро появятся…
desktop-engines-importer-cartes = Импортировать карточки
desktop-engines-cartes-txt-csv-anki = Карточки (TXT, CSV, Anki)
desktop-engines-exporter-texte = Экспортировать текст
desktop-engines-exporter-pages-images = Экспортировать страницы как изображения
desktop-engines-image-s-exportee-s = Изображений экспортировано в { $b }: { $a }
desktop-engines-images-ajoutees-pages = Изображения добавлены как страницы
desktop-engines-images-importees-page-image = Изображения импортированы (по странице на изображение)
desktop-engines-import-images-impossible = Не удалось импортировать изображения
desktop-engines-export-bibliotheque-impossible = Не удалось экспортировать библиотеку
desktop-engines-restaurer-archive = Восстановить архив
desktop-engines-archive-encre = Архив Dowze Note
desktop-engines-note-s-restauree-s = Восстановлено заметок: { $a }
desktop-engines-ignoree-s = , пропущено: { $a }
desktop-engines-choisissez-abord-paquet = Сначала выберите колоду
desktop-engines-exporter-cartes = Экспортировать карточки
desktop-learn-importee-note-arrive-synchronisation = «{ $a }» импортирован: заметка появится после синхронизации.
desktop-learn-note-n-pas-encore-cet = этой заметки ещё нет на этом устройстве
desktop-learn-ouverture-impossible = Не удалось открыть: { $a }
desktop-learn-page-s-ajoutee-s-depuis = Страниц добавлено из «{ $b }»: { $a }
desktop-learn-importe-nouvelle-note = «{ $a }» импортирован как новая заметка
desktop-learn-creee-serveur-elle-arrive-synchronisation = «{ $a }» создана на сервере: она появится после синхронизации
desktop-learn-ouvrez-abord-note = Сначала откройте заметку
desktop-learn-texte-transcriptions-reunis-notes-completes = Текст и расшифровки объединены в полные заметки
desktop-learn-synthese-inseree-note-z-annuler = Сводка вставлена в заметку (⌘Z — отменить)
desktop-learn-copie-presse-papiers-markdown = Скопировано в буфер обмена (Markdown)
desktop-learn-joindre-images = Прикрепить изображения
desktop-learn-images = Изображения
desktop-learn-lecture-impossible = Не удалось прочитать: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Сначала откройте заметку, в которую нужно добавить документ
desktop-learn-convertir-document-office-serveur = Преобразовать документ Office (сервер)
desktop-learn-conversion-serveur = Преобразование «{ $a }» на сервере…
desktop-phase2-presentation-note-gauche-recopiee-autre = Презентация: левая заметка дублируется на другом экране (Esc — остановить).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Откройте вторую заметку (разделённый режим), чтобы дублировать её.
desktop-phase2-reponse-inattendue = неожиданный ответ
desktop-phase2-modele-applique = Шаблон «{ $a }» применён
desktop-phase2-enregistre-inserer-autocollant = «{ $a }» сохранён (Вставка ▸ Стикер)
desktop-phase2-trait-s-cree-s-partir = Штрихов создано из изображения: { $a }
desktop-phase2-pipette-rien-lire-ici = Пипетка: здесь нечего считать.
desktop-phase2-import-impossible = Не удалось импортировать «{ $a }»
desktop-phase2-fichier-s-importe-s = Импортировано файлов: { $a }
desktop-phase2-aucune-note = Нет заметки
desktop-platform-pdf-illisible-impression = Этот PDF не удаётся прочитать для печати
desktop-platform-aucune-application-ne-sait-imprimer = Нет приложения, которое может печатать PDF
desktop-platform-ouverture-code = открытие { $a }: код { $b }
desktop-platform-ouverture = открытие { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = ссылка не открыта (неподдерживаемая схема): { $a }
desktop-platform-affichage = показ { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Читает отсканированные PDF и изображения, а также рукописный текст вне macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Рукописные формулы → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Резервное распознавание, латиница без диакритических знаков (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Проиндексировано рукописных страниц: { $a }, в очереди: { $b }
desktop-recognize-page-s-document-lire = Страниц документов для чтения: { $a }
desktop-recognize-modele-installe-2 = Модель { $a } установлена
desktop-recognize-telechargement-impossible = Не удалось скачать: { $a }
desktop-recognize-ecriture-convertie-texte = Рукописный текст преобразован в текст
desktop-recognize-formule-convertie-latex = Формула преобразована в LaTeX
desktop-recognize-graphe-place = График размещён
desktop-recognize-conversion-formules-manuscrites-latex-utilise = Для преобразования рукописных формул в LaTeX используется модель Pix2Text MFR, которая скачивается один раз. Преобразование продолжится сразу после её установки.
desktop-sys-transcription-terminee = Расшифровка завершена
desktop-sys-enregistrement-transcrit = Ваша запись расшифрована.
desktop-sys-transcrite = «{ $a }» расшифрована.
desktop-sys-arretez-enregistrement-avant-quitter = Остановите запись перед выходом.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Остановите запись перед перезапуском для обновления.
desktop-sys-desactivee-reglages-systeme = Отключено в Системных настройках.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Разрешите в разделе Системные настройки ▸ Основные ▸ Объекты входа.
desktop-sys-indisponible = Недоступно: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Обновления управляются вне Dowze Note (сборка для разработки или системный пакет).
desktop-sys-aucun-flux-mises-jour-configure = Канал обновлений не настроен.
desktop-sys-pas-encore-verifie = Ещё не проверялось.
desktop-sys-recherche-mises-jour = Проверка обновлений…
desktop-sys-encre-jour = У вас последняя версия Dowze Note.
desktop-sys-telechargement-mise-jour = Скачивание обновления… { $a }%
desktop-sys-version-prete-redemarrer-installer = Версия { $a } готова: перезапустите, чтобы установить её.
desktop-sys-echec-mise-jour = Не удалось обновить: { $a }
desktop-sys-ouverture-session = Объект входа: { $a }
desktop-text-sur = { $a } из { $b }
desktop-text-resultat-s = Результатов: { $a }
desktop-transcribe-passage-trouve-enregistrement = Фрагмент найден в записи на { $a }
desktop-transcribe-aucune-transcription-copier = Нет расшифровки для копирования
desktop-transcribe-transcription-copiee = Расшифровка скопирована
desktop-app-supprimer-definitivement-notes = Удалить заметки безвозвратно ({ $a })?
desktop-app-supprimer-note = Удалить эту заметку?
desktop-app-supprimer-notes = Удалить заметки ({ $a })?
desktop-app-notes-restent-30-jours-supprimees = Заметки хранятся в «Недавно удалённых» 30 дней.
desktop-app-supprimer = Удалить «{ $a }»?
desktop-app-dossier-ses-sous-dossiers-note = Папка, её подпапки и заметки ({ $a }) будут перемещены в «Недавно удалённые».
desktop-app-deplacer-note-vers = Переместить заметку в…
desktop-app-deplacer-notes-vers = Переместить заметки ({ $a }) в…
desktop-app-toutes-notes-supprimees-seront-effacees = Все удалённые заметки будут стёрты безвозвратно.
desktop-app-inserer-image = Вставить изображение
desktop-app-aucune-note-ouverte = Нет открытой заметки
desktop-app-insertion-impossible = Не удалось вставить «{ $a }»
desktop-app-importer-encre = Импорт в Dowze Note
desktop-app-documents-images = Документы и изображения
desktop-app-inserer-pdf-images-pages = Вставить PDF или изображения как страницы
desktop-app-pdf-images = PDF и изображения
desktop-app-page-s = { $a } стр.
desktop-app-import-note-compiler-avec-fonction = Импорт .note: соберите с функцией legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Преобразование Office: соберите с функцией office (требуется LibreOffice)
desktop-app-note-importee = Заметка импортирована
desktop-app-disposition-paginee-appliquee = Постраничный макет применён
desktop-app-disposition-sans-pages-appliquee = Макет без страниц применён
desktop-app-tableau-blanc-applique = Доска применена
desktop-app-six-niveaux-dossiers-plus = Не более шести уровней папок.
desktop-app-deplacement-impossible-boucle-plus-six = Невозможно переместить (цикл или больше шести уровней).
desktop-app-rien-verrouille-page = На этой странице ничего не заблокировано
desktop-app-element-s-deverrouille-s = Разблокировано элементов: { $a }
desktop-app-verrouille-clic-droit-page-deverrouiller = Заблокировано — щёлкните страницу правой кнопкой, чтобы разблокировать
desktop-engines-exporte = Экспортировано: { $a }
desktop-engines-ecriture-impossible = Не удалось записать файл
desktop-audio-exporter-enregistrement = Экспортировать запись
desktop-learn-conversion-office = Преобразование Office
desktop-learn-documents = Документы
desktop-phase2-autocollant-numero = Стикер { $a }
desktop-phase2-couleur-prise = Взят цвет: { $a }
desktop-sys-enregistrement-audio-cours = Идёт запись аудио
desktop-sys-lien-non-reconnu = Неизвестная ссылка Dowze Note.
desktop-text-formule-erreur = Формула: { $a }
desktop-app-conversion-erreur = Преобразование: { $a }
desktop-calendar-kind-course = Курс
desktop-calendar-kind-deadline = Срок

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Одна учётная запись для сайта и всех приложений Dowze Note.
web-account-name = Имя (необязательно)
web-account-password = Пароль
web-account-sign-in = Войти
web-account-create = Создать аккаунт
web-account-switch-login = Уже есть аккаунт? Войти
web-account-switch-register = Нет аккаунта? Создать

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
