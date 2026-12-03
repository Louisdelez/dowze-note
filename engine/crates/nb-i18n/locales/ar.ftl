# Dowze Note — Arabic catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## التنسيقات

month-long-1 = يناير
month-long-2 = فبراير
month-long-3 = مارس
month-long-4 = أبريل
month-long-5 = مايو
month-long-6 = يونيو
month-long-7 = يوليو
month-long-8 = أغسطس
month-long-9 = سبتمبر
month-long-10 = أكتوبر
month-long-11 = نوفمبر
month-long-12 = ديسمبر
month-short-1 = يناير
month-short-2 = فبراير
month-short-3 = مارس
month-short-4 = أبريل
month-short-5 = مايو
month-short-6 = يونيو
month-short-7 = يوليو
month-short-8 = أغسطس
month-short-9 = سبتمبر
month-short-10 = أكتوبر
month-short-11 = نوفمبر
month-short-12 = ديسمبر
weekday-long-1 = الاثنين
weekday-long-2 = الثلاثاء
weekday-long-3 = الأربعاء
weekday-long-4 = الخميس
weekday-long-5 = الجمعة
weekday-long-6 = السبت
weekday-long-7 = الأحد
weekday-short-1 = الاثنين
weekday-short-2 = الثلاثاء
weekday-short-3 = الأربعاء
weekday-short-4 = الخميس
weekday-short-5 = الجمعة
weekday-short-6 = السبت
weekday-short-7 = الأحد
date-short = { $day } { $month }
date-long = { $day } { $month } { $year }
date-weekday = { $weekday }، { $day } { $month }
clock-style = h12
time-am = ص
time-pm = م
relative-now = الآن
relative-minutes-ago = { $count ->
    [zero] منذ { $count } دقيقة
    [one] منذ دقيقة واحدة
    [two] منذ دقيقتين
    [few] منذ { $count } دقائق
    [many] منذ { $count } دقيقة
   *[other] منذ { $count } دقيقة
}
relative-hours-ago = { $count ->
    [zero] منذ { $count } ساعة
    [one] منذ ساعة واحدة
    [two] منذ ساعتين
    [few] منذ { $count } ساعات
    [many] منذ { $count } ساعة
   *[other] منذ { $count } ساعة
}
relative-days-ago = { $count ->
    [zero] منذ { $count } يوم
    [one] منذ يوم واحد
    [two] منذ يومين
    [few] منذ { $count } أيام
    [many] منذ { $count } يومًا
   *[other] منذ { $count } يوم
}
relative-in-minutes = { $count ->
    [zero] بعد { $count } دقيقة
    [one] بعد دقيقة واحدة
    [two] بعد دقيقتين
    [few] بعد { $count } دقائق
    [many] بعد { $count } دقيقة
   *[other] بعد { $count } دقيقة
}
relative-in-hours = { $count ->
    [zero] بعد { $count } ساعة
    [one] بعد ساعة واحدة
    [two] بعد ساعتين
    [few] بعد { $count } ساعات
    [many] بعد { $count } ساعة
   *[other] بعد { $count } ساعة
}
relative-in-days = { $count ->
    [zero] بعد { $count } يوم
    [one] بعد يوم واحد
    [two] بعد يومين
    [few] بعد { $count } أيام
    [many] بعد { $count } يومًا
   *[other] بعد { $count } يوم
}
relative-today-at = اليوم، { $time }
relative-yesterday-at = أمس، { $time }
relative-tomorrow-at = غدًا، { $time }
day-today = اليوم
day-tomorrow = غدًا
day-yesterday = أمس
duration-under-minute = أقل من دقيقة
duration-minutes-short = { $count } د
duration-hours-short = { $count } س
duration-days-short = { $count } ي
duration-months = { $count ->
    [zero] { $count } شهر
    [one] شهر واحد
    [two] شهران
    [few] { $count } أشهر
    [many] { $count } شهرًا
   *[other] { $count } شهر
}
duration-years = { $count ->
    [zero] { $count } سنة
    [one] سنة واحدة
    [two] سنتان
    [few] { $count } سنوات
    [many] { $count } سنة
   *[other] { $count } سنة
}

## المكتبة

library-all-notes = كل الملاحظات
library-recents = الأخيرة
library-favorites = المفضلة
library-unfiled = غير مصنفة
library-unfiled-one = غير مصنفة
library-trash = المحذوفة مؤخرًا
library-shared-with-me = تمت مشاركتها معي
library-my-library = مكتبتي
library-empty-all = ستظهر ملاحظاتك وعمليات الاستيراد هنا.
library-empty-folder = المجلد «{ $name }» فارغ.
library-empty-search = لا شيء يطابق هذا البحث.
library-empty-trash = تُحفظ الملاحظات المحذوفة هنا لمدة 30 يومًا.
library-empty-favorites = ضع علامة المفضلة على الملاحظات لتجدها هنا.
library-empty-recents = ستظهر هنا الملاحظات التي تفتحها.
library-search-results = نتائج البحث عن «{ $query }»
library-untitled-divider = فاصل بلا عنوان
library-untitled-subject = موضوع بلا عنوان
library-untitled-folder = مجلد بلا عنوان
library-untitled-note = ملاحظة بلا عنوان
library-dated-note = ملاحظة بتاريخ { $date }
library-untitled = بلا عنوان
library-folders = المجلدات
library-copy-title = { $title } (نسخة)
library-export-archive-name = مكتبة Dowze Note.zip
library-folder-not-found = لم يتم العثور على المجلد.
library-folder-too-deep = يمكن تداخل المجلدات حتى ستة مستويات كحد أقصى.
library-move-impossible = لا يمكن النقل: سينتج عن ذلك حلقة أو عدد كبير جدًا من المستويات.

## المحرر

editor-unknown-panel = لم يعد هذا العرض موجودًا.
editor-invalid-id = معرّف غير صالح.
editor-unknown-sticker = لم يتم العثور على الملصق.
editor-unknown-template = لم يتم العثور على القالب.
editor-no-thumbnail = لا تتوفر صورة مصغرة.
editor-select-two = حدد عنصرين على الأقل.
editor-no-group = لا يحتوي التحديد على أي مجموعة.
editor-empty-selection = لم يتم تحديد أي شيء.
editor-select-one-image = حدد صورة واحدة فقط.
editor-feature-unavailable = هذه الميزة غير متوفرة هنا.
editor-last-page = لا يمكنك حذف الصفحة الأخيرة.
editor-unknown-page = لم يتم العثور على الصفحة.
editor-image-unreadable = تتعذر قراءة هذه الصورة.
editor-no-strokes-in-image = لم يتم العثور على أي خطوط في الصورة.
editor-no-image-selected = لم يتم تحديد أي صورة.
editor-image-missing = الصورة مفقودة من التخزين.
editor-unknown-tool = أداة غير معروفة.
editor-templates-whiteboard = لا تنطبق القوالب على السبورة البيضاء.
editor-unknown-deck = لم يتم العثور على مجموعة البطاقات التعليمية.
editor-unknown-card = لم يتم العثور على البطاقة التعليمية.
editor-no-text-editing = لا يوجد نص قيد التحرير.
editor-no-table-cell = لا توجد خلية جدول قيد التحرير.
editor-not-a-formula = هذه ليست صيغة.
editor-pageless-hint = بدّل إلى التخطيط بلا صفحات للكتابة خارج الصفحات.
editor-read-only = هذه الملاحظة للقراءة فقط.
editor-no-open-note = لا توجد ملاحظة مفتوحة.

## الصوت

audio-recording-elsewhere = هناك تسجيل قيد التشغيل بالفعل في ملاحظة أخرى.
audio-recording-other-tab = هناك تسجيل قيد التشغيل في علامة تبويب أخرى.
audio-mic-permission-denied = لا يستطيع Dowze Note استخدام الميكروفون. اسمح بذلك في إعدادات النظام.
audio-no-microphone = لا يتوفر ميكروفون. وصّل ميكروفونًا أو شغّله.
audio-mic-in-use = يستخدم تطبيق آخر الميكروفون.
audio-format-unsupported = تنسيق الصوت هذا غير مدعوم.
audio-could-not-start = لم يبدأ التسجيل. حاول مرة أخرى.
audio-mic-muted = الميكروفون مكتوم: لا يتم تسجيل أي شيء.
audio-mic-unplugged = تم فصل الميكروفون. توقف التسجيل وتم حفظه.
audio-error = مشكلة في التسجيل.
audio-error-detail = مشكلة في التسجيل: { $detail }
audio-playback-failed = يتعذر تشغيل هذا التسجيل.
audio-stopped = توقف التسجيل.
audio-input-from = التسجيل من { $device }
audio-poor-input = جودة الصوت الوارد ضعيفة.
audio-no-sound = لا يصل أي صوت.
audio-stopped-silence = توقف التسجيل بعد 15 دقيقة من الصمت.
audio-stopped-meeting-ended = انتهى الاجتماع، لذا توقف التسجيل.
audio-stopped-note-deleted = حُذفت الملاحظة، لذا توقف التسجيل.
audio-recording-deleted = تم حذف التسجيل.
audio-recovered = تم استرداد تسجيل متقطع.
audio-cannot-delete-recording-note = لا يمكنك حذف ملاحظة أثناء تسجيلها.
audio-still-saving = لحظة من فضلك: لا يزال التسجيل قيد الحفظ.
audio-recording-in-progress = هناك تسجيل قيد التقدم.
audio-stop-before-update = أوقف التسجيل قبل تثبيت التحديث.
audio-system-audio-unavailable = صوت الكمبيوتر غير متاح. اسمح لـ Dowze Note في إعدادات النظام.
audio-unavailable = الصوت غير متاح.
audio-unknown-recording = لم يتم العثور على التسجيل.

## النسخ والتعرّف

transcribe-unknown-language = لغة غير معروفة.
transcribe-unknown-model = نموذج نسخ غير معروف.
transcribe-no-note = لا توجد ملاحظة.
transcribe-unknown-recording = لم يتم العثور على التسجيل.
transcribe-cut-passage = مقطع محذوف من التسجيل
transcribe-local-unavailable-web = على الويب، يتم النسخ على الخادم.
transcribe-local-unavailable = النسخ على الجهاز غير متاح.
transcribe-audio-missing = صوت التسجيل مفقود.
transcribe-not-recording = لا يوجد تسجيل جارٍ في هذه الملاحظة.
transcribe-auto-detect = اكتشاف تلقائي
recognize-no-handwriting = لا يحتوي التحديد على كتابة يدوية.
recognize-unavailable = التعرّف على الكتابة اليدوية غير متاح على هذا الجهاز.
recognize-math-disabled = تحويل الرياضيات متوقف في الإعدادات.
recognize-nothing = لم يتم التعرّف على أي نص.
recognize-ocr-unavailable = التعرّف على النص في الصور غير متاح.
graph-not-a-function = «{ $expression }» ليست دالة في x.
graph-unreadable = تتعذر قراءة هذا التعبير.
graph-key-root = جذر { $name }
graph-key-minimum = القيمة الصغرى لـ { $name }
graph-key-maximum = القيمة العظمى لـ { $name }
graph-key-intersection = تقاطع { $f } ∩ { $g }

## المزامنة

sync-disabled = المزامنة متوقفة
sync-connecting = جارٍ الاتصال…
sync-synced = محدّث
sync-offline = غير متصل
sync-note-reloaded = أُعيد تحميل الملاحظة من الخادم. افتحها مرة أخرى.
sync-change-rejected = رفض الخادم أحد التغييرات.
sync-connection-error = يتعذر الاتصال: { $detail }

## الدراسة

study-due-under-minute = < 1 د
study-unknown-extension = تنسيق غير معروف. استخدم ملف .txt أو .csv أو .apkg.

## القوالب والأدوات

template-day = اليوم
template-todo = قائمة المهام
template-month = الشهر
template-cornell = ملاحظات كورنيل
template-timeline = خط زمني
template-music = مدرجات موسيقية
template-tablature = تابلاتورا (6 أوتار)
template-engineering = شبكة هندسية
template-dot-grid = شبكة نقطية
template-category-creative = إبداعي
template-my-week = أسبوعي
template-my-day = يومي
template-priorities = الأولويات
template-deadline = موعد الاستحقاق
template-cues = كلمات مفتاحية وأسئلة
template-summary = الملخص
template-empty = هذا القالب فارغ.
tool-selection = تحديد
tool-insert = إدراج
tool-study-tape = شريط المراجعة
tool-ruler = مسطرة
tool-laser = مؤشر ليزر
tool-arrow = سهم

## الاستيراد والتصدير

import-pdf-unreadable = يتعذر فتح ملف PDF هذا.
import-ntb-unreadable = يتعذر فتح ملف .ntb هذا.
import-legacy-unreadable = يتعذر فتح ملاحظة iOS هذه.
import-image-format = تنسيق صورة غير معروف.
import-image-format-named = «{ $name }»: تنسيق صورة غير معروف.
import-image-unreadable-named = «{ $name }»: تتعذر قراءة الصورة.
import-office-failed = تعذر تحويل مستند Office.
import-pdf-pending = استيراد ملفات PDF قادم قريبًا.
export-pdf-failed = فشل التصدير إلى PDF.
export-ntb-failed = فشل التصدير إلى .ntb.
export-render-failed = تعذر عرض الصفحة.
export-no-image = لا توجد صورة للتصدير.
export-font-unreadable = تعذر تحميل خط التصدير.

## الذكاء الاصطناعي

ai-error-server-missing-title = لم يتم إعداد خادم
ai-error-server-missing-body = أدخل عنوان الخادم في الإعدادات › المزامنة لاستخدام الذكاء الاصطناعي.
ai-error-offline-title = لا يوجد اتصال
ai-error-offline-body = تحقق من اتصالك، ثم حاول مرة أخرى.
ai-error-session-title = انتهت صلاحية الجلسة
ai-error-session-body = سجّل الدخول مرة أخرى في الإعدادات › المزامنة.
ai-error-quota-title = لقد بلغت حد استخدام الذكاء الاصطناعي
ai-error-quota-resets = يتجدد رصيدك في { $date }.
ai-error-quota-lifetime = هذا الرصيد لا يتجدد.
ai-error-capability-title = هذه الميزة غير مضمّنة في خطتك
ai-error-capability-body = رقِّ خطتك لاستخدامها.
ai-error-disabled-title = الذكاء الاصطناعي متوقف
ai-error-disabled-body = الذكاء الاصطناعي متوقف لهذا الحساب أو من قِبل مؤسستك.
ai-error-context-title = لا توجد معلومات كافية
ai-error-context-body = لا تحتوي ملاحظاتك على ما يكفي للإجابة.
ai-error-too-short-title = قصير جدًا
ai-error-too-short-body = يحتاج الاختبار أو البطاقات التعليمية إلى { $count } كلمة على الأقل. أضف إلى الملاحظة ثم حاول مرة أخرى.
ai-error-too-long-title = ملاحظة طويلة جدًا
ai-error-too-long-body = تُستخدم أول { $count } كلمة فقط.
ai-error-no-transcript-title = لا يوجد نص منسوخ
ai-error-no-transcript-body = سجّل صوتًا وانسخه في هذه الملاحظة لإكمال ملاحظاتك.
ai-error-note-missing-title = الملاحظة غير موجودة على الخادم بعد
ai-error-note-missing-body = زامن الملاحظة، ثم حاول مرة أخرى.
ai-error-model-title = لم يستجب النموذج
ai-error-model-body = حاول مرة أخرى بعد لحظات.
ai-error-superseded-title = تم استبدال الطلب
ai-error-superseded-body = حلّ محله طلب أحدث.
ai-error-cancelled = تم الإلغاء
ai-error-busy = الخادم مشغول جدًا. حاول مرة أخرى قريبًا.
ai-error-turn-conflict-title = تغيّرت المحادثة في مكان آخر
ai-error-turn-conflict-body = تغيّرت المحادثة على جهاز آخر وأُعيد تحميلها.
ai-error-interrupted-title = انقطعت الإجابة
ai-error-interrupted-body = انقطع الاتصال أثناء الإجابة.
ai-error-no-captions-title = لا توجد ترجمة مصاحبة
ai-error-no-captions-body = لا يحتوي هذا الفيديو على ترجمة مصاحبة قابلة للاستخدام.
ai-error-youtube-off-title = الاستيراد من YouTube غير متاح
ai-error-youtube-off-body = الخادم غير مُعدّ لاستيراد مقاطع الفيديو.
ai-error-convert-off-title = التحويل غير متاح
ai-error-convert-off-body = لا يستطيع الخادم تحويل مستندات Office.
ai-error-too-large-title = الملف كبير جدًا
ai-error-stale-title = تغيّرت الملاحظة أثناء المعالجة
ai-error-stale-body = تم الاحتفاظ بتعديلاتك. شغّل الإكمال مرة أخرى.
ai-error-max-images = أربع صور كحد أقصى لكل رسالة.
ai-error-images-only-title = الصور فقط
ai-error-images-only-body = بالنسبة إلى الملفات الأخرى، استوردها كملاحظة من المكتبة.
ai-error-image-too-large-title = الصورة كبيرة جدًا
ai-error-image-too-large-body = 20 ميغابايت كحد أقصى لكل صورة.
ai-error-uploading-title = جارٍ رفع الصور
ai-error-uploading-body = انتظر حتى يكتمل رفع الصور.
ai-error-nothing-to-insert-title = لا يوجد ما يُدرج
ai-error-nothing-to-insert-body = أنشئ المحتوى أولًا.
ai-error-outdated-title = يلزم التحديث
ai-error-outdated-body = هذا الإصدار من Dowze Note قديم جدًا بالنسبة إلى الخادم.
ai-error-generic-title = حدث خطأ ما
ai-error-generic-body = الرمز: { $code }
ai-progress-summary = جارٍ كتابة الملخص…
ai-progress-key-points = جارٍ البحث عن النقاط الرئيسية…
ai-progress-actions = جارٍ البحث عن المهام المطلوبة…
ai-progress-quiz = جارٍ إعداد الاختبار…
ai-progress-flashcards = جارٍ إعداد البطاقات التعليمية…
ai-progress-blanks = جارٍ إعداد تمارين ملء الفراغات…
ai-progress-finish = جارٍ قراءة ملاحظاتك…
ai-progress-thinking = جارٍ التفكير…
ai-progress-waiting = جارٍ الانتظار…
ai-progress-retry = جارٍ المحاولة مرة أخرى…
ai-progress-searching = جارٍ البحث في ملاحظاتك…
ai-progress-indexing = جارٍ تجهيز ملاحظاتك للمحادثة…
ai-progress-youtube = جارٍ استيراد الفيديو…
ai-progress-captions = جارٍ قراءة الترجمة المصاحبة…
ai-progress-upload = جارٍ رفع المستند…
ai-progress-convert = جارٍ التحويل إلى PDF…
ai-progress-download = جارٍ تنزيل ملف PDF…
ai-failed = فشل: { $detail }
ai-approve-record = هل تسمح للمحادثة ببدء تسجيل؟
ai-approve-open-note = هل تسمح للمحادثة بفتح ملاحظة؟
ai-approve-create-note-named = هل تسمح للمحادثة بإنشاء الملاحظة «{ $title }»؟
ai-approve-create-note = هل تسمح للمحادثة بإنشاء ملاحظة؟
ai-approve-read-note = هل تسمح للمحادثة بقراءة ملاحظة؟
ai-approve-open-study = هل تسمح للمحادثة بفتح وضع الدراسة؟
ai-approve-tool = هل تسمح للمحادثة باستخدام «{ $tool }»؟
ai-tool-record-ok = بدأ التسجيل
ai-tool-record-denied = تم رفض التسجيل
ai-tool-open-ok = تم فتح الملاحظة
ai-tool-open-denied = تم رفض الفتح
ai-tool-create-ok = تم إنشاء الملاحظة
ai-tool-create-denied = تم رفض الإنشاء
ai-tool-read-ok = تمت قراءة الملاحظة
ai-tool-read-denied = تم رفض القراءة
ai-tool-study-ok = تم فتح وضع الدراسة
ai-tool-ok = تم السماح بالإجراء
ai-tool-denied = تم رفض الإجراء
ai-usage-actions = إجراءات الذكاء الاصطناعي
ai-usage-summaries = الملخصات
ai-usage-uploads = الصور المرسلة
ai-usage-youtube = عمليات الاستيراد من YouTube
ai-usage-flashcards = البطاقات التعليمية المستوردة
ai-usage-transcription = النسخ (بالثواني)
ai-usage-unlimited = الذكاء الاصطناعي: بلا حدود
ai-new-conversation = محادثة جديدة
ai-todo = مهام
ai-youtube-invalid = رابط YouTube هذا غير صالح.
ai-youtube-imported = تم استيراد الفيديو
ai-youtube-imported-body = تم استيراد «{ $title }»: ستصل الملاحظة مع المزامنة التالية.
ai-document-converted = تم تحويل المستند
ai-deck-added = { $count ->
    [zero] تمت إضافة المجموعة «{ $deck }» ({ $count } بطاقة) إلى الملاحظة وستصل مع المزامنة التالية.
    [one] تمت إضافة المجموعة «{ $deck }» (بطاقة واحدة) إلى الملاحظة وستصل مع المزامنة التالية.
    [two] تمت إضافة المجموعة «{ $deck }» (بطاقتان) إلى الملاحظة وستصل مع المزامنة التالية.
    [few] تمت إضافة المجموعة «{ $deck }» ({ $count } بطاقات) إلى الملاحظة وستصل مع المزامنة التالية.
    [many] تمت إضافة المجموعة «{ $deck }» ({ $count } بطاقة) إلى الملاحظة وستصل مع المزامنة التالية.
   *[other] تمت إضافة المجموعة «{ $deck }» ({ $count } بطاقة) إلى الملاحظة وستصل مع المزامنة التالية.
}
ai-connector-default-name = تطبيق ذكاء اصطناعي
ai-connector-scope-search = البحث في ملاحظاتك
ai-connector-scope-read = قراءة ملاحظاتك وملخصاتها
ai-connector-scope-transcripts = قراءة نصوصك المنسوخة
ai-error-busy-title = الخادم مشغول
ai-index-ready = { $count ->
    [one] ملاحظة واحدة جاهزة للمحادثة
   *[other] { $count } ملاحظات جاهزة للمحادثة
}
ai-notice-prefix = الذكاء الاصطناعي: { $text }
ai-usage-badge = الذكاء الاصطناعي: { $used } / { $limit }
ai-usage-other = عدّاد
ai-deck-default-name = بطاقات
ai-report-reason-inaccurate = غير دقيق أو مضلل
ai-report-reason-harmful = ضار
ai-report-reason-offensive = مسيء أو يحض على الكراهية
ai-report-reason-sexual = محتوى جنسي
ai-report-reason-self-harm = إيذاء النفس
ai-report-reason-privacy = انتهاك الخصوصية
ai-report-reason-copyright = حقوق النشر
ai-report-reason-other = أخرى
ai-report-unknown-reason = سبب إبلاغ غير معروف
ai-report-answer-missing-title = لم يتم العثور على الإجابة
ai-report-answer-missing-body = لم تُحفظ هذه الإجابة على الخادم بعد.
ai-report-result-missing = لم يتم العثور على النتيجة
ai-report-sent = شكرًا: تم إرسال بلاغك.
ai-report-already = لقد أبلغت عن هذه الإجابة من قبل.
ai-report-rate-title = بلاغات كثيرة جدًا
ai-report-rate-body = لقد بلغت حد البلاغات لهذا اليوم. حاول مجددًا غدًا.

## التقويم

calendar-new-course = مقرر جديد
calendar-meeting = اجتماع
calendar-event = حدث
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = المهام المطلوبة من { $date }
calendar-recurrence-daily = كل يوم
calendar-recurrence-weekdays = أيام العمل
calendar-recurrence-weekends = عطلات نهاية الأسبوع
calendar-recurrence-every-two-weeks = كل أسبوعين
calendar-recurrence-weekly = أسبوعيًا
calendar-recurrence-monthly = شهريًا
calendar-recurrence-yearly = سنويًا
calendar-recurrence-frequent = عدة مرات في اليوم
calendar-recurrence-recurring = متكرر
calendar-happening-now = الآن
calendar-starting-soon = قريبًا
calendar-no-more-today = لا شيء آخر اليوم
calendar-coming-up = قادم
calendar-start-note = بدء ملاحظة
calendar-start-note-for = بدء ملاحظة لـ { $title }
calendar-open-note = فتح الملاحظة
calendar-record = تسجيل
calendar-join = الانضمام إلى الاجتماع
calendar-join-prompt = هل تريد الانضمام إلى الاجتماع أيضًا؟
calendar-reminder-title = يبدأ { $title }
calendar-reminder-title-untitled = تبدأ مكالمة
calendar-reminder-subtitle = سجّلها في ملاحظة جديدة.
calendar-reminder-mute-cant-record = لا يمكنني التسجيل
calendar-reminder-mute-no-notes = لا أحتاج إلى ملاحظات
calendar-recording-consent = بالتسجيل، تؤكد أنك أبلغت المشاركين.
calendar-connect-title = ربط تقويم
calendar-connecting = جارٍ الاتصال…
calendar-finish-in-browser = أكمل الربط في المتصفح، ثم عُد إلى هنا.
calendar-connected-as = متصل بـ { $service } باسم { $email }
calendar-link-connected-to = متصل بـ { $host }
calendar-sync-complete = تمت مزامنة التقويم.
calendar-sync-failed = فشلت مزامنة التقويم.
calendar-disconnect-failed = تعذر قطع الاتصال. حاول مرة أخرى.
calendar-connect-failed = تعذر بدء الربط. حاول مرة أخرى.
calendar-microsoft-revoke-hint = لإزالة الوصول تمامًا، افتح إعدادات حساب Microsoft.
calendar-link-invalid = هذا الرابط غير صالح.
calendar-link-not-calendar = يفتح هذا الرابط صفحة ويب. الصق الرابط الذي ينتهي بـ .ics.
calendar-link-failed = تعذر تحميل التقويم. حاول مرة أخرى.
calendar-link-too-large = هذا التقويم كبير جدًا.
calendar-state-not-connected = اربط تقويمك للحصول على ملاحظة لكل محاضرة أو اجتماع.
calendar-state-no-calendar = ليس لديك تقويم؟ أضف أحداثك بنفسك.
calendar-state-loading = جارٍ تحميل الأحداث…
calendar-state-no-events = لا توجد أحداث في هذا التقويم.
calendar-state-no-access = لا يستطيع Dowze Note رؤية تقويمك. أعد ربطه واسمح بالوصول إلى التقويم.
calendar-state-reconnect = أعد ربط تقويمك لرؤية أحداثك.
calendar-state-load-failed = تعذر تحميل التقويم. حاول مرة أخرى.
calendar-form-missing-name = أدخل اسمًا للحدث.
calendar-form-missing-time = اختر وقتًا.
calendar-form-missing-date = اختر تاريخًا أو الأيام التي يتكرر فيها.
calendar-error-server-required = سجّل الدخول لاستخدام هذه الميزة.
calendar-error-unknown-event = لم يتم العثور على الحدث.
calendar-error-unknown-course = لم يتم العثور على المقرر.
calendar-error-empty-name = لا يمكن أن يكون الاسم فارغًا.
calendar-error-past-date = هذا التاريخ قد مضى بالفعل.
calendar-error-folder-not-created = تعذر إنشاء المجلد.
calendar-error-no-card = لا يوجد تذكير معروض.
calendar-error-no-file = لم يتم تحديد أي ملف.
calendar-error-no-retry = لا يمكن إعادة المحاولة.
calendar-error-no-review = لا يوجد ما تتم مراجعته.
calendar-error-nothing-to-add = لا يوجد ما يُضاف.
calendar-error-adding = جارٍ الإضافة…
calendar-error-folder-deleted = تم حذف المجلد.
syllabus-analyzing-title = جارٍ قراءة خطة المقرر…
syllabus-analyzing-body = جارٍ البحث عن المحاضرات والامتحانات والمواعيد النهائية.
syllabus-not-syllabus-title = لا يبدو هذا خطة مقرر
syllabus-not-syllabus-body = جرّب مستندًا يتضمن مواعيد المحاضرات أو الامتحانات أو المواعيد النهائية.
syllabus-invalid-pdf-title = تتعذر قراءة الملف
syllabus-invalid-pdf-body = لا يُفتح هذا الملف كملف PDF. صدّره مرة أخرى أو اختر ملفًا آخر.
syllabus-too-large-title = الملف كبير جدًا
syllabus-too-large-body = يمكن أن يصل حجم خطة المقرر إلى { $limit }.
syllabus-rate-limited-title = تم بلوغ الحد بالساعة
syllabus-rate-limited-body = لقد استوردت عددًا كبيرًا من خطط المقررات في وقت قصير.
syllabus-retry-at = حاول مرة أخرى بعد { $time }.
syllabus-unavailable-title = غير متاح
syllabus-unavailable-body = استيراد خطط المقررات غير متاح لهذا الحساب.
syllabus-busy-title = الخوادم مشغولة
syllabus-busy-body = تجري قراءة عدد كبير من خطط المقررات حاليًا. حاول مرة أخرى قريبًا.
syllabus-network-blocked = قد تكون شبكتك تحظر الاستيراد. جرّب شبكة أخرى.
syllabus-generic-error = حدث خطأ ما. حاول مرة أخرى.
syllabus-import-anyway = استيراد المستند كملاحظة
syllabus-report = الإبلاغ عن مشكلة
syllabus-banner-review = راجع المقرر والتواريخ: ستُضاف إلى تقويمك.
syllabus-banner-all-past = كل شيء في الماضي: لن تتم إضافة أي شيء.
syllabus-banner-no-dates = راجع اسم المقرر.
syllabus-no-classes = لم يتم العثور على محاضرات.
syllabus-classes-all-past = انتهت هذه المحاضرات.
syllabus-no-dates = لا توجد تواريخ قادمة.
syllabus-dates-all-past = مضت كل التواريخ.
syllabus-end-before-start = يجب أن يكون وقت الانتهاء بعد وقت البدء.
syllabus-fill-required = املأ الحقول المطلوبة للحفظ.
syllabus-add-course = إضافة المقرر

## الخطط والمشتريات

billing-current-plan = الخطة الحالية
billing-renews-on = تتجدد تلقائيًا في { $date }
billing-expires-on = تنتهي صلاحيتها في { $date }
billing-ends-on = تنتهي في { $date }
billing-trial-ends = { $count ->
    [zero] الفترة التجريبية: يتبقى { $count } يوم
    [one] الفترة التجريبية: يتبقى يوم واحد
    [two] الفترة التجريبية: يتبقى يومان
    [few] الفترة التجريبية: تتبقى { $count } أيام
    [many] الفترة التجريبية: يتبقى { $count } يومًا
   *[other] الفترة التجريبية: يتبقى { $count } يوم
}
billing-trial-ends-today = تنتهي فترتك التجريبية اليوم.
billing-payment-issue = فشل الدفع. حدّث طريقة الدفع قبل { $date }.
billing-manage = إدارة الاشتراك
billing-managed-by-apple = تتم إدارة هذا الاشتراك بواسطة Apple، من إعدادات حساب Apple.
billing-managed-by-google = تتم إدارة هذا الاشتراك في Google Play.
billing-contact-admin = تواصل مع مسؤول مؤسستك.
billing-note-limit = حد الملاحظات
billing-note-count = { $used } / { $limit } ملاحظة
billing-note-limit-reached = لقد بلغت حد الملاحظات في خطتك.
billing-ai-usage = استخدام الذكاء الاصطناعي
billing-ai-usage-percent = تم استخدام { $percent }%
billing-ai-resets-on = يتجدد في { $date }
billing-ai-never-resets = لا يتجدد
billing-upgrade = ترقية
billing-restore = استعادة المشتريات
billing-start-trial = جرّبه مجانًا
billing-subscribed-title = مرحبًا بك في { $plan }
billing-activating = جارٍ تفعيل اشتراكك…
billing-pending = عملية الشراء بانتظار الموافقة.
billing-org-inactive-title = اشتراك مؤسستك غير نشط
billing-org-inactive-owner = حدّث معلومات الفوترة للمتابعة.
billing-org-inactive-member = تواصل مع مالك المؤسسة.
billing-org-inactive-notes = لا يزال بإمكانك عرض ملاحظاتك.
paywall-note-limit-title = تم بلوغ حد الملاحظات
paywall-note-limit-body = { $allowed ->
    [0] رقِّ خطتك لإنشاء مزيد من الملاحظات.
    [zero] رقِّ خطتك لإنشاء مزيد من الملاحظات.
    [one] يمكنك إنشاء ملاحظة واحدة أخرى. رقِّ خطتك لإزالة الحد.
    [two] يمكنك إنشاء ملاحظتين أخريين. رقِّ خطتك لإزالة الحد.
    [few] يمكنك إنشاء { $allowed } ملاحظات أخرى. رقِّ خطتك لإزالة الحد.
    [many] يمكنك إنشاء { $allowed } ملاحظة أخرى. رقِّ خطتك لإزالة الحد.
   *[other] يمكنك إنشاء { $allowed } ملاحظة أخرى. رقِّ خطتك لإزالة الحد.
}
paywall-recover-blocked = لا يمكن استعادة هذه الملاحظات ما دمت قد بلغت الحد.
paywall-capability-title = متاح في الخطط الأعلى
paywall-quota-monthly = لقد استهلكت رصيد هذا الشهر. سيتجدد في { $date }.
paywall-quota-lifetime = لقد استهلكت رصيدك، وهو لا يتجدد.
paywall-history-locked = { $days ->
    [zero] تتضمن خطتك سجلًا لمدة { $days } يوم.
    [one] تتضمن خطتك سجلًا لمدة يوم واحد.
    [two] تتضمن خطتك سجلًا لمدة يومين.
    [few] تتضمن خطتك سجلًا لمدة { $days } أيام.
    [many] تتضمن خطتك سجلًا لمدة { $days } يومًا.
   *[other] تتضمن خطتك سجلًا لمدة { $days } يوم.
}
paywall-flashcard-limit = { $remaining ->
    [zero] يمكنك استيراد { $remaining } بطاقة أخرى.
    [one] يمكنك استيراد بطاقة واحدة أخرى.
    [two] يمكنك استيراد بطاقتين أخريين.
    [few] يمكنك استيراد { $remaining } بطاقات أخرى.
    [many] يمكنك استيراد { $remaining } بطاقة أخرى.
   *[other] يمكنك استيراد { $remaining } بطاقة أخرى.
}
purchase-error-cancelled = تم إلغاء الشراء.
purchase-error-not-allowed = عمليات الشراء متوقفة على هذا الجهاز.
purchase-error-unavailable = هذا المنتج غير متاح.
purchase-error-other-account = تنتمي عملية الشراء هذه إلى حساب Dowze Note آخر.
purchase-error-invalid = تعذر التحقق من عملية الشراء.
purchase-error-store = متجر التطبيقات لا يستجيب.
purchase-error-network = تحتاج إلى اتصال لإتمام الشراء.
purchase-error-session-expired = انتهت صلاحية جلسة الدفع. ابدأ من جديد.
purchase-error-no-subscription = لا يوجد اشتراك لإدارته.

## الأدوات والأشكال والقوالب (التسميات)

tool-pen = قلم
tool-pencil = قلم رصاص
tool-highlighter = قلم تمييز
tool-calligraphy = قلم الخط
tool-eraser = ممحاة
tool-shapes = الأشكال
tool-text = نص
tool-hand = تحريك
tool-zoom = عدسة مكبرة
tool-comment = تعليق
tool-record = تسجيل
shape-line = خط
shape-rectangle = مستطيل
shape-ellipse = قطع ناقص
shape-triangle = مثلث
shape-star = نجمة
shape-diamond = معيّن
shape-polygon = مضلع
template-week = الأسبوع
template-hexagons = أشكال سداسية
template-storyboard = لوحة القصة
template-category-organization = التخطيط
template-category-study = الدراسة
template-category-music = الموسيقى
template-category-grids = الشبكات

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = انتهت الجلسة
sync-update-required = التحديث مطلوب
sync-asset-rejected = رفض الخادم ملفًا مرفقًا.
sync-asset-retry = وصل ملف مرفق غير مكتمل، جارٍ إعادة المحاولة.
sync-request-failed = فشل طلب مزامنة (الحالة { $status }).
sync-log-unreadable = تعذّرت قراءة سجل المزامنة.
editor-sample-outside-stroke = هذه العينة ليست جزءًا من الخط الجاري.
recognize-language-unsupported = اللغة { $language } غير مدعومة.
recognize-math-blocks-unavailable = كتل الرياضيات غير متوفرة في هذا الإصدار.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = مجانية
plan-name-notes = الملاحظات
plan-name-study = الدراسة
plan-name-study-max = الدراسة Max
plan-name-team = الفريق
plan-name-team-max = الفريق Max
plan-name-school = المدرسة
plan-name-perpetual = شراء لمرة واحدة
plan-name-unlimited = استضافة ذاتية
recognize-model-too-long = { $file }: الاستجابة أطول من المتوقع
recognize-model-incomplete = { $file }: تنزيل غير مكتمل ({ $have } / { $size } بايت)
recognize-model-checksum = المجموع الاختباري غير مطابق: { $file }
