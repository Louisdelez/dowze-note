# Dowze Note — Japanese catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## 書式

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
weekday-long-1 = 月曜日
weekday-long-2 = 火曜日
weekday-long-3 = 水曜日
weekday-long-4 = 木曜日
weekday-long-5 = 金曜日
weekday-long-6 = 土曜日
weekday-long-7 = 日曜日
weekday-short-1 = 月
weekday-short-2 = 火
weekday-short-3 = 水
weekday-short-4 = 木
weekday-short-5 = 金
weekday-short-6 = 土
weekday-short-7 = 日
date-short = { $month }{ $day }日
date-long = { $year }年{ $month }{ $day }日
date-weekday = { $month }{ $day }日（{ $weekday }）
clock-style = h24
time-am = 午前
time-pm = 午後
relative-now = たった今
relative-minutes-ago = { $count ->
   *[other] { $count }分前
}
relative-hours-ago = { $count ->
   *[other] { $count }時間前
}
relative-days-ago = { $count ->
   *[other] { $count }日前
}
relative-in-minutes = { $count ->
   *[other] { $count }分後
}
relative-in-hours = { $count ->
   *[other] { $count }時間後
}
relative-in-days = { $count ->
   *[other] { $count }日後
}
relative-today-at = 今日 { $time }
relative-yesterday-at = 昨日 { $time }
relative-tomorrow-at = 明日 { $time }
day-today = 今日
day-tomorrow = 明日
day-yesterday = 昨日
duration-under-minute = 1分未満
duration-minutes-short = { $count }分
duration-hours-short = { $count }時間
duration-days-short = { $count }日
duration-months = { $count ->
   *[other] { $count }か月
}
duration-years = { $count ->
   *[other] { $count }年
}

## ライブラリ

library-all-notes = すべてのノート
library-recents = 最近使った項目
library-favorites = お気に入り
library-unfiled = 未分類
library-unfiled-one = 未分類
library-trash = 最近削除した項目
library-shared-with-me = 共有されたノート
library-my-library = マイライブラリ
library-empty-all = ノートや読み込んだファイルがここに表示されます。
library-empty-folder = フォルダ「{ $name }」は空です。
library-empty-search = この検索に一致する項目はありません。
library-empty-trash = 削除したノートはここに30日間保管されます。
library-empty-favorites = ノートをお気に入りに登録すると、ここに表示されます。
library-empty-recents = 開いたノートがここに表示されます。
library-search-results = 「{ $query }」の検索結果
library-untitled-divider = 名称未設定の区切り
library-untitled-subject = 名称未設定の科目
library-untitled-folder = 名称未設定のフォルダ
library-untitled-note = 名称未設定のノート
library-dated-note = { $date }のノート
library-untitled = 名称未設定
library-folders = フォルダ
library-copy-title = { $title }（コピー）
library-export-archive-name = Dowze Note ライブラリ.zip
library-folder-not-found = フォルダが見つかりません。
library-folder-too-deep = フォルダは6階層までしか作成できません。
library-move-impossible = 移動できません。ループになるか、階層が深くなりすぎます。

## エディタ

editor-unknown-panel = この表示はもう存在しません。
editor-invalid-id = 無効な識別子です。
editor-unknown-sticker = ステッカーが見つかりません。
editor-unknown-template = テンプレートが見つかりません。
editor-no-thumbnail = サムネイルがありません。
editor-select-two = 2つ以上の項目を選択してください。
editor-no-group = 選択範囲にグループがありません。
editor-empty-selection = 何も選択されていません。
editor-select-one-image = 画像を1つだけ選択してください。
editor-feature-unavailable = この機能はここでは使用できません。
editor-last-page = 最後のページは削除できません。
editor-unknown-page = ページが見つかりません。
editor-image-unreadable = この画像を読み込めません。
editor-no-strokes-in-image = 画像内に筆跡が見つかりませんでした。
editor-no-image-selected = 画像が選択されていません。
editor-image-missing = 画像がストレージに見つかりません。
editor-unknown-tool = 不明なツールです。
editor-templates-whiteboard = ホワイトボードにはテンプレートを適用できません。
editor-unknown-deck = 単語カードのデッキが見つかりません。
editor-unknown-card = 単語カードが見つかりません。
editor-no-text-editing = 編集中のテキストはありません。
editor-no-table-cell = 編集中の表のセルはありません。
editor-not-a-formula = これは数式ではありません。
editor-pageless-hint = ページの外に書くには、ページなしレイアウトに切り替えてください。
editor-read-only = このノートは読み取り専用です。
editor-no-open-note = 開いているノートはありません。

## オーディオ

audio-recording-elsewhere = 別のノートで録音中です。
audio-recording-other-tab = 別のタブで録音中です。
audio-mic-permission-denied = Dowze Note がマイクを使用できません。システム設定で許可してください。
audio-no-microphone = 使用できるマイクがありません。マイクを接続するかオンにしてください。
audio-mic-in-use = 別のアプリがマイクを使用しています。
audio-format-unsupported = このオーディオ形式には対応していません。
audio-could-not-start = 録音を開始できませんでした。もう一度お試しください。
audio-mic-muted = マイクがミュートになっています。何も録音されていません。
audio-mic-unplugged = マイクの接続が切れました。録音は停止して保存されました。
audio-error = 録音で問題が発生しました。
audio-error-detail = 録音で問題が発生しました：{ $detail }
audio-playback-failed = この録音を再生できません。
audio-stopped = 録音を停止しました。
audio-input-from = { $device }から録音中
audio-poor-input = 入力音声の品質が低くなっています。
audio-no-sound = 音声が入力されていません。
audio-stopped-silence = 15分間無音だったため、録音を停止しました。
audio-stopped-meeting-ended = 会議が終了したため、録音を停止しました。
audio-stopped-note-deleted = ノートが削除されたため、録音を停止しました。
audio-recording-deleted = 録音を削除しました。
audio-recovered = 中断された録音を復元しました。
audio-cannot-delete-recording-note = 録音中のノートは削除できません。
audio-still-saving = しばらくお待ちください。録音を保存しています。
audio-recording-in-progress = 録音中です。
audio-stop-before-update = アップデートをインストールする前に録音を停止してください。
audio-system-audio-unavailable = コンピュータの音声を使用できません。システム設定で Dowze Note を許可してください。
audio-unavailable = オーディオは使用できません。
audio-unknown-recording = 録音が見つかりません。

## 文字起こしと認識

transcribe-unknown-language = 不明な言語です。
transcribe-unknown-model = 不明な文字起こしモデルです。
transcribe-no-note = ノートがありません。
transcribe-unknown-recording = 録音が見つかりません。
transcribe-cut-passage = 録音から削除された部分
transcribe-local-unavailable-web = Web 版では、文字起こしはサーバーで行われます。
transcribe-local-unavailable = デバイス上での文字起こしは使用できません。
transcribe-audio-missing = 録音の音声データが見つかりません。
transcribe-not-recording = このノートでは録音していません。
transcribe-auto-detect = 自動検出
recognize-no-handwriting = 選択範囲に手書き文字がありません。
recognize-unavailable = このデバイスでは手書き文字認識を使用できません。
recognize-math-disabled = 数式の変換は設定でオフになっています。
recognize-nothing = テキストが認識されませんでした。
recognize-ocr-unavailable = 画像内のテキスト認識は使用できません。
graph-not-a-function = 「{ $expression }」は x の関数ではありません。
graph-unreadable = この式を読み取れません。
graph-key-root = { $name } の根
graph-key-minimum = { $name } の極小値
graph-key-maximum = { $name } の極大値
graph-key-intersection = 交点 { $f } ∩ { $g }

## 同期

sync-disabled = 同期オフ
sync-connecting = 接続中…
sync-synced = 最新の状態
sync-offline = オフライン
sync-note-reloaded = ノートをサーバーから再読み込みしました。もう一度開いてください。
sync-change-rejected = サーバーが変更を拒否しました。
sync-connection-error = 接続できません：{ $detail }

## 学習

study-due-under-minute = < 1分
study-unknown-extension = 認識できない形式です。.txt、.csv、.apkg ファイルを使用してください。

## テンプレートとツール

template-day = 1日
template-todo = ToDo リスト
template-month = 月
template-cornell = コーネル式ノート
template-timeline = タイムライン
template-music = 五線譜
template-tablature = タブ譜（6弦）
template-engineering = 方眼（技術用）
template-dot-grid = ドット方眼
template-category-creative = クリエイティブ
template-my-week = 今週の予定
template-my-day = 今日の予定
template-priorities = 優先事項
template-deadline = 期限
template-cues = キーワードと質問
template-summary = まとめ
template-empty = このテンプレートは空です。
tool-selection = 選択
tool-insert = 挿入
tool-study-tape = 暗記テープ
tool-ruler = 定規
tool-laser = レーザーポインタ
tool-arrow = 矢印

## 読み込みと書き出し

import-pdf-unreadable = この PDF を開けません。
import-ntb-unreadable = この .ntb ファイルを開けません。
import-legacy-unreadable = この iOS ノートを開けません。
import-image-format = 認識できない画像形式です。
import-image-format-named = 「{ $name }」：認識できない画像形式です。
import-image-unreadable-named = 「{ $name }」：画像を読み込めません。
import-office-failed = Office 書類を変換できませんでした。
import-pdf-pending = PDF の読み込みは近日対応予定です。
export-pdf-failed = PDF の書き出しに失敗しました。
export-ntb-failed = .ntb の書き出しに失敗しました。
export-render-failed = ページを描画できませんでした。
export-no-image = 書き出す画像がありません。
export-font-unreadable = 書き出し用のフォントを読み込めませんでした。

## AI

ai-error-server-missing-title = サーバーが設定されていません
ai-error-server-missing-body = AI を使用するには、設定 › 同期 でサーバーのアドレスを入力してください。
ai-error-offline-title = 接続されていません
ai-error-offline-body = 接続を確認してから、もう一度お試しください。
ai-error-session-title = セッションの有効期限が切れました
ai-error-session-body = 設定 › 同期 でもう一度サインインしてください。
ai-error-quota-title = AI の利用上限に達しました
ai-error-quota-resets = 利用枠は{ $date }に更新されます。
ai-error-quota-lifetime = この利用枠は更新されません。
ai-error-capability-title = この機能はご利用のプランに含まれていません
ai-error-capability-body = 使用するにはプランをアップグレードしてください。
ai-error-disabled-title = AI はオフです
ai-error-disabled-body = このアカウント、または組織によって AI がオフになっています。
ai-error-context-title = 情報が不足しています
ai-error-context-body = ノートに回答に必要な内容が十分にありません。
ai-error-too-short-title = 短すぎます
ai-error-too-short-body = クイズや単語カードを作るには、{ $count }語以上が必要です。ノートに追記してから、もう一度お試しください。
ai-error-too-long-title = ノートが非常に長いです
ai-error-too-long-body = 最初の{ $count }語のみが使用されます。
ai-error-no-transcript-title = 文字起こしがありません
ai-error-no-transcript-body = ノートを補完するには、このノートで録音して文字起こしを行ってください。
ai-error-note-missing-title = ノートがまだサーバーにありません
ai-error-note-missing-body = ノートを同期してから、もう一度お試しください。
ai-error-model-title = モデルから応答がありませんでした
ai-error-model-body = しばらくしてから、もう一度お試しください。
ai-error-superseded-title = リクエストが置き換えられました
ai-error-superseded-body = より新しいリクエストに置き換えられました。
ai-error-cancelled = キャンセルしました
ai-error-busy = サーバーが混み合っています。しばらくしてから、もう一度お試しください。
ai-error-turn-conflict-title = 会話が別の場所で変更されました
ai-error-turn-conflict-body = 会話が別のデバイスで変更されたため、再読み込みしました。
ai-error-interrupted-title = 回答が中断されました
ai-error-interrupted-body = 回答の途中で接続が切れました。
ai-error-no-captions-title = 字幕がありません
ai-error-no-captions-body = このビデオには使用できる字幕がありません。
ai-error-youtube-off-title = YouTube の読み込みは利用できません
ai-error-youtube-off-body = サーバーがビデオを読み込むように設定されていません。
ai-error-convert-off-title = 変換は利用できません
ai-error-convert-off-body = サーバーは Office 書類を変換できません。
ai-error-too-large-title = ファイルが大きすぎます
ai-error-stale-title = 処理中にノートが変更されました
ai-error-stale-body = 編集内容は保持されています。補完をもう一度実行してください。
ai-error-max-images = 1つのメッセージにつき画像は4枚までです。
ai-error-images-only-title = 画像のみ
ai-error-images-only-body = その他のファイルは、ライブラリからノートとして読み込んでください。
ai-error-image-too-large-title = 画像が大きすぎます
ai-error-image-too-large-body = 画像1枚につき20 MBまでです。
ai-error-uploading-title = 画像をアップロード中です
ai-error-uploading-body = 画像のアップロードが完了するまでお待ちください。
ai-error-nothing-to-insert-title = 挿入する内容がありません
ai-error-nothing-to-insert-body = 先にコンテンツを生成してください。
ai-error-outdated-title = アップデートが必要です
ai-error-outdated-body = この Dowze Note のバージョンはサーバーに対して古すぎます。
ai-error-generic-title = 問題が発生しました
ai-error-generic-body = コード：{ $code }
ai-progress-summary = 要約を作成中…
ai-progress-key-points = 要点を抽出中…
ai-progress-actions = アクション項目を抽出中…
ai-progress-quiz = クイズを準備中…
ai-progress-flashcards = 単語カードを準備中…
ai-progress-blanks = 穴埋め問題を準備中…
ai-progress-finish = ノートを読み込み中…
ai-progress-thinking = 考え中…
ai-progress-waiting = 待機中…
ai-progress-retry = 再試行中…
ai-progress-searching = ノートを検索中…
ai-progress-indexing = チャット用にノートを準備中…
ai-progress-youtube = ビデオを読み込み中…
ai-progress-captions = 字幕を読み込み中…
ai-progress-upload = 書類をアップロード中…
ai-progress-convert = PDF に変換中…
ai-progress-download = PDF をダウンロード中…
ai-failed = 失敗しました：{ $detail }
ai-approve-record = チャットに録音の開始を許可しますか？
ai-approve-open-note = チャットにノートを開くことを許可しますか？
ai-approve-create-note-named = チャットにノート「{ $title }」の作成を許可しますか？
ai-approve-create-note = チャットにノートの作成を許可しますか？
ai-approve-read-note = チャットにノートの読み取りを許可しますか？
ai-approve-open-study = チャットに学習モードを開くことを許可しますか？
ai-approve-tool = チャットに「{ $tool }」の使用を許可しますか？
ai-tool-record-ok = 録音を開始しました
ai-tool-record-denied = 録音を拒否しました
ai-tool-open-ok = ノートを開きました
ai-tool-open-denied = ノートを開くことを拒否しました
ai-tool-create-ok = ノートを作成しました
ai-tool-create-denied = 作成を拒否しました
ai-tool-read-ok = ノートを読み取りました
ai-tool-read-denied = 読み取りを拒否しました
ai-tool-study-ok = 学習を開きました
ai-tool-ok = 操作を許可しました
ai-tool-denied = 操作を拒否しました
ai-usage-actions = AI アクション
ai-usage-summaries = 要約
ai-usage-uploads = 送信した画像
ai-usage-youtube = YouTube の読み込み
ai-usage-flashcards = 読み込んだ単語カード
ai-usage-transcription = 文字起こし（秒）
ai-usage-unlimited = AI：無制限
ai-new-conversation = 新しい会話
ai-todo = ToDo
ai-youtube-invalid = この YouTube リンクは無効です。
ai-youtube-imported = ビデオを読み込みました
ai-youtube-imported-body = 「{ $title }」を読み込みました。ノートは次回の同期で届きます。
ai-document-converted = 書類を変換しました
ai-deck-added = { $count ->
   *[other] デッキ「{ $deck }」（{ $count }枚のカード）をノートに追加しました。次回の同期で届きます。
}
ai-connector-default-name = AI アプリ
ai-connector-scope-search = ノートを検索
ai-connector-scope-read = ノートとその要約を読み取る
ai-connector-scope-transcripts = 文字起こしを読み取る
ai-error-busy-title = サーバーが混み合っています
ai-index-ready = チャットの準備ができたノート：{ $count }件
ai-notice-prefix = AI：{ $text }
ai-usage-badge = AI：{ $used } / { $limit }
ai-usage-other = カウンター
ai-deck-default-name = カード
ai-report-reason-inaccurate = 不正確または誤解を招く
ai-report-reason-harmful = 有害
ai-report-reason-offensive = 攻撃的または憎悪的
ai-report-reason-sexual = 性的なコンテンツ
ai-report-reason-self-harm = 自傷行為
ai-report-reason-privacy = プライバシーの侵害
ai-report-reason-copyright = 著作権
ai-report-reason-other = その他
ai-report-unknown-reason = 不明な報告理由
ai-report-answer-missing-title = 回答が見つかりません
ai-report-answer-missing-body = この回答はまだサーバーに保存されていません。
ai-report-result-missing = 結果が見つかりません
ai-report-sent = ありがとうございます。報告を送信しました。
ai-report-already = この回答はすでに報告済みです。
ai-report-rate-title = 報告が多すぎます
ai-report-rate-body = 本日の報告の上限に達しました。明日もう一度お試しください。

## カレンダー

calendar-new-course = 新しい授業
calendar-meeting = 会議
calendar-event = イベント
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = { $date }のアクション項目
calendar-recurrence-daily = 毎日
calendar-recurrence-weekdays = 平日
calendar-recurrence-weekends = 週末
calendar-recurrence-every-two-weeks = 隔週
calendar-recurrence-weekly = 毎週
calendar-recurrence-monthly = 毎月
calendar-recurrence-yearly = 毎年
calendar-recurrence-frequent = 1日に複数回
calendar-recurrence-recurring = 繰り返し
calendar-happening-now = 開催中
calendar-starting-soon = まもなく
calendar-no-more-today = 今日の予定はもうありません
calendar-coming-up = 今後の予定
calendar-start-note = ノートを開始
calendar-start-note-for = { $title }のノートを開始
calendar-open-note = ノートを開く
calendar-record = 録音
calendar-join = 会議に参加
calendar-join-prompt = 会議にも参加しますか？
calendar-reminder-title = { $title }が始まります
calendar-reminder-title-untitled = 通話が始まります
calendar-reminder-subtitle = 新しいノートに録音しましょう。
calendar-reminder-mute-cant-record = 録音できない
calendar-reminder-mute-no-notes = ノートは不要
calendar-recording-consent = 録音することで、参加者に伝えたことを確認したものとみなされます。
calendar-connect-title = カレンダーを接続
calendar-connecting = 接続中…
calendar-finish-in-browser = ブラウザで接続を完了してから、ここに戻ってください。
calendar-connected-as = { $service }に{ $email }として接続済み
calendar-link-connected-to = { $host }に接続済み
calendar-sync-complete = カレンダーを同期しました。
calendar-sync-failed = カレンダーの同期に失敗しました。
calendar-disconnect-failed = 接続を解除できませんでした。もう一度お試しください。
calendar-connect-failed = 接続を開始できませんでした。もう一度お試しください。
calendar-microsoft-revoke-hint = アクセス権を完全に削除するには、Microsoft アカウントの設定を開いてください。
calendar-link-invalid = このリンクは無効です。
calendar-link-not-calendar = このリンクは Web ページを開きます。末尾が .ics のリンクを貼り付けてください。
calendar-link-failed = カレンダーを読み込めませんでした。もう一度お試しください。
calendar-link-too-large = このカレンダーは大きすぎます。
calendar-state-not-connected = カレンダーを接続すると、授業や会議ごとにノートが用意されます。
calendar-state-no-calendar = カレンダーがない場合は、イベントを自分で追加してください。
calendar-state-loading = イベントを読み込み中…
calendar-state-no-events = このカレンダーにはイベントがありません。
calendar-state-no-access = Dowze Note はカレンダーを参照できません。再接続して、カレンダーへのアクセスを許可してください。
calendar-state-reconnect = イベントを表示するには、カレンダーを再接続してください。
calendar-state-load-failed = カレンダーを読み込めませんでした。もう一度お試しください。
calendar-form-missing-name = イベントの名前を入力してください。
calendar-form-missing-time = 時刻を選択してください。
calendar-form-missing-date = 日付または繰り返す曜日を選択してください。
calendar-error-server-required = この機能を使用するにはサインインしてください。
calendar-error-unknown-event = イベントが見つかりません。
calendar-error-unknown-course = 授業が見つかりません。
calendar-error-empty-name = 名前を空にすることはできません。
calendar-error-past-date = この日付はすでに過ぎています。
calendar-error-folder-not-created = フォルダを作成できませんでした。
calendar-error-no-card = 表示中のリマインダーはありません。
calendar-error-no-file = ファイルが選択されていません。
calendar-error-no-retry = 再試行できません。
calendar-error-no-review = 確認する項目はありません。
calendar-error-nothing-to-add = 追加する項目はありません。
calendar-error-adding = 追加中…
calendar-error-folder-deleted = フォルダは削除されました。
syllabus-analyzing-title = シラバスを読み込み中…
syllabus-analyzing-body = 授業、試験、締め切りを探しています。
syllabus-not-syllabus-title = シラバスではないようです
syllabus-not-syllabus-body = 授業時間、試験、締め切りが記載された書類をお試しください。
syllabus-invalid-pdf-title = ファイルを読み込めません
syllabus-invalid-pdf-body = このファイルは PDF として開けません。もう一度書き出すか、別のファイルを選択してください。
syllabus-too-large-title = ファイルが大きすぎます
syllabus-too-large-body = シラバスは{ $limit }までです。
syllabus-rate-limited-title = 1時間あたりの上限に達しました
syllabus-rate-limited-body = 短時間に多くのシラバスを読み込みました。
syllabus-retry-at = { $time }以降にもう一度お試しください。
syllabus-unavailable-title = 利用できません
syllabus-unavailable-body = このアカウントではシラバスの読み込みは提供されていません。
syllabus-busy-title = サーバーが混み合っています
syllabus-busy-body = 現在、多くのシラバスを処理しています。しばらくしてから、もう一度お試しください。
syllabus-network-blocked = ネットワークが読み込みをブロックしている可能性があります。別のネットワークをお試しください。
syllabus-generic-error = 問題が発生しました。もう一度お試しください。
syllabus-import-anyway = 書類をノートとして読み込む
syllabus-report = 問題を報告
syllabus-banner-review = 授業と日付を確認してください。カレンダーに追加されます。
syllabus-banner-all-past = すべて過去の予定のため、何も追加されません。
syllabus-banner-no-dates = 授業名を確認してください。
syllabus-no-classes = 授業が見つかりません。
syllabus-classes-all-past = これらの授業は終了しています。
syllabus-no-dates = 今後の日付はありません。
syllabus-dates-all-past = すべての日付が過ぎています。
syllabus-end-before-start = 終了時刻は開始時刻より後にしてください。
syllabus-fill-required = 保存するには必須項目を入力してください。
syllabus-add-course = 授業を追加

## プランと購入

billing-current-plan = 現在のプラン
billing-renews-on = { $date }に自動更新
billing-expires-on = { $date }に期限切れ
billing-ends-on = { $date }に終了
billing-trial-ends = { $count ->
   *[other] 無料体験：残り{ $count }日
}
billing-trial-ends-today = 無料体験は今日で終了します。
billing-payment-issue = 支払いに失敗しました。{ $date }までに支払い方法を更新してください。
billing-manage = サブスクリプションを管理
billing-managed-by-apple = このサブスクリプションは Apple により、Apple アカウントの設定で管理されています。
billing-managed-by-google = このサブスクリプションは Google Play で管理されています。
billing-contact-admin = 組織の管理者に連絡してください。
billing-note-limit = ノートの上限
billing-note-count = { $used } / { $limit } ノート
billing-note-limit-reached = プランのノート上限に達しました。
billing-ai-usage = AI の使用量
billing-ai-usage-percent = { $percent }% 使用済み
billing-ai-resets-on = { $date }に更新
billing-ai-never-resets = 更新されません
billing-upgrade = アップグレード
billing-restore = 購入を復元
billing-start-trial = 無料で試す
billing-subscribed-title = { $plan }へようこそ
billing-activating = サブスクリプションを有効にしています…
billing-pending = 購入は承認待ちです。
billing-org-inactive-title = 組織のサブスクリプションが無効です
billing-org-inactive-owner = 続けるには請求情報を更新してください。
billing-org-inactive-member = 組織の所有者に連絡してください。
billing-org-inactive-notes = ノートは引き続き閲覧できます。
paywall-note-limit-title = ノートの上限に達しました
paywall-note-limit-body = { $allowed ->
    [0] ノートをさらに作成するには、プランをアップグレードしてください。
   *[other] あと{ $allowed }件のノートを作成できます。アップグレードすると上限がなくなります。
}
paywall-recover-blocked = 上限に達している間は、これらのノートを復元できません。
paywall-capability-title = 上位プランで利用可能
paywall-quota-monthly = 今月の利用枠を使い切りました。{ $date }に更新されます。
paywall-quota-lifetime = 利用枠を使い切りました。この利用枠は更新されません。
paywall-history-locked = { $days ->
   *[other] ご利用のプランには{ $days }日分の履歴が含まれます。
}
paywall-flashcard-limit = { $remaining ->
   *[other] あと{ $remaining }枚のカードを読み込めます。
}
purchase-error-cancelled = 購入をキャンセルしました。
purchase-error-not-allowed = このデバイスでは購入がオフになっています。
purchase-error-unavailable = この商品は利用できません。
purchase-error-other-account = この購入は別の Dowze Note アカウントに属しています。
purchase-error-invalid = 購入を確認できませんでした。
purchase-error-store = アプリストアが応答していません。
purchase-error-network = 購入するにはインターネット接続が必要です。
purchase-error-session-expired = 支払いセッションの有効期限が切れました。もう一度やり直してください。
purchase-error-no-subscription = 管理するサブスクリプションがありません。

## ツール、図形、テンプレート（ラベル）

tool-pen = ペン
tool-pencil = 鉛筆
tool-highlighter = 蛍光ペン
tool-calligraphy = カリグラフィーペン
tool-eraser = 消しゴム
tool-shapes = 図形
tool-text = テキスト
tool-hand = 移動
tool-zoom = ルーペ
tool-comment = コメント
tool-record = 録音
shape-line = 直線
shape-rectangle = 長方形
shape-ellipse = 楕円
shape-triangle = 三角形
shape-star = 星
shape-diamond = ひし形
shape-polygon = 多角形
template-week = 週
template-hexagons = 六角形
template-storyboard = 絵コンテ
template-category-organization = 計画
template-category-study = 学習
template-category-music = 音楽
template-category-grids = 方眼

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = セッションの有効期限が切れました
sync-update-required = アップデートが必要です
sync-asset-rejected = 添付ファイルがサーバーに拒否されました。
sync-asset-retry = 添付ファイルが不完全な状態で届きました。再試行しています。
sync-request-failed = 同期リクエストに失敗しました（ステータス { $status }）。
sync-log-unreadable = 同期ログを読み取れません。
editor-sample-outside-stroke = このサンプルは現在のストロークに含まれていません。
recognize-language-unsupported = 言語 { $language } には対応していません。
recognize-math-blocks-unavailable = このバージョンでは数式ブロックを利用できません。

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = 無料
plan-name-notes = ノート
plan-name-study = 学習
plan-name-study-max = 学習 Max
plan-name-team = チーム
plan-name-team-max = チーム Max
plan-name-school = 学校
plan-name-perpetual = 買い切り
plan-name-unlimited = セルフホスト
recognize-model-too-long = { $file }: 応答が想定より長すぎます
recognize-model-incomplete = { $file }: ダウンロードが不完全です（{ $have } / { $size } バイト）
recognize-model-checksum = チェックサムが一致しません: { $file }
