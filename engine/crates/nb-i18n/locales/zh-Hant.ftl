# Dowze Note — Traditional Chinese catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## 格式

month-long-1 = 1月
month-long-2 = 2月
month-long-3 = 3月
month-long-4 = 4月
month-long-5 = 5月
month-long-6 = 6月
month-long-7 = 7月
month-long-8 = 8月
month-long-9 = 9月
month-long-10 = 10月
month-long-11 = 11月
month-long-12 = 12月
month-short-1 = 1月
month-short-2 = 2月
month-short-3 = 3月
month-short-4 = 4月
month-short-5 = 5月
month-short-6 = 6月
month-short-7 = 7月
month-short-8 = 8月
month-short-9 = 9月
month-short-10 = 10月
month-short-11 = 11月
month-short-12 = 12月
weekday-long-1 = 星期一
weekday-long-2 = 星期二
weekday-long-3 = 星期三
weekday-long-4 = 星期四
weekday-long-5 = 星期五
weekday-long-6 = 星期六
weekday-long-7 = 星期日
weekday-short-1 = 週一
weekday-short-2 = 週二
weekday-short-3 = 週三
weekday-short-4 = 週四
weekday-short-5 = 週五
weekday-short-6 = 週六
weekday-short-7 = 週日
date-short = { $month }{ $day }日
date-long = { $year }年{ $month }{ $day }日
date-weekday = { $month }{ $day }日 { $weekday }
clock-style = h12
time-am = 上午
time-pm = 下午
relative-now = 剛剛
relative-minutes-ago = { $count ->
   *[other] { $count } 分鐘前
}
relative-hours-ago = { $count ->
   *[other] { $count } 小時前
}
relative-days-ago = { $count ->
   *[other] { $count } 天前
}
relative-in-minutes = { $count ->
   *[other] { $count } 分鐘後
}
relative-in-hours = { $count ->
   *[other] { $count } 小時後
}
relative-in-days = { $count ->
   *[other] { $count } 天後
}
relative-today-at = 今天 { $time }
relative-yesterday-at = 昨天 { $time }
relative-tomorrow-at = 明天 { $time }
day-today = 今天
day-tomorrow = 明天
day-yesterday = 昨天
duration-under-minute = 不到 1 分鐘
duration-minutes-short = { $count } 分鐘
duration-hours-short = { $count }小時
duration-days-short = { $count } 天
duration-months = { $count ->
   *[other] { $count } 個月
}
duration-years = { $count ->
   *[other] { $count } 年
}

## 資料庫

library-all-notes = 所有筆記
library-recents = 最近
library-favorites = 最愛
library-unfiled = 未歸檔
library-unfiled-one = 未歸檔
library-trash = 最近刪除
library-shared-with-me = 與我共用
library-my-library = 我的資料庫
library-empty-all = 你的筆記和匯入內容會顯示在這裡。
library-empty-folder = 資料夾「{ $name }」是空的。
library-empty-search = 沒有符合此搜尋的結果。
library-empty-trash = 刪除的筆記會在這裡保留 30 天。
library-empty-favorites = 將筆記加入最愛，即可在這裡找到。
library-empty-recents = 你開啟過的筆記會顯示在這裡。
library-search-results = 「{ $query }」的搜尋結果
library-untitled-divider = 未命名分隔欄
library-untitled-subject = 未命名主題
library-untitled-folder = 未命名資料夾
library-untitled-note = 未命名筆記
library-dated-note = { $date } 的筆記
library-untitled = 未命名
library-folders = 資料夾
library-copy-title = { $title }（副本）
library-export-archive-name = Dowze Note 資料庫.zip
library-folder-not-found = 找不到資料夾。
library-folder-too-deep = 資料夾最多只能巢狀六層。
library-move-impossible = 無法移動：會造成循環或層級過多。

## 編輯器

editor-unknown-panel = 此檢視已不存在。
editor-invalid-id = 識別碼無效。
editor-unknown-sticker = 找不到貼紙。
editor-unknown-template = 找不到範本。
editor-no-thumbnail = 沒有可用的縮圖。
editor-select-two = 請至少選取兩個項目。
editor-no-group = 選取範圍中沒有群組。
editor-empty-selection = 未選取任何內容。
editor-select-one-image = 請只選取一張圖片。
editor-feature-unavailable = 此功能在這裡無法使用。
editor-last-page = 無法刪除最後一頁。
editor-unknown-page = 找不到頁面。
editor-image-unreadable = 無法讀取此圖片。
editor-no-strokes-in-image = 圖片中找不到筆跡。
editor-no-image-selected = 未選取圖片。
editor-image-missing = 儲存空間中缺少此圖片。
editor-unknown-tool = 未知的工具。
editor-templates-whiteboard = 範本不適用於白板。
editor-unknown-deck = 找不到學習卡牌組。
editor-unknown-card = 找不到學習卡。
editor-no-text-editing = 目前沒有正在編輯的文字。
editor-no-table-cell = 目前沒有正在編輯的表格儲存格。
editor-not-a-formula = 這不是公式。
editor-pageless-hint = 切換到無分頁版面，即可在頁面以外書寫。
editor-read-only = 此筆記為唯讀。
editor-no-open-note = 沒有開啟的筆記。

## 音訊

audio-recording-elsewhere = 另一則筆記中已有錄音正在進行。
audio-recording-other-tab = 另一個分頁中正在錄音。
audio-mic-permission-denied = Dowze Note 無法使用麥克風。請在系統設定中允許存取。
audio-no-microphone = 沒有可用的麥克風。請連接或開啟麥克風。
audio-mic-in-use = 另一個 App 正在使用麥克風。
audio-format-unsupported = 不支援此音訊格式。
audio-could-not-start = 錄音未能開始。請再試一次。
audio-mic-muted = 麥克風已靜音：目前沒有錄到任何聲音。
audio-mic-unplugged = 麥克風已中斷連接。錄音已停止並儲存。
audio-error = 錄音發生問題。
audio-error-detail = 錄音發生問題：{ $detail }
audio-playback-failed = 無法播放此錄音。
audio-stopped = 錄音已停止。
audio-input-from = 正在透過 { $device } 錄音
audio-poor-input = 收到的聲音品質不佳。
audio-no-sound = 沒有收到聲音。
audio-stopped-silence = 靜音 15 分鐘後，錄音已停止。
audio-stopped-meeting-ended = 會議已結束，錄音已停止。
audio-stopped-note-deleted = 筆記已被刪除，錄音已停止。
audio-recording-deleted = 錄音已刪除。
audio-recovered = 已復原一段中斷的錄音。
audio-cannot-delete-recording-note = 筆記正在錄音時無法刪除。
audio-still-saving = 請稍候：錄音仍在儲存中。
audio-recording-in-progress = 正在錄音。
audio-stop-before-update = 請先停止錄音，再安裝更新。
audio-system-audio-unavailable = 無法使用電腦音訊。請在系統設定中允許 Dowze Note 存取。
audio-unavailable = 無法使用音訊。
audio-unknown-recording = 找不到錄音。

## 轉錄與辨識

transcribe-unknown-language = 未知的語言。
transcribe-unknown-model = 未知的轉錄模型。
transcribe-no-note = 沒有筆記。
transcribe-unknown-recording = 找不到錄音。
transcribe-cut-passage = 已從錄音中移除的片段
transcribe-local-unavailable-web = 在網頁版中，轉錄會在伺服器上進行。
transcribe-local-unavailable = 無法使用裝置端轉錄。
transcribe-audio-missing = 錄音的音訊遺失。
transcribe-not-recording = 此筆記中沒有正在進行的錄音。
transcribe-auto-detect = 自動偵測
recognize-no-handwriting = 選取範圍中沒有手寫內容。
recognize-unavailable = 此裝置不支援手寫辨識。
recognize-math-disabled = 數學轉換已在設定中關閉。
recognize-nothing = 未辨識到任何文字。
recognize-ocr-unavailable = 無法使用圖片文字辨識。
graph-not-a-function = 「{ $expression }」不是 x 的函數。
graph-unreadable = 無法讀取此運算式。
graph-key-root = { $name } 的根
graph-key-minimum = { $name } 的最小值
graph-key-maximum = { $name } 的最大值
graph-key-intersection = 交點 { $f } ∩ { $g }

## 同步

sync-disabled = 同步已關閉
sync-connecting = 正在連線…
sync-synced = 已是最新狀態
sync-offline = 離線
sync-note-reloaded = 已從伺服器重新載入筆記。請重新開啟。
sync-change-rejected = 伺服器拒絕了一項變更。
sync-connection-error = 無法連線：{ $detail }

## 學習

study-due-under-minute = < 1 分鐘
study-unknown-extension = 無法辨識的格式。請使用 .txt、.csv 或 .apkg 檔案。

## 範本與工具箱

template-day = 日
template-todo = 待辦事項
template-month = 月
template-cornell = 康乃爾筆記
template-timeline = 時間軸
template-music = 五線譜
template-tablature = 六線譜（6 弦）
template-engineering = 工程方格
template-dot-grid = 點陣
template-category-creative = 創意
template-my-week = 我的一週
template-my-day = 我的一天
template-priorities = 優先事項
template-deadline = 截止
template-cues = 提示與問題
template-summary = 總結
template-empty = 此範本是空的。
tool-selection = 選取
tool-insert = 插入
tool-study-tape = 學習遮蓋條
tool-ruler = 直尺
tool-laser = 雷射筆
tool-arrow = 箭頭

## 匯入與匯出

import-pdf-unreadable = 無法開啟此 PDF。
import-ntb-unreadable = 無法開啟此 .ntb 檔案。
import-legacy-unreadable = 無法開啟此 iOS 筆記。
import-image-format = 無法辨識的圖片格式。
import-image-format-named = 「{ $name }」：無法辨識的圖片格式。
import-image-unreadable-named = 「{ $name }」：無法讀取圖片。
import-office-failed = 無法轉換此 Office 文件。
import-pdf-pending = PDF 匯入功能即將推出。
export-pdf-failed = PDF 匯出失敗。
export-ntb-failed = .ntb 匯出失敗。
export-render-failed = 無法算繪頁面。
export-no-image = 沒有可匯出的圖片。
export-font-unreadable = 無法載入匯出字型。

## AI

ai-error-server-missing-title = 尚未設定伺服器
ai-error-server-missing-body = 請在「設定 › 同步」中輸入伺服器位址以使用 AI。
ai-error-offline-title = 沒有網路連線
ai-error-offline-body = 請檢查網路連線，然後再試一次。
ai-error-session-title = 工作階段已過期
ai-error-session-body = 請在「設定 › 同步」中重新登入。
ai-error-quota-title = 你已達到 AI 使用上限
ai-error-quota-resets = 你的額度將於 { $date } 重設。
ai-error-quota-lifetime = 此額度不會重設。
ai-error-capability-title = 你的方案不包含此功能
ai-error-capability-body = 升級方案即可使用。
ai-error-disabled-title = AI 已關閉
ai-error-disabled-body = 此帳號或你的組織已關閉 AI。
ai-error-context-title = 資訊不足
ai-error-context-body = 你的筆記內容不足以回答。
ai-error-too-short-title = 內容太短
ai-error-too-short-body = 測驗或學習卡至少需要 { $count } 個字詞。請補充筆記後再試一次。
ai-error-too-long-title = 筆記很長
ai-error-too-long-body = 僅使用前 { $count } 個字詞。
ai-error-no-transcript-title = 沒有逐字稿
ai-error-no-transcript-body = 在此筆記中錄音並轉錄，即可補全你的筆記。
ai-error-note-missing-title = 筆記尚未上傳到伺服器
ai-error-note-missing-body = 請同步筆記，然後再試一次。
ai-error-model-title = 模型沒有回應
ai-error-model-body = 請稍後再試一次。
ai-error-superseded-title = 要求已被取代
ai-error-superseded-body = 較新的要求已取代此要求。
ai-error-cancelled = 已取消
ai-error-busy = 伺服器非常忙碌。請稍後再試。
ai-error-turn-conflict-title = 對話已在其他地方變更
ai-error-turn-conflict-body = 對話已在另一部裝置上變更，並已重新載入。
ai-error-interrupted-title = 回答已中斷
ai-error-interrupted-body = 回答過程中連線已中斷。
ai-error-no-captions-title = 沒有字幕
ai-error-no-captions-body = 此影片沒有可用的字幕。
ai-error-youtube-off-title = 無法使用 YouTube 匯入
ai-error-youtube-off-body = 伺服器未設定影片匯入功能。
ai-error-convert-off-title = 無法使用轉換
ai-error-convert-off-body = 伺服器無法轉換 Office 文件。
ai-error-too-large-title = 檔案太大
ai-error-stale-title = 處理期間筆記已變更
ai-error-stale-body = 你的編輯已保留。請重新執行補全。
ai-error-max-images = 每則訊息最多 4 張圖片。
ai-error-images-only-title = 僅限圖片
ai-error-images-only-body = 其他檔案請從資料庫以筆記形式匯入。
ai-error-image-too-large-title = 圖片太大
ai-error-image-too-large-body = 每張圖片上限 20 MB。
ai-error-uploading-title = 圖片上傳中
ai-error-uploading-body = 請等待圖片上傳完成。
ai-error-nothing-to-insert-title = 沒有可插入的內容
ai-error-nothing-to-insert-body = 請先產生內容。
ai-error-outdated-title = 需要更新
ai-error-outdated-body = 此版本的 Dowze Note 對伺服器而言過舊。
ai-error-generic-title = 發生問題
ai-error-generic-body = 代碼：{ $code }
ai-progress-summary = 正在撰寫摘要…
ai-progress-key-points = 正在找出重點…
ai-progress-actions = 正在找出待辦事項…
ai-progress-quiz = 正在準備測驗…
ai-progress-flashcards = 正在準備學習卡…
ai-progress-blanks = 正在準備填空題…
ai-progress-finish = 正在閱讀你的筆記…
ai-progress-thinking = 正在思考…
ai-progress-waiting = 正在等待…
ai-progress-retry = 正在重試…
ai-progress-searching = 正在搜尋你的筆記…
ai-progress-indexing = 正在為對話準備你的筆記…
ai-progress-youtube = 正在匯入影片…
ai-progress-captions = 正在讀取字幕…
ai-progress-upload = 正在上傳文件…
ai-progress-convert = 正在轉換為 PDF…
ai-progress-download = 正在下載 PDF…
ai-failed = 失敗：{ $detail }
ai-approve-record = 要允許對話開始錄音嗎？
ai-approve-open-note = 要允許對話開啟筆記嗎？
ai-approve-create-note-named = 要允許對話建立筆記「{ $title }」嗎？
ai-approve-create-note = 要允許對話建立筆記嗎？
ai-approve-read-note = 要允許對話讀取筆記嗎？
ai-approve-open-study = 要允許對話開啟學習模式嗎？
ai-approve-tool = 要允許對話使用「{ $tool }」嗎？
ai-tool-record-ok = 已開始錄音
ai-tool-record-denied = 已拒絕錄音
ai-tool-open-ok = 已開啟筆記
ai-tool-open-denied = 已拒絕開啟
ai-tool-create-ok = 已建立筆記
ai-tool-create-denied = 已拒絕建立
ai-tool-read-ok = 已讀取筆記
ai-tool-read-denied = 已拒絕讀取
ai-tool-study-ok = 已開啟學習模式
ai-tool-ok = 已允許動作
ai-tool-denied = 已拒絕動作
ai-usage-actions = AI 動作
ai-usage-summaries = 摘要
ai-usage-uploads = 已傳送的圖片
ai-usage-youtube = YouTube 匯入
ai-usage-flashcards = 已匯入的學習卡
ai-usage-transcription = 轉錄（秒）
ai-usage-unlimited = AI：無限制
ai-new-conversation = 新對話
ai-todo = 待辦
ai-youtube-invalid = 此 YouTube 連結無效。
ai-youtube-imported = 影片已匯入
ai-youtube-imported-body = 「{ $title }」已匯入：筆記將在下次同步時出現。
ai-document-converted = 文件已轉換
ai-deck-added = { $count ->
   *[other] 牌組「{ $deck }」（{ $count } 張卡片）已加入筆記，將在下次同步時出現。
}
ai-connector-default-name = 一個 AI App
ai-connector-scope-search = 搜尋你的筆記
ai-connector-scope-read = 讀取你的筆記及其摘要
ai-connector-scope-transcripts = 讀取你的逐字稿
ai-error-busy-title = 伺服器忙碌中
ai-index-ready = { $count } 則筆記可用於對話
ai-notice-prefix = AI：{ $text }
ai-usage-badge = AI：{ $used } / { $limit }
ai-usage-other = 計數器
ai-deck-default-name = 卡片
ai-report-reason-inaccurate = 不正確或誤導
ai-report-reason-harmful = 有害
ai-report-reason-offensive = 冒犯或仇恨
ai-report-reason-sexual = 色情內容
ai-report-reason-self-harm = 自我傷害
ai-report-reason-privacy = 侵犯隱私
ai-report-reason-copyright = 著作權
ai-report-reason-other = 其他
ai-report-unknown-reason = 未知的檢舉原因
ai-report-answer-missing-title = 找不到該回答
ai-report-answer-missing-body = 該回答尚未儲存到伺服器。
ai-report-result-missing = 找不到結果
ai-report-sent = 謝謝：你的檢舉已送出。
ai-report-already = 你已經檢舉過這個回答。
ai-report-rate-title = 檢舉次數過多
ai-report-rate-body = 你已達到今天的檢舉上限。請明天再試。

## 行事曆

calendar-new-course = 新課程
calendar-meeting = 會議
calendar-event = 活動
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = { $date } 的待辦事項
calendar-recurrence-daily = 每天
calendar-recurrence-weekdays = 平日
calendar-recurrence-weekends = 週末
calendar-recurrence-every-two-weeks = 每兩週
calendar-recurrence-weekly = 每週
calendar-recurrence-monthly = 每月
calendar-recurrence-yearly = 每年
calendar-recurrence-frequent = 每天數次
calendar-recurrence-recurring = 重複
calendar-happening-now = 進行中
calendar-starting-soon = 即將開始
calendar-no-more-today = 今天沒有其他行程
calendar-coming-up = 即將到來
calendar-start-note = 新增筆記
calendar-start-note-for = 為「{ $title }」新增筆記
calendar-open-note = 開啟筆記
calendar-record = 錄音
calendar-join = 加入會議
calendar-join-prompt = 也要加入會議嗎？
calendar-reminder-title = { $title } 即將開始
calendar-reminder-title-untitled = 有通話即將開始
calendar-reminder-subtitle = 在新筆記中錄音。
calendar-reminder-mute-cant-record = 我無法錄音
calendar-reminder-mute-no-notes = 我不需要筆記
calendar-recording-consent = 開始錄音即表示你確認已告知參與者。
calendar-connect-title = 連接行事曆
calendar-connecting = 正在連線…
calendar-finish-in-browser = 請在瀏覽器中完成連線，然後回到這裡。
calendar-connected-as = 已以 { $email } 身分連接到 { $service }
calendar-link-connected-to = 已連接到 { $host }
calendar-sync-complete = 行事曆已同步。
calendar-sync-failed = 行事曆同步失敗。
calendar-disconnect-failed = 無法中斷連線。請再試一次。
calendar-connect-failed = 無法開始連線。請再試一次。
calendar-microsoft-revoke-hint = 若要完全移除存取權，請開啟你的 Microsoft 帳號設定。
calendar-link-invalid = 此連結無效。
calendar-link-not-calendar = 此連結會開啟網頁。請貼上以 .ics 結尾的連結。
calendar-link-failed = 無法載入行事曆。請再試一次。
calendar-link-too-large = 此行事曆太大。
calendar-state-not-connected = 連接你的行事曆，為每堂課或每場會議準備一則筆記。
calendar-state-no-calendar = 沒有行事曆？自行新增活動吧。
calendar-state-loading = 正在載入活動…
calendar-state-no-events = 此行事曆中沒有活動。
calendar-state-no-access = Dowze Note 無法查看你的行事曆。請重新連接並允許存取行事曆。
calendar-state-reconnect = 重新連接你的行事曆以查看活動。
calendar-state-load-failed = 無法載入行事曆。請再試一次。
calendar-form-missing-name = 請為活動命名。
calendar-form-missing-time = 請選擇時間。
calendar-form-missing-date = 請選擇日期或重複的日子。
calendar-error-server-required = 請登入以使用此功能。
calendar-error-unknown-event = 找不到活動。
calendar-error-unknown-course = 找不到課程。
calendar-error-empty-name = 名稱不能空白。
calendar-error-past-date = 此日期已過。
calendar-error-folder-not-created = 無法建立資料夾。
calendar-error-no-card = 沒有顯示提醒。
calendar-error-no-file = 未選取檔案。
calendar-error-no-retry = 無法重試。
calendar-error-no-review = 沒有需要檢查的內容。
calendar-error-nothing-to-add = 沒有可新增的內容。
calendar-error-adding = 正在新增…
calendar-error-folder-deleted = 資料夾已被刪除。
syllabus-analyzing-title = 正在讀取你的課程大綱…
syllabus-analyzing-body = 正在找出課程、考試和截止日期。
syllabus-not-syllabus-title = 這似乎不是課程大綱
syllabus-not-syllabus-body = 請試試包含上課時間、考試或截止日期的文件。
syllabus-invalid-pdf-title = 無法讀取檔案
syllabus-invalid-pdf-body = 此檔案無法以 PDF 開啟。請重新匯出或選擇其他檔案。
syllabus-too-large-title = 檔案太大
syllabus-too-large-body = 課程大綱上限為 { $limit }。
syllabus-rate-limited-title = 已達每小時上限
syllabus-rate-limited-body = 你在短時間內匯入了許多課程大綱。
syllabus-retry-at = 請在 { $time } 之後再試一次。
syllabus-unavailable-title = 無法使用
syllabus-unavailable-body = 此帳號不提供課程大綱匯入功能。
syllabus-busy-title = 伺服器忙碌中
syllabus-busy-body = 目前有大量課程大綱正在讀取。請稍後再試。
syllabus-network-blocked = 你的網路可能阻擋了匯入。請改用其他網路。
syllabus-generic-error = 發生問題。請再試一次。
syllabus-import-anyway = 將文件以筆記形式匯入
syllabus-report = 回報問題
syllabus-banner-review = 請檢查課程和日期：它們將加入你的行事曆。
syllabus-banner-all-past = 所有內容皆已過去：不會新增任何內容。
syllabus-banner-no-dates = 請檢查課程名稱。
syllabus-no-classes = 找不到課堂。
syllabus-classes-all-past = 這些課堂已結束。
syllabus-no-dates = 沒有即將到來的日期。
syllabus-dates-all-past = 所有日期皆已過去。
syllabus-end-before-start = 結束時間必須晚於開始時間。
syllabus-fill-required = 請填寫必填欄位後再儲存。
syllabus-add-course = 新增課程

## 方案與購買

billing-current-plan = 目前方案
billing-renews-on = 將於 { $date } 自動續訂
billing-expires-on = 將於 { $date } 到期
billing-ends-on = 將於 { $date } 結束
billing-trial-ends = { $count ->
   *[other] 試用：剩餘 { $count } 天
}
billing-trial-ends-today = 你的試用今天結束。
billing-payment-issue = 付款失敗。請在 { $date } 前更新付款方式。
billing-manage = 管理訂閱
billing-managed-by-apple = 此訂閱由 Apple 管理，請前往你的 Apple 帳號設定。
billing-managed-by-google = 此訂閱在 Google Play 中管理。
billing-contact-admin = 請聯絡你所屬組織的管理員。
billing-note-limit = 筆記上限
billing-note-count = { $used } / { $limit } 則筆記
billing-note-limit-reached = 你已達到方案的筆記上限。
billing-ai-usage = AI 用量
billing-ai-usage-percent = 已使用 { $percent }%
billing-ai-resets-on = 將於 { $date } 重設
billing-ai-never-resets = 不會重設
billing-upgrade = 升級
billing-restore = 回復購買項目
billing-start-trial = 免費試用
billing-subscribed-title = 歡迎使用 { $plan }
billing-activating = 正在啟用你的訂閱…
billing-pending = 購買項目正在等待核准。
billing-org-inactive-title = 你所屬組織的訂閱已停用
billing-org-inactive-owner = 請更新帳單資訊以繼續使用。
billing-org-inactive-member = 請聯絡組織的擁有者。
billing-org-inactive-notes = 你仍可檢視自己的筆記。
paywall-note-limit-title = 已達筆記上限
paywall-note-limit-body = { $allowed ->
    [0] 升級方案即可建立更多筆記。
   *[other] 你還可以建立 { $allowed } 則筆記。升級即可取消限制。
}
paywall-recover-blocked = 達到上限時無法回復這些筆記。
paywall-capability-title = 較高階方案提供此功能
paywall-quota-monthly = 你已用完本月額度。額度將於 { $date } 重設。
paywall-quota-lifetime = 你已用完額度，且此額度不會重設。
paywall-history-locked = { $days ->
   *[other] 你的方案包含 { $days } 天的歷史記錄。
}
paywall-flashcard-limit = { $remaining ->
   *[other] 你還可以匯入 { $remaining } 張卡片。
}
purchase-error-cancelled = 已取消購買。
purchase-error-not-allowed = 此裝置已關閉購買功能。
purchase-error-unavailable = 無法購買此產品。
purchase-error-other-account = 此購買項目屬於另一個 Dowze Note 帳號。
purchase-error-invalid = 無法驗證此購買項目。
purchase-error-store = 應用程式商店沒有回應。
purchase-error-network = 購買需要網路連線。
purchase-error-session-expired = 付款工作階段已過期。請重新開始。
purchase-error-no-subscription = 沒有可管理的訂閱。

## 工具、形狀與範本（標籤）

tool-pen = 鋼筆
tool-pencil = 鉛筆
tool-highlighter = 螢光筆
tool-calligraphy = 書法筆
tool-eraser = 橡皮擦
tool-shapes = 形狀
tool-text = 文字
tool-hand = 平移
tool-zoom = 放大鏡
tool-comment = 註解
tool-record = 錄音
shape-line = 直線
shape-rectangle = 矩形
shape-ellipse = 橢圓
shape-triangle = 三角形
shape-star = 星形
shape-diamond = 菱形
shape-polygon = 多邊形
template-week = 週
template-hexagons = 六邊形
template-storyboard = 分鏡腳本
template-category-organization = 規劃
template-category-study = 學習
template-category-music = 音樂
template-category-grids = 格線

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = 工作階段已過期
sync-update-required = 需要更新
sync-asset-rejected = 伺服器拒絕了一個附件。
sync-asset-retry = 附件接收不完整，正在重試。
sync-request-failed = 同步要求失敗（狀態 { $status }）。
sync-log-unreadable = 無法讀取同步記錄。
editor-sample-outside-stroke = 此取樣點不屬於目前的筆畫。
recognize-language-unsupported = 不支援語言 { $language }。
recognize-math-blocks-unavailable = 此版本無法使用數學區塊。

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = 免費
plan-name-notes = 筆記
plan-name-study = 學習
plan-name-study-max = 學習 Max
plan-name-team = 團隊
plan-name-team-max = 團隊 Max
plan-name-school = 學校
plan-name-perpetual = 一次性購買
plan-name-unlimited = 自行架設
recognize-model-too-long = { $file }：回應長度超出預期
recognize-model-incomplete = { $file }：下載不完整（{ $have } / { $size } 位元組）
recognize-model-checksum = 總和檢查碼不符：{ $file }
