# Dowze Note — Thai catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## รูปแบบ

month-long-1 = มกราคม
month-long-2 = กุมภาพันธ์
month-long-3 = มีนาคม
month-long-4 = เมษายน
month-long-5 = พฤษภาคม
month-long-6 = มิถุนายน
month-long-7 = กรกฎาคม
month-long-8 = สิงหาคม
month-long-9 = กันยายน
month-long-10 = ตุลาคม
month-long-11 = พฤศจิกายน
month-long-12 = ธันวาคม
month-short-1 = ม.ค.
month-short-2 = ก.พ.
month-short-3 = มี.ค.
month-short-4 = เม.ย.
month-short-5 = พ.ค.
month-short-6 = มิ.ย.
month-short-7 = ก.ค.
month-short-8 = ส.ค.
month-short-9 = ก.ย.
month-short-10 = ต.ค.
month-short-11 = พ.ย.
month-short-12 = ธ.ค.
weekday-long-1 = วันจันทร์
weekday-long-2 = วันอังคาร
weekday-long-3 = วันพุธ
weekday-long-4 = วันพฤหัสบดี
weekday-long-5 = วันศุกร์
weekday-long-6 = วันเสาร์
weekday-long-7 = วันอาทิตย์
weekday-short-1 = จ.
weekday-short-2 = อ.
weekday-short-3 = พ.
weekday-short-4 = พฤ.
weekday-short-5 = ศ.
weekday-short-6 = ส.
weekday-short-7 = อา.
date-short = { $day } { $month }
date-long = { $day } { $month } { $year }
date-weekday = { $weekday }ที่ { $day } { $month }
clock-style = h24
time-am = ก่อนเที่ยง
time-pm = หลังเที่ยง
relative-now = เมื่อสักครู่
relative-minutes-ago = { $count ->
   *[other] { $count } นาทีที่แล้ว
}
relative-hours-ago = { $count ->
   *[other] { $count } ชั่วโมงที่แล้ว
}
relative-days-ago = { $count ->
   *[other] { $count } วันที่แล้ว
}
relative-in-minutes = { $count ->
   *[other] ในอีก { $count } นาที
}
relative-in-hours = { $count ->
   *[other] ในอีก { $count } ชั่วโมง
}
relative-in-days = { $count ->
   *[other] ในอีก { $count } วัน
}
relative-today-at = วันนี้ { $time }
relative-yesterday-at = เมื่อวาน { $time }
relative-tomorrow-at = พรุ่งนี้ { $time }
day-today = วันนี้
day-tomorrow = พรุ่งนี้
day-yesterday = เมื่อวาน
duration-under-minute = ไม่ถึงหนึ่งนาที
duration-minutes-short = { $count } นาที
duration-hours-short = { $count } ชม.
duration-days-short = { $count } วัน
duration-months = { $count ->
   *[other] { $count } เดือน
}
duration-years = { $count ->
   *[other] { $count } ปี
}

## คลัง

library-all-notes = โน้ตทั้งหมด
library-recents = ล่าสุด
library-favorites = รายการโปรด
library-unfiled = ไม่ได้จัดเก็บ
library-unfiled-one = ไม่ได้จัดเก็บ
library-trash = ลบล่าสุด
library-shared-with-me = แชร์กับฉัน
library-my-library = คลังของฉัน
library-empty-all = โน้ตและไฟล์ที่นำเข้าของคุณจะแสดงที่นี่
library-empty-folder = โฟลเดอร์ “{ $name }” ว่างเปล่า
library-empty-search = ไม่มีรายการที่ตรงกับการค้นหานี้
library-empty-trash = โน้ตที่ลบจะถูกเก็บไว้ที่นี่ 30 วัน
library-empty-favorites = ทำเครื่องหมายโน้ตเป็นรายการโปรดเพื่อค้นหาได้ที่นี่
library-empty-recents = โน้ตที่คุณเปิดจะแสดงที่นี่
library-search-results = ผลการค้นหา “{ $query }”
library-untitled-divider = ตัวคั่นไม่มีชื่อ
library-untitled-subject = หัวข้อไม่มีชื่อ
library-untitled-folder = โฟลเดอร์ไม่มีชื่อ
library-untitled-note = โน้ตไม่มีชื่อ
library-dated-note = โน้ตวันที่ { $date }
library-untitled = ไม่มีชื่อ
library-folders = โฟลเดอร์
library-copy-title = { $title } (สำเนา)
library-export-archive-name = คลัง Dowze Note.zip
library-folder-not-found = ไม่พบโฟลเดอร์
library-folder-too-deep = ซ้อนโฟลเดอร์ได้สูงสุดหกระดับ
library-move-impossible = ย้ายไม่ได้: จะทำให้เกิดการวนซ้ำหรือมีระดับมากเกินไป

## ตัวแก้ไข

editor-unknown-panel = มุมมองนี้ไม่มีอยู่แล้ว
editor-invalid-id = ตัวระบุไม่ถูกต้อง
editor-unknown-sticker = ไม่พบสติกเกอร์
editor-unknown-template = ไม่พบเทมเพลต
editor-no-thumbnail = ไม่มีภาพขนาดย่อ
editor-select-two = เลือกอย่างน้อยสองรายการ
editor-no-group = รายการที่เลือกไม่มีกลุ่ม
editor-empty-selection = ไม่ได้เลือกสิ่งใด
editor-select-one-image = เลือกรูปภาพเพียงรูปเดียว
editor-feature-unavailable = ใช้ฟีเจอร์นี้ที่นี่ไม่ได้
editor-last-page = ลบหน้าสุดท้ายไม่ได้
editor-unknown-page = ไม่พบหน้า
editor-image-unreadable = อ่านรูปภาพนี้ไม่ได้
editor-no-strokes-in-image = ไม่พบเส้นลายมือในรูปภาพ
editor-no-image-selected = ไม่ได้เลือกรูปภาพ
editor-image-missing = ไม่พบรูปภาพในที่จัดเก็บ
editor-unknown-tool = ไม่รู้จักเครื่องมือนี้
editor-templates-whiteboard = ใช้เทมเพลตกับไวต์บอร์ดไม่ได้
editor-unknown-deck = ไม่พบชุดบัตรคำ
editor-unknown-card = ไม่พบบัตรคำ
editor-no-text-editing = ไม่มีข้อความที่กำลังแก้ไข
editor-no-table-cell = ไม่มีเซลล์ตารางที่กำลังแก้ไข
editor-not-a-formula = นี่ไม่ใช่สูตร
editor-pageless-hint = เปลี่ยนเป็นเลย์เอาต์แบบไม่แบ่งหน้าเพื่อเขียนนอกหน้ากระดาษ
editor-read-only = โน้ตนี้เป็นแบบอ่านอย่างเดียว
editor-no-open-note = ไม่มีโน้ตที่เปิดอยู่

## เสียง

audio-recording-elsewhere = กำลังบันทึกเสียงอยู่ในโน้ตอื่น
audio-recording-other-tab = กำลังบันทึกเสียงอยู่ในแท็บอื่น
audio-mic-permission-denied = Dowze Note ใช้ไมโครโฟนไม่ได้ โปรดอนุญาตในการตั้งค่าระบบ
audio-no-microphone = ไม่มีไมโครโฟนที่ใช้ได้ โปรดเชื่อมต่อหรือเปิดไมโครโฟน
audio-mic-in-use = แอปอื่นกำลังใช้ไมโครโฟน
audio-format-unsupported = ไม่รองรับรูปแบบเสียงนี้
audio-could-not-start = การบันทึกไม่เริ่มต้น โปรดลองอีกครั้ง
audio-mic-muted = ไมโครโฟนปิดเสียงอยู่: ไม่มีการบันทึกเสียงใดๆ
audio-mic-unplugged = ไมโครโฟนถูกถอดออก การบันทึกหยุดและบันทึกไว้แล้ว
audio-error = เกิดปัญหาในการบันทึก
audio-error-detail = เกิดปัญหาในการบันทึก: { $detail }
audio-playback-failed = เล่นการบันทึกนี้ไม่ได้
audio-stopped = หยุดบันทึกแล้ว
audio-input-from = กำลังบันทึกจาก { $device }
audio-poor-input = เสียงที่เข้ามามีคุณภาพต่ำ
audio-no-sound = ไม่มีเสียงเข้ามา
audio-stopped-silence = หยุดบันทึกหลังจากเงียบไป 15 นาที
audio-stopped-meeting-ended = การประชุมสิ้นสุดแล้ว จึงหยุดบันทึก
audio-stopped-note-deleted = โน้ตถูกลบแล้ว จึงหยุดบันทึก
audio-recording-deleted = ลบการบันทึกแล้ว
audio-recovered = กู้คืนการบันทึกที่ถูกขัดจังหวะแล้ว
audio-cannot-delete-recording-note = ลบโน้ตไม่ได้ขณะที่กำลังบันทึก
audio-still-saving = โปรดรอสักครู่: กำลังบันทึกไฟล์เสียงอยู่
audio-recording-in-progress = กำลังบันทึกเสียง
audio-stop-before-update = หยุดบันทึกก่อนติดตั้งอัปเดต
audio-system-audio-unavailable = ใช้เสียงของคอมพิวเตอร์ไม่ได้ โปรดอนุญาต Dowze Note ในการตั้งค่าระบบ
audio-unavailable = ใช้เสียงไม่ได้
audio-unknown-recording = ไม่พบการบันทึก

## การถอดเสียงและการจดจำ

transcribe-unknown-language = ไม่รู้จักภาษานี้
transcribe-unknown-model = ไม่รู้จักโมเดลถอดเสียงนี้
transcribe-no-note = ไม่มีโน้ต
transcribe-unknown-recording = ไม่พบการบันทึก
transcribe-cut-passage = ช่วงที่ตัดออกจากการบันทึก
transcribe-local-unavailable-web = บนเว็บ การถอดเสียงจะทำงานบนเซิร์ฟเวอร์
transcribe-local-unavailable = การถอดเสียงบนอุปกรณ์ใช้ไม่ได้
transcribe-audio-missing = ไม่พบเสียงของการบันทึก
transcribe-not-recording = ไม่มีการบันทึกในโน้ตนี้
transcribe-auto-detect = ตรวจหาอัตโนมัติ
recognize-no-handwriting = รายการที่เลือกไม่มีลายมือ
recognize-unavailable = การจดจำลายมือใช้ไม่ได้บนอุปกรณ์นี้
recognize-math-disabled = การแปลงคณิตศาสตร์ปิดอยู่ในการตั้งค่า
recognize-nothing = ไม่พบข้อความที่จดจำได้
recognize-ocr-unavailable = การจดจำข้อความในรูปภาพใช้ไม่ได้
graph-not-a-function = “{ $expression }” ไม่ใช่ฟังก์ชันของ x
graph-unreadable = อ่านนิพจน์นี้ไม่ได้
graph-key-root = รากของ { $name }
graph-key-minimum = ค่าต่ำสุดของ { $name }
graph-key-maximum = ค่าสูงสุดของ { $name }
graph-key-intersection = จุดตัด { $f } ∩ { $g }

## การซิงค์

sync-disabled = ปิดการซิงค์
sync-connecting = กำลังเชื่อมต่อ…
sync-synced = เป็นปัจจุบัน
sync-offline = ออฟไลน์
sync-note-reloaded = โหลดโน้ตใหม่จากเซิร์ฟเวอร์แล้ว โปรดเปิดอีกครั้ง
sync-change-rejected = เซิร์ฟเวอร์ปฏิเสธการเปลี่ยนแปลง
sync-connection-error = เชื่อมต่อไม่ได้: { $detail }

## การเรียน

study-due-under-minute = < 1 นาที
study-unknown-extension = ไม่รู้จักรูปแบบนี้ โปรดใช้ไฟล์ .txt, .csv หรือ .apkg

## เทมเพลตและกล่องเครื่องมือ

template-day = วัน
template-todo = รายการสิ่งที่ต้องทำ
template-month = เดือน
template-cornell = โน้ตแบบคอร์เนลล์
template-timeline = เส้นเวลา
template-music = บรรทัดห้าเส้น
template-tablature = แท็บกีตาร์ (6 สาย)
template-engineering = ตารางวิศวกรรม
template-dot-grid = ตารางจุด
template-category-creative = สร้างสรรค์
template-my-week = สัปดาห์ของฉัน
template-my-day = วันของฉัน
template-priorities = ลำดับความสำคัญ
template-deadline = กำหนดส่ง
template-cues = คำสำคัญและคำถาม
template-summary = สรุป
template-empty = เทมเพลตนี้ว่างเปล่า
tool-selection = เลือก
tool-insert = แทรก
tool-study-tape = เทปปิดทบทวน
tool-ruler = ไม้บรรทัด
tool-laser = ตัวชี้เลเซอร์
tool-arrow = ลูกศร

## การนำเข้าและส่งออก

import-pdf-unreadable = เปิด PDF นี้ไม่ได้
import-ntb-unreadable = เปิดไฟล์ .ntb นี้ไม่ได้
import-legacy-unreadable = เปิดโน้ต iOS นี้ไม่ได้
import-image-format = ไม่รู้จักรูปแบบรูปภาพ
import-image-format-named = “{ $name }”: ไม่รู้จักรูปแบบรูปภาพ
import-image-unreadable-named = “{ $name }”: อ่านรูปภาพไม่ได้
import-office-failed = แปลงเอกสาร Office ไม่ได้
import-pdf-pending = การนำเข้า PDF จะมาเร็วๆ นี้
export-pdf-failed = ส่งออก PDF ไม่สำเร็จ
export-ntb-failed = ส่งออก .ntb ไม่สำเร็จ
export-render-failed = เรนเดอร์หน้าไม่ได้
export-no-image = ไม่มีรูปภาพให้ส่งออก
export-font-unreadable = โหลดฟอนต์สำหรับส่งออกไม่ได้

## AI

ai-error-server-missing-title = ยังไม่ได้ตั้งค่าเซิร์ฟเวอร์
ai-error-server-missing-body = ป้อนที่อยู่เซิร์ฟเวอร์ใน “การตั้งค่า › การซิงค์” เพื่อใช้ AI
ai-error-offline-title = ไม่มีการเชื่อมต่อ
ai-error-offline-body = ตรวจสอบการเชื่อมต่อ แล้วลองอีกครั้ง
ai-error-session-title = เซสชันหมดอายุ
ai-error-session-body = ลงชื่อเข้าใช้อีกครั้งใน “การตั้งค่า › การซิงค์”
ai-error-quota-title = คุณใช้ AI ครบขีดจำกัดแล้ว
ai-error-quota-resets = โควตาของคุณจะต่ออายุในวันที่ { $date }
ai-error-quota-lifetime = โควตานี้ไม่ต่ออายุ
ai-error-capability-title = แผนของคุณไม่มีฟีเจอร์นี้
ai-error-capability-body = อัปเกรดแผนเพื่อใช้ฟีเจอร์นี้
ai-error-disabled-title = ปิด AI อยู่
ai-error-disabled-body = AI ถูกปิดสำหรับบัญชีนี้หรือโดยองค์กรของคุณ
ai-error-context-title = ข้อมูลไม่เพียงพอ
ai-error-context-body = โน้ตของคุณมีเนื้อหาไม่พอที่จะตอบ
ai-error-too-short-title = สั้นเกินไป
ai-error-too-short-body = แบบทดสอบหรือบัตรคำต้องมีอย่างน้อย { $count } คำ โปรดเพิ่มเนื้อหาในโน้ตแล้วลองอีกครั้ง
ai-error-too-long-title = โน้ตยาวมาก
ai-error-too-long-body = จะใช้เฉพาะ { $count } คำแรกเท่านั้น
ai-error-no-transcript-title = ไม่มีข้อความถอดเสียง
ai-error-no-transcript-body = บันทึกและถอดเสียงในโน้ตนี้เพื่อเติมโน้ตของคุณให้สมบูรณ์
ai-error-note-missing-title = โน้ตยังไม่อยู่บนเซิร์ฟเวอร์
ai-error-note-missing-body = ซิงค์โน้ต แล้วลองอีกครั้ง
ai-error-model-title = โมเดลไม่ตอบสนอง
ai-error-model-body = โปรดลองอีกครั้งในอีกสักครู่
ai-error-superseded-title = คำขอถูกแทนที่
ai-error-superseded-body = คำขอที่ใหม่กว่าได้เข้ามาแทนที่
ai-error-cancelled = ยกเลิกแล้ว
ai-error-busy = เซิร์ฟเวอร์ไม่ว่างมาก โปรดลองอีกครั้งในไม่ช้า
ai-error-turn-conflict-title = บทสนทนาถูกเปลี่ยนจากที่อื่น
ai-error-turn-conflict-body = บทสนทนาถูกเปลี่ยนบนอุปกรณ์อื่นและโหลดใหม่แล้ว
ai-error-interrupted-title = คำตอบถูกขัดจังหวะ
ai-error-interrupted-body = การเชื่อมต่อหลุดระหว่างการตอบ
ai-error-no-captions-title = ไม่มีคำบรรยาย
ai-error-no-captions-body = วิดีโอนี้ไม่มีคำบรรยายที่ใช้ได้
ai-error-youtube-off-title = นำเข้าจาก YouTube ไม่ได้
ai-error-youtube-off-body = เซิร์ฟเวอร์ไม่ได้ตั้งค่าให้นำเข้าวิดีโอ
ai-error-convert-off-title = แปลงไฟล์ไม่ได้
ai-error-convert-off-body = เซิร์ฟเวอร์แปลงเอกสาร Office ไม่ได้
ai-error-too-large-title = ไฟล์ใหญ่เกินไป
ai-error-stale-title = โน้ตเปลี่ยนไประหว่างการประมวลผล
ai-error-stale-body = การแก้ไขของคุณยังอยู่ โปรดเรียกใช้การเติมเนื้อหาอีกครั้ง
ai-error-max-images = สูงสุดสี่รูปต่อข้อความ
ai-error-images-only-title = รูปภาพเท่านั้น
ai-error-images-only-body = สำหรับไฟล์อื่น ให้นำเข้าเป็นโน้ตจากคลัง
ai-error-image-too-large-title = รูปภาพใหญ่เกินไป
ai-error-image-too-large-body = สูงสุด 20 MB ต่อรูปภาพ
ai-error-uploading-title = กำลังอัปโหลดรูปภาพ
ai-error-uploading-body = รอจนกว่ารูปภาพจะอัปโหลดเสร็จ
ai-error-nothing-to-insert-title = ไม่มีสิ่งที่จะแทรก
ai-error-nothing-to-insert-body = สร้างเนื้อหาก่อน
ai-error-outdated-title = ต้องอัปเดต
ai-error-outdated-body = Dowze Note เวอร์ชันนี้เก่าเกินไปสำหรับเซิร์ฟเวอร์
ai-error-generic-title = เกิดข้อผิดพลาด
ai-error-generic-body = รหัส: { $code }
ai-progress-summary = กำลังเขียนสรุป…
ai-progress-key-points = กำลังหาประเด็นสำคัญ…
ai-progress-actions = กำลังหาสิ่งที่ต้องทำ…
ai-progress-quiz = กำลังเตรียมแบบทดสอบ…
ai-progress-flashcards = กำลังเตรียมบัตรคำ…
ai-progress-blanks = กำลังเตรียมแบบฝึกเติมคำ…
ai-progress-finish = กำลังอ่านโน้ตของคุณ…
ai-progress-thinking = กำลังคิด…
ai-progress-waiting = กำลังรอ…
ai-progress-retry = กำลังลองอีกครั้ง…
ai-progress-searching = กำลังค้นหาในโน้ตของคุณ…
ai-progress-indexing = กำลังเตรียมโน้ตของคุณสำหรับแชท…
ai-progress-youtube = กำลังนำเข้าวิดีโอ…
ai-progress-captions = กำลังอ่านคำบรรยาย…
ai-progress-upload = กำลังอัปโหลดเอกสาร…
ai-progress-convert = กำลังแปลงเป็น PDF…
ai-progress-download = กำลังดาวน์โหลด PDF…
ai-failed = ไม่สำเร็จ: { $detail }
ai-approve-record = อนุญาตให้แชทเริ่มบันทึกเสียงไหม
ai-approve-open-note = อนุญาตให้แชทเปิดโน้ตไหม
ai-approve-create-note-named = อนุญาตให้แชทสร้างโน้ต “{ $title }” ไหม
ai-approve-create-note = อนุญาตให้แชทสร้างโน้ตไหม
ai-approve-read-note = อนุญาตให้แชทอ่านโน้ตไหม
ai-approve-open-study = อนุญาตให้แชทเปิดโหมดทบทวนไหม
ai-approve-tool = อนุญาตให้แชทใช้ “{ $tool }” ไหม
ai-tool-record-ok = เริ่มบันทึกแล้ว
ai-tool-record-denied = ปฏิเสธการบันทึกแล้ว
ai-tool-open-ok = เปิดโน้ตแล้ว
ai-tool-open-denied = ปฏิเสธการเปิดแล้ว
ai-tool-create-ok = สร้างโน้ตแล้ว
ai-tool-create-denied = ปฏิเสธการสร้างแล้ว
ai-tool-read-ok = อ่านโน้ตแล้ว
ai-tool-read-denied = ปฏิเสธการอ่านแล้ว
ai-tool-study-ok = เปิดโหมดทบทวนแล้ว
ai-tool-ok = อนุญาตการดำเนินการแล้ว
ai-tool-denied = ปฏิเสธการดำเนินการแล้ว
ai-usage-actions = การดำเนินการของ AI
ai-usage-summaries = สรุป
ai-usage-uploads = รูปภาพที่ส่ง
ai-usage-youtube = การนำเข้าจาก YouTube
ai-usage-flashcards = บัตรคำที่นำเข้า
ai-usage-transcription = การถอดเสียง (วินาที)
ai-usage-unlimited = AI: ไม่จำกัด
ai-new-conversation = บทสนทนาใหม่
ai-todo = สิ่งที่ต้องทำ
ai-youtube-invalid = ลิงก์ YouTube นี้ไม่ถูกต้อง
ai-youtube-imported = นำเข้าวิดีโอแล้ว
ai-youtube-imported-body = นำเข้า “{ $title }” แล้ว: โน้ตจะมาถึงเมื่อซิงค์ครั้งถัดไป
ai-document-converted = แปลงเอกสารแล้ว
ai-deck-added = { $count ->
   *[other] เพิ่มชุดบัตรคำ “{ $deck }” ({ $count } ใบ) ลงในโน้ตแล้ว และจะมาถึงเมื่อซิงค์ครั้งถัดไป
}
ai-connector-default-name = แอป AI
ai-connector-scope-search = ค้นหาในโน้ตของคุณ
ai-connector-scope-read = อ่านโน้ตของคุณและสรุปของโน้ต
ai-connector-scope-transcripts = อ่านข้อความถอดเสียงของคุณ
ai-error-busy-title = เซิร์ฟเวอร์ไม่ว่าง
ai-index-ready = โน้ต { $count } รายการพร้อมสำหรับแชต
ai-notice-prefix = AI: { $text }
ai-usage-badge = AI: { $used } / { $limit }
ai-usage-other = ตัวนับ
ai-deck-default-name = การ์ด
ai-report-reason-inaccurate = ไม่ถูกต้องหรือทำให้เข้าใจผิด
ai-report-reason-harmful = เป็นอันตราย
ai-report-reason-offensive = ก้าวร้าวหรือสร้างความเกลียดชัง
ai-report-reason-sexual = เนื้อหาทางเพศ
ai-report-reason-self-harm = การทำร้ายตนเอง
ai-report-reason-privacy = ละเมิดความเป็นส่วนตัว
ai-report-reason-copyright = ลิขสิทธิ์
ai-report-reason-other = อื่น ๆ
ai-report-unknown-reason = ไม่ทราบเหตุผลในการรายงาน
ai-report-answer-missing-title = ไม่พบคำตอบ
ai-report-answer-missing-body = คำตอบนี้ยังไม่ได้บันทึกบนเซิร์ฟเวอร์
ai-report-result-missing = ไม่พบผลลัพธ์
ai-report-sent = ขอบคุณ: ส่งรายงานของคุณแล้ว
ai-report-already = คุณรายงานคำตอบนี้ไปแล้ว
ai-report-rate-title = รายงานมากเกินไป
ai-report-rate-body = คุณถึงขีดจำกัดการรายงานของวันนี้แล้ว ลองอีกครั้งพรุ่งนี้

## ปฏิทิน

calendar-new-course = รายวิชาใหม่
calendar-meeting = การประชุม
calendar-event = กิจกรรม
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = สิ่งที่ต้องทำจากวันที่ { $date }
calendar-recurrence-daily = ทุกวัน
calendar-recurrence-weekdays = วันธรรมดา
calendar-recurrence-weekends = วันหยุดสุดสัปดาห์
calendar-recurrence-every-two-weeks = ทุกสองสัปดาห์
calendar-recurrence-weekly = ทุกสัปดาห์
calendar-recurrence-monthly = ทุกเดือน
calendar-recurrence-yearly = ทุกปี
calendar-recurrence-frequent = หลายครั้งต่อวัน
calendar-recurrence-recurring = เกิดซ้ำ
calendar-happening-now = ตอนนี้
calendar-starting-soon = เร็วๆ นี้
calendar-no-more-today = วันนี้ไม่มีอะไรแล้ว
calendar-coming-up = กำลังจะมาถึง
calendar-start-note = เริ่มโน้ต
calendar-start-note-for = เริ่มโน้ตสำหรับ { $title }
calendar-open-note = เปิดโน้ต
calendar-record = บันทึกเสียง
calendar-join = เข้าร่วมการประชุม
calendar-join-prompt = เข้าร่วมการประชุมด้วยไหม
calendar-reminder-title = { $title } กำลังจะเริ่ม
calendar-reminder-title-untitled = การโทรกำลังจะเริ่ม
calendar-reminder-subtitle = บันทึกเสียงไว้ในโน้ตใหม่
calendar-reminder-mute-cant-record = ฉันบันทึกเสียงไม่ได้
calendar-reminder-mute-no-notes = ฉันไม่ต้องการโน้ต
calendar-recording-consent = การบันทึกเสียงถือว่าคุณยืนยันว่าได้แจ้งผู้เข้าร่วมแล้ว
calendar-connect-title = เชื่อมต่อปฏิทิน
calendar-connecting = กำลังเชื่อมต่อ…
calendar-finish-in-browser = ทำการเชื่อมต่อให้เสร็จในเบราว์เซอร์ แล้วกลับมาที่นี่
calendar-connected-as = เชื่อมต่อกับ { $service } ในชื่อ { $email } แล้ว
calendar-link-connected-to = เชื่อมต่อกับ { $host } แล้ว
calendar-sync-complete = ซิงค์ปฏิทินแล้ว
calendar-sync-failed = ซิงค์ปฏิทินไม่สำเร็จ
calendar-disconnect-failed = ยกเลิกการเชื่อมต่อไม่ได้ โปรดลองอีกครั้ง
calendar-connect-failed = เริ่มการเชื่อมต่อไม่ได้ โปรดลองอีกครั้ง
calendar-microsoft-revoke-hint = หากต้องการเพิกถอนสิทธิ์เข้าถึงทั้งหมด ให้เปิดการตั้งค่าบัญชี Microsoft ของคุณ
calendar-link-invalid = ลิงก์นี้ไม่ถูกต้อง
calendar-link-not-calendar = ลิงก์นี้เปิดหน้าเว็บ โปรดวางลิงก์ที่ลงท้ายด้วย .ics
calendar-link-failed = โหลดปฏิทินไม่ได้ โปรดลองอีกครั้ง
calendar-link-too-large = ปฏิทินนี้ใหญ่เกินไป
calendar-state-not-connected = เชื่อมต่อปฏิทินเพื่อรับโน้ตสำหรับทุกคาบเรียนหรือการประชุม
calendar-state-no-calendar = ไม่มีปฏิทินใช่ไหม เพิ่มกิจกรรมด้วยตัวเองได้เลย
calendar-state-loading = กำลังโหลดกิจกรรม…
calendar-state-no-events = ปฏิทินนี้ไม่มีกิจกรรม
calendar-state-no-access = Dowze Note มองไม่เห็นปฏิทินของคุณ โปรดเชื่อมต่อใหม่และอนุญาตการเข้าถึงปฏิทิน
calendar-state-reconnect = เชื่อมต่อปฏิทินใหม่เพื่อดูกิจกรรมของคุณ
calendar-state-load-failed = โหลดปฏิทินไม่ได้ โปรดลองอีกครั้ง
calendar-form-missing-name = ตั้งชื่อกิจกรรม
calendar-form-missing-time = เลือกเวลา
calendar-form-missing-date = เลือกวันที่หรือวันที่ต้องการให้เกิดซ้ำ
calendar-error-server-required = ลงชื่อเข้าใช้เพื่อใช้ฟีเจอร์นี้
calendar-error-unknown-event = ไม่พบกิจกรรม
calendar-error-unknown-course = ไม่พบรายวิชา
calendar-error-empty-name = ชื่อต้องไม่ว่างเปล่า
calendar-error-past-date = วันที่นี้ผ่านไปแล้ว
calendar-error-folder-not-created = สร้างโฟลเดอร์ไม่ได้
calendar-error-no-card = ไม่มีการเตือนที่แสดงอยู่
calendar-error-no-file = ไม่ได้เลือกไฟล์
calendar-error-no-retry = ลองอีกครั้งไม่ได้
calendar-error-no-review = ไม่มีสิ่งที่ต้องตรวจทาน
calendar-error-nothing-to-add = ไม่มีสิ่งที่จะเพิ่ม
calendar-error-adding = กำลังเพิ่ม…
calendar-error-folder-deleted = โฟลเดอร์ถูกลบแล้ว
syllabus-analyzing-title = กำลังอ่านประมวลรายวิชาของคุณ…
syllabus-analyzing-body = กำลังค้นหาคาบเรียน การสอบ และกำหนดส่ง
syllabus-not-syllabus-title = เอกสารนี้ดูไม่เหมือนประมวลรายวิชา
syllabus-not-syllabus-body = ลองใช้เอกสารที่มีเวลาเรียน การสอบ หรือกำหนดส่ง
syllabus-invalid-pdf-title = อ่านไฟล์ไม่ได้
syllabus-invalid-pdf-body = ไฟล์นี้เปิดเป็น PDF ไม่ได้ โปรดส่งออกใหม่หรือเลือกไฟล์อื่น
syllabus-too-large-title = ไฟล์ใหญ่เกินไป
syllabus-too-large-body = ประมวลรายวิชามีขนาดได้สูงสุด { $limit }
syllabus-rate-limited-title = ถึงขีดจำกัดรายชั่วโมงแล้ว
syllabus-rate-limited-body = คุณนำเข้าประมวลรายวิชาจำนวนมากในเวลาอันสั้น
syllabus-retry-at = โปรดลองอีกครั้งหลัง { $time }
syllabus-unavailable-title = ใช้ไม่ได้
syllabus-unavailable-body = บัญชีนี้ไม่มีบริการนำเข้าประมวลรายวิชา
syllabus-busy-title = เซิร์ฟเวอร์ไม่ว่าง
syllabus-busy-body = ขณะนี้มีประมวลรายวิชาจำนวนมากกำลังถูกอ่าน โปรดลองอีกครั้งในไม่ช้า
syllabus-network-blocked = เครือข่ายของคุณอาจบล็อกการนำเข้า โปรดลองเครือข่ายอื่น
syllabus-generic-error = เกิดข้อผิดพลาด โปรดลองอีกครั้ง
syllabus-import-anyway = นำเข้าเอกสารเป็นโน้ต
syllabus-report = รายงานปัญหา
syllabus-banner-review = ตรวจสอบรายวิชาและวันที่: ข้อมูลเหล่านี้จะถูกเพิ่มลงในปฏิทินของคุณ
syllabus-banner-all-past = ทุกอย่างผ่านไปแล้ว: จะไม่มีการเพิ่มสิ่งใด
syllabus-banner-no-dates = ตรวจสอบชื่อรายวิชา
syllabus-no-classes = ไม่พบคาบเรียน
syllabus-classes-all-past = คาบเรียนเหล่านี้สิ้นสุดแล้ว
syllabus-no-dates = ไม่มีวันที่ที่กำลังจะมาถึง
syllabus-dates-all-past = วันที่ทั้งหมดผ่านไปแล้ว
syllabus-end-before-start = เวลาสิ้นสุดต้องอยู่หลังเวลาเริ่มต้น
syllabus-fill-required = กรอกช่องที่จำเป็นเพื่อบันทึก
syllabus-add-course = เพิ่มรายวิชา

## แผนและการซื้อ

billing-current-plan = แผนปัจจุบัน
billing-renews-on = ต่ออายุอัตโนมัติในวันที่ { $date }
billing-expires-on = หมดอายุในวันที่ { $date }
billing-ends-on = สิ้นสุดในวันที่ { $date }
billing-trial-ends = { $count ->
   *[other] ทดลองใช้: เหลืออีก { $count } วัน
}
billing-trial-ends-today = การทดลองใช้ของคุณสิ้นสุดวันนี้
billing-payment-issue = การชำระเงินไม่สำเร็จ โปรดอัปเดตวิธีการชำระเงินก่อนวันที่ { $date }
billing-manage = จัดการการสมัครสมาชิก
billing-managed-by-apple = การสมัครสมาชิกนี้จัดการโดย Apple ในการตั้งค่าบัญชี Apple ของคุณ
billing-managed-by-google = การสมัครสมาชิกนี้จัดการใน Google Play
billing-contact-admin = โปรดติดต่อผู้ดูแลระบบขององค์กรคุณ
billing-note-limit = ขีดจำกัดโน้ต
billing-note-count = { $used } / { $limit } โน้ต
billing-note-limit-reached = คุณใช้โน้ตครบขีดจำกัดของแผนแล้ว
billing-ai-usage = การใช้ AI
billing-ai-usage-percent = ใช้ไปแล้ว { $percent }%
billing-ai-resets-on = ต่ออายุในวันที่ { $date }
billing-ai-never-resets = ไม่ต่ออายุ
billing-upgrade = อัปเกรด
billing-restore = กู้คืนการซื้อ
billing-start-trial = ทดลองใช้ฟรี
billing-subscribed-title = ยินดีต้อนรับสู่ { $plan }
billing-activating = กำลังเปิดใช้งานการสมัครสมาชิกของคุณ…
billing-pending = การซื้อกำลังรอการอนุมัติ
billing-org-inactive-title = การสมัครสมาชิกขององค์กรคุณไม่มีผลใช้งาน
billing-org-inactive-owner = อัปเดตข้อมูลการเรียกเก็บเงินเพื่อใช้งานต่อ
billing-org-inactive-member = โปรดติดต่อเจ้าของขององค์กร
billing-org-inactive-notes = คุณยังดูโน้ตของคุณได้
paywall-note-limit-title = ถึงขีดจำกัดโน้ตแล้ว
paywall-note-limit-body = { $allowed ->
    [0] อัปเกรดแผนเพื่อสร้างโน้ตเพิ่ม
   *[other] คุณสร้างโน้ตได้อีก { $allowed } รายการ อัปเกรดเพื่อยกเลิกขีดจำกัด
}
paywall-recover-blocked = กู้คืนโน้ตเหล่านี้ไม่ได้ขณะที่คุณถึงขีดจำกัด
paywall-capability-title = มีให้ใช้ในแผนที่สูงกว่า
paywall-quota-monthly = คุณใช้โควตาของเดือนนี้หมดแล้ว โควตาจะต่ออายุในวันที่ { $date }
paywall-quota-lifetime = คุณใช้โควตาหมดแล้ว และโควตานี้ไม่ต่ออายุ
paywall-history-locked = { $days ->
   *[other] แผนของคุณรวมประวัติย้อนหลัง { $days } วัน
}
paywall-flashcard-limit = { $remaining ->
   *[other] คุณนำเข้าบัตรได้อีก { $remaining } ใบ
}
purchase-error-cancelled = ยกเลิกการซื้อแล้ว
purchase-error-not-allowed = การซื้อถูกปิดบนอุปกรณ์นี้
purchase-error-unavailable = ผลิตภัณฑ์นี้ไม่พร้อมใช้งาน
purchase-error-other-account = การซื้อนี้เป็นของบัญชี Dowze Note อื่น
purchase-error-invalid = ยืนยันการซื้อไม่ได้
purchase-error-store = ร้านค้าแอปไม่ตอบสนอง
purchase-error-network = ต้องเชื่อมต่ออินเทอร์เน็ตเพื่อซื้อ
purchase-error-session-expired = เซสชันการชำระเงินหมดอายุ โปรดเริ่มใหม่
purchase-error-no-subscription = ไม่มีการสมัครสมาชิกให้จัดการ

## เครื่องมือ รูปทรง และเทมเพลต (ป้ายกำกับ)

tool-pen = ปากกา
tool-pencil = ดินสอ
tool-highlighter = ปากกาเน้นข้อความ
tool-calligraphy = ปากกาคัดลายมือ
tool-eraser = ยางลบ
tool-shapes = รูปทรง
tool-text = ข้อความ
tool-hand = เลื่อนมุมมอง
tool-zoom = แว่นขยาย
tool-comment = ความคิดเห็น
tool-record = บันทึกเสียง
shape-line = เส้นตรง
shape-rectangle = สี่เหลี่ยมผืนผ้า
shape-ellipse = วงรี
shape-triangle = สามเหลี่ยม
shape-star = ดาว
shape-diamond = สี่เหลี่ยมขนมเปียกปูน
shape-polygon = รูปหลายเหลี่ยม
template-week = สัปดาห์
template-hexagons = หกเหลี่ยม
template-storyboard = สตอรีบอร์ด
template-category-organization = การวางแผน
template-category-study = การเรียน
template-category-music = ดนตรี
template-category-grids = ตาราง

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = เซสชันหมดอายุ
sync-update-required = ต้องอัปเดต
sync-asset-rejected = เซิร์ฟเวอร์ปฏิเสธไฟล์แนบ
sync-asset-retry = ไฟล์แนบมาถึงไม่ครบ กำลังลองใหม่
sync-request-failed = คำขอซิงค์ล้มเหลว (สถานะ { $status })
sync-log-unreadable = ไม่สามารถอ่านบันทึกการซิงค์ได้
editor-sample-outside-stroke = ตัวอย่างนี้ไม่ได้เป็นส่วนหนึ่งของเส้นปัจจุบัน
recognize-language-unsupported = ไม่รองรับภาษา { $language }
recognize-math-blocks-unavailable = บล็อกคณิตศาสตร์ไม่พร้อมใช้งานในเวอร์ชันนี้

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = ฟรี
plan-name-notes = โน้ต
plan-name-study = การเรียน
plan-name-study-max = การเรียน Max
plan-name-team = ทีม
plan-name-team-max = ทีม Max
plan-name-school = โรงเรียน
plan-name-perpetual = ซื้อครั้งเดียว
plan-name-unlimited = โฮสต์เอง
recognize-model-too-long = { $file }: การตอบกลับยาวกว่าที่คาดไว้
recognize-model-incomplete = { $file }: ดาวน์โหลดไม่ครบ ({ $have } / { $size } ไบต์)
recognize-model-checksum = ค่าตรวจสอบไม่ตรงกัน: { $file }
