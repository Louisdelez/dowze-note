# Dowze Note — Simplified Chinese catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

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
weekday-short-1 = 周一
weekday-short-2 = 周二
weekday-short-3 = 周三
weekday-short-4 = 周四
weekday-short-5 = 周五
weekday-short-6 = 周六
weekday-short-7 = 周日
date-short = { $month }{ $day }日
date-long = { $year }年{ $month }{ $day }日
date-weekday = { $month }{ $day }日{ $weekday }
clock-style = h24
time-am = 上午
time-pm = 下午
relative-now = 刚刚
relative-minutes-ago = { $count ->
   *[other] { $count }分钟前
}
relative-hours-ago = { $count ->
   *[other] { $count }小时前
}
relative-days-ago = { $count ->
   *[other] { $count }天前
}
relative-in-minutes = { $count ->
   *[other] { $count }分钟后
}
relative-in-hours = { $count ->
   *[other] { $count }小时后
}
relative-in-days = { $count ->
   *[other] { $count }天后
}
relative-today-at = 今天 { $time }
relative-yesterday-at = 昨天 { $time }
relative-tomorrow-at = 明天 { $time }
day-today = 今天
day-tomorrow = 明天
day-yesterday = 昨天
duration-under-minute = 不到 1 分钟
duration-minutes-short = { $count }分钟
duration-hours-short = { $count }小时
duration-days-short = { $count }天
duration-months = { $count ->
   *[other] { $count }个月
}
duration-years = { $count ->
   *[other] { $count }年
}

## 资料库

library-all-notes = 所有笔记
library-recents = 最近
library-favorites = 收藏
library-unfiled = 未归档
library-unfiled-one = 未归档
library-trash = 最近删除
library-shared-with-me = 与我共享
library-my-library = 我的资料库
library-empty-all = 你的笔记和导入内容会显示在这里。
library-empty-folder = 文件夹“{ $name }”是空的。
library-empty-search = 没有符合此搜索的结果。
library-empty-trash = 删除的笔记会在这里保留 30 天。
library-empty-favorites = 将笔记标记为收藏，即可在这里找到它们。
library-empty-recents = 你打开过的笔记会显示在这里。
library-search-results = “{ $query }”的搜索结果
library-untitled-divider = 未命名分隔栏
library-untitled-subject = 未命名主题
library-untitled-folder = 未命名文件夹
library-untitled-note = 未命名笔记
library-dated-note = { $date }的笔记
library-untitled = 未命名
library-folders = 文件夹
library-copy-title = { $title }（副本）
library-export-archive-name = Dowze Note 资料库.zip
library-folder-not-found = 找不到文件夹。
library-folder-too-deep = 文件夹最多只能嵌套六层。
library-move-impossible = 无法移动：会造成循环或层级过多。

## 编辑器

editor-unknown-panel = 此视图已不存在。
editor-invalid-id = 标识符无效。
editor-unknown-sticker = 找不到贴纸。
editor-unknown-template = 找不到模板。
editor-no-thumbnail = 没有可用的缩略图。
editor-select-two = 请至少选择两个项目。
editor-no-group = 所选内容中没有群组。
editor-empty-selection = 未选择任何内容。
editor-select-one-image = 请只选择一张图片。
editor-feature-unavailable = 此功能在这里不可用。
editor-last-page = 无法删除最后一页。
editor-unknown-page = 找不到页面。
editor-image-unreadable = 无法读取此图片。
editor-no-strokes-in-image = 图片中未找到笔迹。
editor-no-image-selected = 未选择图片。
editor-image-missing = 存储中缺少此图片。
editor-unknown-tool = 未知工具。
editor-templates-whiteboard = 模板不适用于白板。
editor-unknown-deck = 找不到抽认卡组。
editor-unknown-card = 找不到抽认卡。
editor-no-text-editing = 当前没有正在编辑的文本。
editor-no-table-cell = 当前没有正在编辑的表格单元格。
editor-not-a-formula = 这不是公式。
editor-pageless-hint = 切换到无分页布局，即可在页面之外书写。
editor-read-only = 此笔记为只读。
editor-no-open-note = 没有打开的笔记。

## 音频

audio-recording-elsewhere = 另一则笔记中已有录音正在进行。
audio-recording-other-tab = 另一个标签页中正在录音。
audio-mic-permission-denied = Dowze Note 无法使用麦克风。请在系统设置中允许访问。
audio-no-microphone = 没有可用的麦克风。请连接或打开麦克风。
audio-mic-in-use = 另一个应用正在使用麦克风。
audio-format-unsupported = 不支持此音频格式。
audio-could-not-start = 录音未能开始。请重试。
audio-mic-muted = 麦克风已静音：当前没有录到任何声音。
audio-mic-unplugged = 麦克风已断开。录音已停止并保存。
audio-error = 录音出现问题。
audio-error-detail = 录音出现问题：{ $detail }
audio-playback-failed = 无法播放此录音。
audio-stopped = 录音已停止。
audio-input-from = 正在通过 { $device } 录音
audio-poor-input = 输入的声音质量较差。
audio-no-sound = 没有收到声音。
audio-stopped-silence = 静音 15 分钟后，录音已停止。
audio-stopped-meeting-ended = 会议已结束，录音已停止。
audio-stopped-note-deleted = 笔记已被删除，录音已停止。
audio-recording-deleted = 录音已删除。
audio-recovered = 已恢复一段中断的录音。
audio-cannot-delete-recording-note = 笔记正在录音时无法删除。
audio-still-saving = 请稍候：录音仍在保存中。
audio-recording-in-progress = 正在录音。
audio-stop-before-update = 请先停止录音，再安装更新。
audio-system-audio-unavailable = 无法使用电脑音频。请在系统设置中允许 Dowze Note 访问。
audio-unavailable = 音频不可用。
audio-unknown-recording = 找不到录音。

## 转写与识别

transcribe-unknown-language = 未知语言。
transcribe-unknown-model = 未知转写模型。
transcribe-no-note = 没有笔记。
transcribe-unknown-recording = 找不到录音。
transcribe-cut-passage = 已从录音中移除的片段
transcribe-local-unavailable-web = 在网页版中，转写在服务器上进行。
transcribe-local-unavailable = 设备端转写不可用。
transcribe-audio-missing = 录音的音频缺失。
transcribe-not-recording = 此笔记中没有正在进行的录音。
transcribe-auto-detect = 自动检测
recognize-no-handwriting = 所选内容中没有手写内容。
recognize-unavailable = 此设备不支持手写识别。
recognize-math-disabled = 数学公式转换已在设置中关闭。
recognize-nothing = 未识别到任何文本。
recognize-ocr-unavailable = 图片文字识别不可用。
graph-not-a-function = “{ $expression }”不是关于 x 的函数。
graph-unreadable = 无法读取此表达式。
graph-key-root = { $name } 的根
graph-key-minimum = { $name } 的最小值
graph-key-maximum = { $name } 的最大值
graph-key-intersection = 交点 { $f } ∩ { $g }

## 同步

sync-disabled = 同步已关闭
sync-connecting = 正在连接…
sync-synced = 已是最新
sync-offline = 离线
sync-note-reloaded = 笔记已从服务器重新载入。请重新打开。
sync-change-rejected = 服务器拒绝了一项更改。
sync-connection-error = 无法连接：{ $detail }

## 学习

study-due-under-minute = < 1 分钟
study-unknown-extension = 无法识别的格式。请使用 .txt、.csv 或 .apkg 文件。

## 模板与工具箱

template-day = 日
template-todo = 待办事项
template-month = 月
template-cornell = 康奈尔笔记
template-timeline = 时间线
template-music = 五线谱
template-tablature = 六线谱（6 弦）
template-engineering = 工程网格
template-dot-grid = 点阵
template-category-creative = 创意
template-my-week = 我的一周
template-my-day = 我的一天
template-priorities = 优先事项
template-deadline = 截止
template-cues = 提示与问题
template-summary = 总结
template-empty = 此模板为空。
tool-selection = 选择
tool-insert = 插入
tool-study-tape = 学习遮挡条
tool-ruler = 直尺
tool-laser = 激光笔
tool-arrow = 箭头

## 导入与导出

import-pdf-unreadable = 无法打开此 PDF。
import-ntb-unreadable = 无法打开此 .ntb 文件。
import-legacy-unreadable = 无法打开此 iOS 笔记。
import-image-format = 无法识别的图片格式。
import-image-format-named = “{ $name }”：无法识别的图片格式。
import-image-unreadable-named = “{ $name }”：无法读取图片。
import-office-failed = 无法转换此 Office 文档。
import-pdf-pending = PDF 导入功能即将推出。
export-pdf-failed = PDF 导出失败。
export-ntb-failed = .ntb 导出失败。
export-render-failed = 无法渲染页面。
export-no-image = 没有可导出的图片。
export-font-unreadable = 无法载入导出字体。

## AI

ai-error-server-missing-title = 未设置服务器
ai-error-server-missing-body = 请在“设置 › 同步”中输入服务器地址以使用 AI。
ai-error-offline-title = 无网络连接
ai-error-offline-body = 请检查网络连接，然后重试。
ai-error-session-title = 会话已过期
ai-error-session-body = 请在“设置 › 同步”中重新登录。
ai-error-quota-title = 你已达到 AI 使用上限
ai-error-quota-resets = 你的额度将于 { $date } 重置。
ai-error-quota-lifetime = 此额度不会重置。
ai-error-capability-title = 你的方案不包含此功能
ai-error-capability-body = 升级方案即可使用。
ai-error-disabled-title = AI 已关闭
ai-error-disabled-body = 此帐户或你的组织已关闭 AI。
ai-error-context-title = 信息不足
ai-error-context-body = 你的笔记内容不足以回答。
ai-error-too-short-title = 内容太短
ai-error-too-short-body = 测验或抽认卡至少需要 { $count } 个字词。请补充笔记后重试。
ai-error-too-long-title = 笔记很长
ai-error-too-long-body = 仅使用前 { $count } 个字词。
ai-error-no-transcript-title = 没有转写稿
ai-error-no-transcript-body = 在此笔记中录音并转写，即可补全你的笔记。
ai-error-note-missing-title = 笔记尚未上传到服务器
ai-error-note-missing-body = 请同步笔记，然后重试。
ai-error-model-title = 模型没有响应
ai-error-model-body = 请稍后重试。
ai-error-superseded-title = 请求已被替换
ai-error-superseded-body = 一个更新的请求取代了它。
ai-error-cancelled = 已取消
ai-error-busy = 服务器非常繁忙。请稍后重试。
ai-error-turn-conflict-title = 对话已在其他地方更改
ai-error-turn-conflict-body = 对话已在另一台设备上更改，并已重新载入。
ai-error-interrupted-title = 回答已中断
ai-error-interrupted-body = 回答过程中连接已断开。
ai-error-no-captions-title = 没有字幕
ai-error-no-captions-body = 此视频没有可用的字幕。
ai-error-youtube-off-title = YouTube 导入不可用
ai-error-youtube-off-body = 服务器未设置视频导入功能。
ai-error-convert-off-title = 转换不可用
ai-error-convert-off-body = 服务器无法转换 Office 文档。
ai-error-too-large-title = 文件太大
ai-error-stale-title = 处理过程中笔记已更改
ai-error-stale-body = 你的编辑已保留。请重新运行补全。
ai-error-max-images = 每条消息最多 4 张图片。
ai-error-images-only-title = 仅限图片
ai-error-images-only-body = 其他文件请从资料库中作为笔记导入。
ai-error-image-too-large-title = 图片太大
ai-error-image-too-large-body = 每张图片最大 20 MB。
ai-error-uploading-title = 图片正在上传
ai-error-uploading-body = 请等待图片上传完成。
ai-error-nothing-to-insert-title = 没有可插入的内容
ai-error-nothing-to-insert-body = 请先生成内容。
ai-error-outdated-title = 需要更新
ai-error-outdated-body = 此版本的 Dowze Note 对服务器而言过旧。
ai-error-generic-title = 出现问题
ai-error-generic-body = 代码：{ $code }
ai-progress-summary = 正在撰写摘要…
ai-progress-key-points = 正在查找要点…
ai-progress-actions = 正在查找待办事项…
ai-progress-quiz = 正在准备测验…
ai-progress-flashcards = 正在准备抽认卡…
ai-progress-blanks = 正在准备填空题…
ai-progress-finish = 正在阅读你的笔记…
ai-progress-thinking = 正在思考…
ai-progress-waiting = 正在等待…
ai-progress-retry = 正在重试…
ai-progress-searching = 正在搜索你的笔记…
ai-progress-indexing = 正在为聊天准备你的笔记…
ai-progress-youtube = 正在导入视频…
ai-progress-captions = 正在读取字幕…
ai-progress-upload = 正在上传文档…
ai-progress-convert = 正在转换为 PDF…
ai-progress-download = 正在下载 PDF…
ai-failed = 失败：{ $detail }
ai-approve-record = 允许聊天开始录音吗？
ai-approve-open-note = 允许聊天打开笔记吗？
ai-approve-create-note-named = 允许聊天创建笔记“{ $title }”吗？
ai-approve-create-note = 允许聊天创建笔记吗？
ai-approve-read-note = 允许聊天读取笔记吗？
ai-approve-open-study = 允许聊天打开学习模式吗？
ai-approve-tool = 允许聊天使用“{ $tool }”吗？
ai-tool-record-ok = 已开始录音
ai-tool-record-denied = 已拒绝录音
ai-tool-open-ok = 已打开笔记
ai-tool-open-denied = 已拒绝打开
ai-tool-create-ok = 已创建笔记
ai-tool-create-denied = 已拒绝创建
ai-tool-read-ok = 已读取笔记
ai-tool-read-denied = 已拒绝读取
ai-tool-study-ok = 已打开学习模式
ai-tool-ok = 已允许操作
ai-tool-denied = 已拒绝操作
ai-usage-actions = AI 操作
ai-usage-summaries = 摘要
ai-usage-uploads = 已发送的图片
ai-usage-youtube = YouTube 导入
ai-usage-flashcards = 已导入的抽认卡
ai-usage-transcription = 转写（秒）
ai-usage-unlimited = AI：无限制
ai-new-conversation = 新对话
ai-todo = 待办
ai-youtube-invalid = 此 YouTube 链接无效。
ai-youtube-imported = 视频已导入
ai-youtube-imported-body = “{ $title }”已导入：笔记将在下次同步时出现。
ai-document-converted = 文档已转换
ai-deck-added = { $count ->
   *[other] 卡组“{ $deck }”（{ $count } 张卡片）已添加到笔记中，将在下次同步时出现。
}
ai-connector-default-name = 一个 AI 应用
ai-connector-scope-search = 搜索你的笔记
ai-connector-scope-read = 读取你的笔记及其摘要
ai-connector-scope-transcripts = 读取你的转写稿
ai-error-busy-title = 服务器繁忙
ai-index-ready = { $count } 条笔记可用于对话
ai-notice-prefix = AI：{ $text }
ai-usage-badge = AI：{ $used } / { $limit }
ai-usage-other = 计数器
ai-deck-default-name = 卡片
ai-report-reason-inaccurate = 不准确或误导
ai-report-reason-harmful = 有害
ai-report-reason-offensive = 冒犯或仇恨
ai-report-reason-sexual = 色情内容
ai-report-reason-self-harm = 自我伤害
ai-report-reason-privacy = 侵犯隐私
ai-report-reason-copyright = 版权
ai-report-reason-other = 其他
ai-report-unknown-reason = 未知的举报原因
ai-report-answer-missing-title = 找不到该回答
ai-report-answer-missing-body = 该回答尚未保存到服务器。
ai-report-result-missing = 找不到结果
ai-report-sent = 谢谢：你的举报已发送。
ai-report-already = 你已经举报过这个回答。
ai-report-rate-title = 举报次数过多
ai-report-rate-body = 你已达到今天的举报上限。请明天再试。

## 日历

calendar-new-course = 新课程
calendar-meeting = 会议
calendar-event = 日程
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = { $date }的待办事项
calendar-recurrence-daily = 每天
calendar-recurrence-weekdays = 工作日
calendar-recurrence-weekends = 周末
calendar-recurrence-every-two-weeks = 每两周
calendar-recurrence-weekly = 每周
calendar-recurrence-monthly = 每月
calendar-recurrence-yearly = 每年
calendar-recurrence-frequent = 每天多次
calendar-recurrence-recurring = 重复
calendar-happening-now = 进行中
calendar-starting-soon = 即将开始
calendar-no-more-today = 今天没有其他安排
calendar-coming-up = 即将到来
calendar-start-note = 新建笔记
calendar-start-note-for = 为“{ $title }”新建笔记
calendar-open-note = 打开笔记
calendar-record = 录音
calendar-join = 加入会议
calendar-join-prompt = 同时加入会议吗？
calendar-reminder-title = { $title } 即将开始
calendar-reminder-title-untitled = 一个通话即将开始
calendar-reminder-subtitle = 在新笔记中录音。
calendar-reminder-mute-cant-record = 我无法录音
calendar-reminder-mute-no-notes = 我不需要笔记
calendar-recording-consent = 开始录音即表示你确认已告知参与者。
calendar-connect-title = 连接日历
calendar-connecting = 正在连接…
calendar-finish-in-browser = 请在浏览器中完成连接，然后返回此处。
calendar-connected-as = 已以 { $email } 身份连接到 { $service }
calendar-link-connected-to = 已连接到 { $host }
calendar-sync-complete = 日历已同步。
calendar-sync-failed = 日历同步失败。
calendar-disconnect-failed = 无法断开连接。请重试。
calendar-connect-failed = 无法开始连接。请重试。
calendar-microsoft-revoke-hint = 若要完全移除访问权限，请打开你的 Microsoft 帐户设置。
calendar-link-invalid = 此链接无效。
calendar-link-not-calendar = 此链接打开的是网页。请粘贴以 .ics 结尾的链接。
calendar-link-failed = 无法载入日历。请重试。
calendar-link-too-large = 此日历太大。
calendar-state-not-connected = 连接你的日历，为每节课或每场会议准备一则笔记。
calendar-state-no-calendar = 没有日历？自己添加日程吧。
calendar-state-loading = 正在载入日程…
calendar-state-no-events = 此日历中没有日程。
calendar-state-no-access = Dowze Note 无法查看你的日历。请重新连接并允许访问日历。
calendar-state-reconnect = 重新连接你的日历以查看日程。
calendar-state-load-failed = 无法载入日历。请重试。
calendar-form-missing-name = 请为日程命名。
calendar-form-missing-time = 请选择时间。
calendar-form-missing-date = 请选择日期或重复的日子。
calendar-error-server-required = 请登录以使用此功能。
calendar-error-unknown-event = 找不到日程。
calendar-error-unknown-course = 找不到课程。
calendar-error-empty-name = 名称不能为空。
calendar-error-past-date = 此日期已过。
calendar-error-folder-not-created = 无法创建文件夹。
calendar-error-no-card = 没有显示提醒。
calendar-error-no-file = 未选择文件。
calendar-error-no-retry = 无法重试。
calendar-error-no-review = 没有需要检查的内容。
calendar-error-nothing-to-add = 没有可添加的内容。
calendar-error-adding = 正在添加…
calendar-error-folder-deleted = 文件夹已被删除。
syllabus-analyzing-title = 正在读取你的课程大纲…
syllabus-analyzing-body = 正在查找课程、考试和截止日期。
syllabus-not-syllabus-title = 这似乎不是课程大纲
syllabus-not-syllabus-body = 请尝试包含上课时间、考试或截止日期的文档。
syllabus-invalid-pdf-title = 无法读取文件
syllabus-invalid-pdf-body = 此文件无法作为 PDF 打开。请重新导出或选择其他文件。
syllabus-too-large-title = 文件太大
syllabus-too-large-body = 课程大纲最大为 { $limit }。
syllabus-rate-limited-title = 已达每小时上限
syllabus-rate-limited-body = 你在短时间内导入了很多课程大纲。
syllabus-retry-at = 请在 { $time } 之后重试。
syllabus-unavailable-title = 不可用
syllabus-unavailable-body = 此帐户不提供课程大纲导入功能。
syllabus-busy-title = 服务器繁忙
syllabus-busy-body = 当前有大量课程大纲正在读取。请稍后重试。
syllabus-network-blocked = 你的网络可能阻止了导入。请尝试其他网络。
syllabus-generic-error = 出现问题。请重试。
syllabus-import-anyway = 将文档作为笔记导入
syllabus-report = 报告问题
syllabus-banner-review = 请检查课程和日期：它们将被添加到你的日历中。
syllabus-banner-all-past = 所有内容均已过去：不会添加任何内容。
syllabus-banner-no-dates = 请检查课程名称。
syllabus-no-classes = 未找到课程。
syllabus-classes-all-past = 这些课程已结束。
syllabus-no-dates = 没有即将到来的日期。
syllabus-dates-all-past = 所有日期均已过去。
syllabus-end-before-start = 结束时间必须晚于开始时间。
syllabus-fill-required = 请填写必填栏位后再保存。
syllabus-add-course = 添加课程

## 方案与购买

billing-current-plan = 当前方案
billing-renews-on = 将于 { $date } 自动续订
billing-expires-on = 将于 { $date } 到期
billing-ends-on = 将于 { $date } 结束
billing-trial-ends = { $count ->
   *[other] 试用：剩余 { $count } 天
}
billing-trial-ends-today = 你的试用今天结束。
billing-payment-issue = 付款失败。请在 { $date } 前更新付款方式。
billing-manage = 管理订阅
billing-managed-by-apple = 此订阅由 Apple 管理，请前往你的 Apple 帐户设置。
billing-managed-by-google = 此订阅在 Google Play 中管理。
billing-contact-admin = 请联系你所在组织的管理员。
billing-note-limit = 笔记上限
billing-note-count = { $used } / { $limit } 则笔记
billing-note-limit-reached = 你已达到方案的笔记上限。
billing-ai-usage = AI 使用量
billing-ai-usage-percent = 已使用 { $percent }%
billing-ai-resets-on = 将于 { $date } 重置
billing-ai-never-resets = 不会重置
billing-upgrade = 升级
billing-restore = 恢复购买
billing-start-trial = 免费试用
billing-subscribed-title = 欢迎使用 { $plan }
billing-activating = 正在激活你的订阅…
billing-pending = 购买正在等待批准。
billing-org-inactive-title = 你所在组织的订阅已失效
billing-org-inactive-owner = 请更新账单信息以继续使用。
billing-org-inactive-member = 请联系组织的所有者。
billing-org-inactive-notes = 你仍可查看自己的笔记。
paywall-note-limit-title = 已达笔记上限
paywall-note-limit-body = { $allowed ->
    [0] 升级方案即可创建更多笔记。
   *[other] 你还可以创建 { $allowed } 则笔记。升级即可取消限制。
}
paywall-recover-blocked = 达到上限时无法恢复这些笔记。
paywall-capability-title = 更高级的方案可用
paywall-quota-monthly = 你已用完本月额度。额度将于 { $date } 重置。
paywall-quota-lifetime = 你已用完额度，且该额度不会重置。
paywall-history-locked = { $days ->
   *[other] 你的方案包含 { $days } 天的历史记录。
}
paywall-flashcard-limit = { $remaining ->
   *[other] 你还可以导入 { $remaining } 张卡片。
}
purchase-error-cancelled = 购买已取消。
purchase-error-not-allowed = 此设备已关闭购买功能。
purchase-error-unavailable = 此产品不可用。
purchase-error-other-account = 此购买属于另一个 Dowze Note 帐户。
purchase-error-invalid = 无法验证此购买。
purchase-error-store = 应用商店没有响应。
purchase-error-network = 购买需要网络连接。
purchase-error-session-expired = 付款会话已过期。请重新开始。
purchase-error-no-subscription = 没有可管理的订阅。

## 工具、形状与模板（标签）

tool-pen = 钢笔
tool-pencil = 铅笔
tool-highlighter = 荧光笔
tool-calligraphy = 书法笔
tool-eraser = 橡皮擦
tool-shapes = 形状
tool-text = 文本
tool-hand = 平移
tool-zoom = 放大镜
tool-comment = 评论
tool-record = 录音
shape-line = 直线
shape-rectangle = 矩形
shape-ellipse = 椭圆
shape-triangle = 三角形
shape-star = 星形
shape-diamond = 菱形
shape-polygon = 多边形
template-week = 周
template-hexagons = 六边形
template-storyboard = 故事板
template-category-organization = 规划
template-category-study = 学习
template-category-music = 音乐
template-category-grids = 网格

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = 会话已过期
sync-update-required = 需要更新
sync-asset-rejected = 服务器拒绝了一个附件。
sync-asset-retry = 附件接收不完整，正在重试。
sync-request-failed = 同步请求失败（状态 { $status }）。
sync-log-unreadable = 无法读取同步日志。
editor-sample-outside-stroke = 此采样点不属于当前笔画。
recognize-language-unsupported = 不支持语言 { $language }。
recognize-math-blocks-unavailable = 此版本中无法使用数学块。

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = 免费
plan-name-notes = 笔记
plan-name-study = 学习
plan-name-study-max = 学习 Max
plan-name-team = 团队
plan-name-team-max = 团队 Max
plan-name-school = 学校
plan-name-perpetual = 一次性购买
plan-name-unlimited = 自托管
recognize-model-too-long = { $file }：响应长度超出预期
recognize-model-incomplete = { $file }：下载不完整（{ $have } / { $size } 字节）
recognize-model-checksum = 校验和不匹配：{ $file }
