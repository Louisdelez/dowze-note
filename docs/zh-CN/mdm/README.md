# Dowze Note 的托管配置（MDM）

[Français](../../mdm/README.md) | [English](../../en/mdm/README.md) | **简体中文**

> 本文是[法语原文](../../mdm/README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

本文件夹描述 Dowze Note 的托管配置键架构，以及各平台将这些键传递给应用的方式。它还包含即用文件：

| 文件 | 用途 |
|---|---|
| `DowzeNote.admx`、`en-US/DowzeNote.adml`、`fr-FR/DowzeNote.adml` | Windows 组策略（Active Directory、Intune“导入 ADMX”） |
| `dowze-note-sample.mobileconfig` | 示例配置描述文件（macOS：托管偏好设置；iOS/iPadOS：需适配为“Managed App Configuration”） |
| `android/app_restrictions.xml` | Android 应用限制（Android Enterprise、托管配置） |

客户端读取这些值的代码是 `engine/crates/nb-app/src/billing/managed.rs`（`nb-app` 的 `billing`
函数）：每个外壳提供一个 `ManagedConfigSource`，返回原始值。

## 1. 键架构

所有平台使用**相同的键名**。布尔值：`true` = 允许。缺少某个键时保持
默认行为（“默认”列）。

| 键 | 类型 | 默认 | 效果 |
|---|---|---|---|
| `LicenseKey` | 字符串 | — | 组织许可证的部署密钥；登录后激活（`POST /v1/licenses/activate`） |
| `ServerUrl` | 字符串（https URL） | Dowze Note 服务器 | 自托管服务器 |
| `AllowedAccountDomains` | 字符串数组 | 全部 | 登录仅限这些域中的地址 |
| `RequireSso` | 布尔 | `false` | 仅通过组织的 SSO 登录（`POST /v1/auth/sso/start`） |
| `AiFeaturesAllowed` | 布尔 | `true` | `false` 会隐藏 Learn、Chat、摘要、Finish my notes、AI 转录、教学大纲导入 |
| `LinkSharingAllowed` | 布尔 | `true` | 通过链接共享 |
| `LiveCollaborationAllowed` | 布尔 | `true` | 实时协作 |
| `NoteGalleryAllowed` | 布尔 | `true` | 公共笔记画廊 |
| `GifLibraryAllowed` | 布尔 | `true` | GIF 库 |
| `PhotoLibraryAllowed` | 布尔 | `true` | 从照片图库插入 |
| `CameraAllowed` | 布尔 | `true` | 拍照、扫描 |
| `WebClipAllowed` | 布尔 | `true` | 网页剪辑和 YouTube 导入 |
| `CalendarAllowed` | 布尔 | `true` | 连接日历、导入教学大纲 |
| `LockedFoldersAllowed` | 布尔 | `true` | 锁定的文件夹 |
| `CloudSyncAllowed` | 布尔 | `true` | 与服务器同步（否则仅本地笔记） |
| `ThirdPartyBackupAllowed` | 布尔 | `true` | 自动备份到第三方服务 |
| `ExportsAllowed` | 布尔 | `true` | `false`：不允许任何导出或文件共享 |
| `AllowedExportDestinations` | 字符串数组 | 全部 | 可选值：`google_drive`、`dropbox`、`onedrive`、`box`、`webdav`、`email`、`airdrop`、`open_in`、`files`、`print` |
| `GoogleDriveAllowedDomains`、`OneDriveAllowedDomains`、`BoxAllowedDomains` | 字符串数组 | 全部 | 允许的存储账户（地址的域） |
| `PurchasesAllowed` | 布尔 | `true` | `false`：不允许应用内购买或支付链接（学生设备） |
| `AutoUpdateEnabled` | 布尔 | `true` | 自动更新（桌面端） |
| `TelemetryAllowed` | 布尔 | `true` | 遥测和崩溃报告 |

### 合并规则

应用会合并三个来源并保留**最严格**的一项：

1. 设备的托管配置（本文档）；
2. 服务器返回的组织控制策略（`GET /v1/me/entitlements` → `policies`，屏幕 52）；
3. 套餐的权限（`capabilities`）。

布尔值：逻辑与。列表（`AllowedExportDestinations`、域）：取交集；空列表禁止一切。
离线时，应用保留最后一次已知的策略；受管设备上没有已知策略时，只应用
托管配置。

## 2. 各平台的传输方式

| 平台 | 机制 | 外壳侧读取 |
|---|---|---|
| iOS、iPadOS | 由 MDM 随应用推送的 Managed App Configuration（`com.apple.configuration.managed`） | `UserDefaults.standard.dictionary(forKey: "com.apple.configuration.managed")`，在 `UserDefaults.didChangeNotification` 时重新读取 |
| macOS | 配置描述文件，域 `ch.dowzenote.DowzeNote` 的托管偏好设置载荷（见 `dowze-note-sample.mobileconfig`） | `CFPreferencesCopyAppValue(clé, "ch.dowzenote.DowzeNote")`；仅保留 `CFPreferencesAppValueIsForced` 为真的值 |
| Android | 托管配置（`RestrictionsManager`），由 `<meta-data android:name="android.content.APP_RESTRICTIONS">` 声明的架构 `android/app_restrictions.xml` | `RestrictionsManager.getApplicationRestrictions()`，在 `ACTION_APPLICATION_RESTRICTIONS_CHANGED` 时重新读取 |
| Windows | 组策略（`DowzeNote.admx`）→ 注册表 `HKLM\SOFTWARE\Policies\Dowze Note\Dowze Note`，然后 `HKCU\…`（机器级优先） | 布尔值用 `REG_DWORD` 0/1，字符串用 `REG_SZ`，每个列表一个子键（`…\AllowedExportDestinations`，其值为 `1`、`2`……每个值包含一个元素） |
| Linux | 文件 `/etc/dowze-note/policies.json`（相同的键，JSON） | 启动时读取 |
| Web | 没有 MDM：只有组织策略生效 | — |

## 3. 机构许可证

1. 运营方在组织上设置批量许可证（`POST /v1/operator/orgs/{id}/licenses {plan, seats,
   expires_at_ms, reference}`）。
2. 管理员创建部署密钥（`POST /v1/orgs/{id}/licenses {seats}`）并将其放入
   `LicenseKey`。
3. 登录后的首次启动，应用会激活该密钥：学生以占据一个席位的方式加入组织
   （如果密钥或组织已满，返回 `409 seat_limit_reached`）。

## 4. Intune / Jamf 示例

- **Jamf Pro（macOS）**：“Application & Custom Settings” → 域 `ch.dowzenote.DowzeNote`，导入上述键
  （或上传 `dowze-note-sample.mobileconfig`）。
- **Intune（Windows）**：用 `DowzeNote.admx` 和 `en-US/DowzeNote.adml` “导入 ADMX”，然后使用“管理
  模板”配置文件。
- **Intune（iOS）**：托管应用配置策略，采用“使用设计器”格式并填入上述键（字符串、布尔、
  字符串数组类型）。
