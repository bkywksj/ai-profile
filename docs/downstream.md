# 下游登记表

> 🔴 **本 crate 每次推送后，都要回到这里过一遍。**
> 流程见技能 `downstream-sync`；本表只记「现在是什么状态」。

单向依赖最常见的失败是「crate 发了，没人升」—— 下游引用的版本停在几周前，
新模型、新修复都到不了用户手里，而且没有任何报错。这张表就是为了让它可见。

## 已接入

| 项目 | 仓库路径 | 引用方式 | 当前引用 | 最后同步 | 接入范围 | 本项目侧技能 |
|---|---|---|---|---|---|---|
| sigil | `E:/my/桌面软件tauri/sigil` | crates.io 版本（`src-tauri/Cargo.toml`） | `0.2.3` | 2026-12-23 | 预置 · 协议 · 端点 · 验证 · 限额 · 模型清洗 · 历史裁剪 · ai.profile 单条与打包 · **流式解码**（`stream`，本地 SSE 解析器已删）· **关思考**（`thinking_off_params`：网页翻译请求并入这些字段，服务商拒收时去掉重发一次、重发成功才按「地址 + 模型」记住；提交 `c279405`，本地未推送） | `ai-profile-integration` |
| knowledge_base | `E:/my/桌面软件tauri/knowledge_base` | crates.io 版本（`src-tauri/Cargo.toml`，chat + client）；桌面与 Android 同一个 crate | `0.2.3` | 2026-12-23 | 预置（只用 OpenAI 兼容）· 端点 · 验证 · 限额 · 模型清洗 · ai.profile 单条与打包 · 超长识别（对话协议、RAG 预算、降档阶梯留在应用）；**流式解码**（共用 `read_sse_stream`，迁了写作助手 / RAG 对话 / 智能模式三个 SSE 站点，提交 `6d3ec0f` 起共 6 个，本地未推送）：断流 / 流内错误 / 非事件流都报错，**断流时错误卡片保留已显示的半截正文且不进下一轮上下文**（用户选定）；Ollama 原生 NDJSON 三处原样保留 | `ai-profile-integration` |
| onestop | `E:/my/backend_tauri/onestop` | crates.io 版本（`src-tauri/Cargo.toml`，chat + client + image + video + tts）；只有桌面端碰模型服务 | `0.2.3` | 2026-12-23 | 对话预置 · 协议 · 端点 · 验证（保留非对话模型）· 限额 · ai.profile 单条与打包 · 超长识别 · **生图 / 视频 / 配音预置**（只取它调得通的协议：OpenAI images / 火山方舟视频 / OpenAI speech）；多模态调用仍是它自己的实现；**流式解码**三处全迁（主对话 `chat/mod.rs`、agent 的 OpenAI 与 Anthropic 两路工具循环，提交 `45b79fa` / `e088b91` / `39dfa61`，本地未推送）：断流时主对话保留「[未完成]」提示（产品取舍），工具循环断流不执行工具 | `ai-profile-integration` |
| story_loom | `E:/my/桌面软件tauri/story_loom` | crates.io 版本（`src-tauri/Cargo.toml`，chat + client + image + video + tts） | `0.2.3` | 2026-12-23 | **四种能力全用**：预置 · 端点 · 验证 · 限额 · ai.profile 单条与打包 + 导出 · 超长识别 · 生图 / 视频 / 配音调用（`media`，实现即来自它）；任务编排、上下文组装、对话实现留在应用；**流式解码**（`provider.rs` 两个协议共用 `pump_stream`，提交 `847ba6c`，本地未推送）：断流 / 流内错误 / 非事件流都改为报错，断流归 `ProviderErrKind::Network`（全本生成会重试整章，最多 3 次） | `ai-profile-integration` |
| reeve | `E:/my/桌面软件tauri/reeve` | crates.io 版本，**两处同值**：`src-tauri/Cargo.toml`（chat + client）与 `src-tauri/reeve-core/Cargo.toml`（只开 chat）；移动端经 `reeve_core::ai_profile` 跟随 | `0.2.3` | 2026-12-23 | 预置 · 协议 · 端点 · 验证 · 限额 · 模型清洗 · 历史裁剪 · ai.profile 单条与打包（桌面）；端点 · 预置 · 清洗（移动） | `ai-profile-integration` |
| prism | `E:/my/桌面软件tauri/prism` | crates.io 版本（`src-tauri/Cargo.toml`，chat + client + image）；`mobile-tauri` 壳不依赖 | `0.2.3` | 2026-12-23 | 对话预置 · 协议（OpenAI 兼容 + Anthropic）· 端点 · 验证 · 模型清洗 · 限额 · 历史裁剪与超长重试 · ai.profile 单条与打包 + 导出 · **生图预置与调用**（`media::image`）；**流式解码**与**生图预置反推**（`infer_preset_key_for`）、素材库图片尺寸读真实宽高（提交 `e233275` / `82d65ff` / `e919ae3`，本地未推送，会话收尾以 prism 仓库为准）；对话实现、配图落盘入库留在应用 | `ai-profile-integration` |
| aibid | `E:/my/backend_tauri/aibid` | crates.io 版本（`desktop/src-tauri/Cargo.toml`，`client` + 默认 `chat`）；桌面端 | `0.2.3` | 2026-12-23 | 对话预置 24 家 · 协议（OpenAI 兼容 + Anthropic）· 端点 · 验证 · 模型清洗 · 限额 · 超长识别 · ai.profile 单条与打包 + 导出（不带密钥）；对话 / 流式 / Anthropic 线格式 / 重试 / 代理 / 密钥存储留在应用；**视觉 / 向量维度**（crate 没有）做成 `model_caps.rs` 叠加表。**流式解码**（`stream`，本地 SSE 解析器已删，提交 `57ca6cc` / `63cbf42`，本地未推送）。未发布过，按用户决定不写存量迁移（接入提交 `bc15d13` / `bb76bfa` / `51aa48e`） | `ai-profile-integration` |
| mowen（墨问） | `E:/my/桌面软件tauri/mowen` | crates.io 版本（`src-tauri/Cargo.toml`，chat + client）；只有桌面端 | `0.2.3` | 2026-12-23 | 对话预置 · 协议（OpenAI 兼容 + Anthropic）· 端点 · 获取模型（`client::verify`）· 预置限额（只用来压低 Anthropic 的 `max_tokens`）· ai.profile 单条与打包 + 导出 · **流式解码**（`stream`，本地 SSE 解析已删）：断流 / 流内错误 / 非事件流 / 写到输出上限都报错，不返回半截正文；请求体、隐私脱敏、密钥（系统钥匙串）留在应用。**存量地址修正**已做：启动时一次性给旧的 OpenAI 兼容地址补 `/v1`，用配置标志而不升数据库版本（`services/ai/exchange.rs`）。提交 `e6ad279`，本地未推送；2026-12-23 用真实 DeepSeek 密钥在测试机实测两种协议的对话、导入、获取模型通过，多条导入界面与「一键改用地址」未实机验证 | `ai-profile-integration` |

> ⏳ sigil / knowledge_base / onestop / story_loom / reeve 的界面改动都**尚未实机验证**；代码测试全绿。
>
> 2026-12-23：**`0.2.3` 已发布到 crates.io**（tag `v0.2.3` 指向 `951e802`，CI 全绿，docs.rs 已构建；文档站 `25d46e4` 已推三个远程）。首次经 Sigil `crates_publish` 发布。
> 内容：导入 ai.profile 时按地址认出 Anthropic 入口；Anthropic 官方档默认换 `claude-opus-5-6`、通义默认换 `qwen3.7-plus`（`qwen-plus` / `qwen-max` 2027-03-01 停服），另补一批新模型。
> **八家当天全部升到 `0.2.3`**（已推送到各自的 Gitee 与 GitHub 主仓库；锁文件只变 ai-profile 两行）：
> sigil `7566842`（2246 条）、knowledge_base `e949f85f`（1274 条）、onestop `f666417`（509 条）、story_loom `7229641`（测试目标编译通过，未实跑）、reeve `d4750e69`（桌面 2030 条 + 手机端 226 条；当时红的技能文档镜像测试已由 `1974d6a3` 修好）、prism `ad607b3`（265 条）、aibid `a0c6343`（1111 条，看图模型表同步加 Opus 5.6 / Sonnet 5.6）、mowen `9392862`（88 条）。
> ⏳ 界面未实机验证。
> Sigil 按仓库内 `target/package/` 找闸门产物，本机设了 `CARGO_TARGET_DIR` 时要用 `env -u CARGO_TARGET_DIR cargo package -p ai-profile` 打包，否则预检报「还没有闸门产物」。
> ⚠️ 待修：硅基流动 2026-12-18 起生图接口停用 `image` 参数、改用 `images: [{url}]`，本库的参考图仍按 `image` 发，未实测影响。
>
> 2026-12-15：**`0.2.2` 已发布到 crates.io**（tag `v0.2.2` 指向 `d305a62`，CI 全绿；文档站 `0611822` 已推三个远程）。纯预置数据：Codex 档默认换 `gpt-6.3-astra`、去掉 `gpt-5.6-sol` / `gpt-5.6-terra`，OpenRouter 补 6 条。
> Sigil 尚无 `crates_publish` 能力，经用户当次授权直接 `cargo publish`（钩子未改）。
> **七家当天全部升到 `0.2.2`**（均为本地提交，只动 `Cargo.toml` + `Cargo.lock`，锁文件只变 ai-profile 两行，零代码改动；knowledge_base / onestop / reeve 的 `cargo update` 又顺带改了 toml / libloading / windows-sys，已取回原文件手改）：
> sigil `694b88e`（lib 2129 + tsc）、knowledge_base `1f87e8d4`（lib 1231 等）、reeve `3f7cdd47`（两处同值，lib 1620 等）、prism `a2faaaa`（179）、onestop `e87149a`（503）、aibid `ce3605e`（1107）、story_loom `bea1052`（测试目标编译通过）。
> 用户能感知的变化：新建「Codex 客户端」供应商时默认模型为 gpt-6.3-astra；OpenRouter 下拉多 6 条。⏳ 未实机验证。
>
> 2026-12-12：**`0.2.1` 已发布到 crates.io**（tag `v0.2.1` 指向 `a25880a`，CI 全绿，docs.rs 已构建；文档站 `e73f556` / `9ad8f92` 已推三个远程，顺带补上 0.2.0 漏掉的同步，安装示例改成 `"0.2"`）。
> 内容：Kolors 只收单张参考图（多张时只带第一张，新增 `supports_multi_ref`，story_loom 实测反馈）+ OpenAI 官方 / Codex 档加 `gpt-6.3-astra`、MiniMax 档加 `MiniMax-M4`（默认模型都不动）。
> 0.2.0（2026-12-08，视频带声开关 `VideoGenParams::audio`）当时只有 story_loom 升了，其余六家这次从 `0.1.9` 直接升到 `0.2.1`。
> **七家当天全部升到 `0.2.1`**（均为本地提交，只动 `Cargo.toml` + `Cargo.lock`，锁文件只变 ai-profile 两行，零代码改动；knowledge_base / onestop / reeve 的 `cargo update` 顺带改了 toml / libloading / windows-sys，已取回原文件手改）：
> sigil `6db3c38`（lib 2122 + tsc）、knowledge_base `7fbe4a04`（lib 1220 等）、reeve `11cddbee`（两处同值，1975 条通过；唯一失败 `codex_skills_mirror_claude_skills` 来自别的会话未提交的技能文件）、
> prism `59821b3`（183 条）、onestop `592b31f`（503 条）、aibid `5bc4837`（1103 条）、story_loom `cf5bf87`（0.2.0 → 0.2.1，本地 `[patch.crates-io]` 已去掉；测试目标编译通过）。
> 用户能感知的变化：预置下拉多了 gpt-6.3-astra / MiniMax-M4；用生图的 story_loom / prism / onestop 给 Kolors 多张参考图不再 400。⏳ 未实机验证。七家当天已推主仓（Gitee + bkywksj GitHub；story_loom 另推 GitCode，CI 轮换号的 githubN 远程没推）。
> 提醒：本机 E 盘 2026-12-12 曾被编译缓存写满（并行跑多家 `cargo test` 时），下游测试建议串行跑。
> prism 已在 tauri dev 里验证「获取」（文本 / 图片），测试连接、导入导出、生图还没实测。
>
> 2026-10-01：**`0.1.4` 已发布到 crates.io**（tag `v0.1.4` 指向 `171e70b`，docs.rs 的 `stream` 与 `infer_preset_key_for` 已核对，文档站已同步）。
> **sigil 已升到 `0.1.4` 并迁移流式**（提交 `841b309`，2026-10-01，已推 GitHub / Gitee）：删掉 `OaStream` / `parse_sse_event` /
> `handle_anthropic_sse_event` / `openai_stop_reason` / `looks_like_html`，两个协议共用一个 `pump_stream`；
> 全量测试 lib 1551 条通过，**用户已实机验证通过**（2026-10-01）。
> **prism、aibid、onestop 也已升到 `0.1.4` 并迁移流式**（2026-10-01，均本地提交未推送，待用户实机验证）：aibid 615 条测试通过，`finish_reason` 词表换算守住 AI-04 截断闸门，断流改为报错而不再静默成功；onestop 有三处解析（主对话 + agent 两路工具循环），Anthropic 那路原先会在工具参数中途断流时拿空参数 `{}` 去执行工具，已修。
> knowledge_base / story_loom / reeve 也已升到 `0.1.4`（2026-10-01，本地提交未推送，零代码改动）：提交 `aeb5f2b` / `25f5e95` / `729d558`；
> knowledge_base lib 889、reeve 1110 全过，story_loom 测试代码编译通过（lib 单测受 WebView2 所限不运行）。
> **全部下游现已引用 `0.1.4`。** 其中流式解码：story_loom 已迁（见上表），knowledge_base 也已迁（Ollama 原生 NDJSON 除外，lib 904 条全过），
> 断流原先会静默当成功；**reeve 的 AI 助手完全没有流式**（`llm_chat` 整段返回、「停止」只是前端软标志），属新增功能而非迁移，先出方案再定。
>
> 2026-10-02：**`0.1.6` 已发布到 crates.io**（tag `v0.1.6` 指向 `74277d7`，CI 全绿，docs.rs 已构建）。纯预置数据补丁：Claude 候选清单加入 Sonnet 5.5（官方档 / Claude Code 档 `claude-sonnet-5-5`，OpenRouter 档 `anthropic/claude-sonnet-5.5`），**不改任何预置的默认 model、不填静态限额**。
> 下游**不用急着升**：这只是下拉候选里多一项，用户本来就能手填任意 id；各家顺手 `cargo update -p ai-profile` 即可，零代码改动。
>
> 2026-11-27：**`0.1.9` 已发布到 crates.io**（tag `v0.1.9` 指向 `6d7d1c7`，CI 全绿，文档站已同步）。两件事：
> ① 新增 `sampling` 模块 —— story_loom 用户反馈选 Kimi `kimi-k3`「测试连接」一律 400：Moonshot K 系在 OpenAI 兼容接口上 temperature 只接受 1，
> 下游写死的 0 / 0.2 / 0.7 全被拒。两道防线：发送前 `temperature_for` / `fixed_sampling` 纠正，表外模型被拒（`is_sampling_rejected`）去掉采样参数重发一次；
> ② 逐家核对模型清单，换掉 9 条已被服务商下线的默认模型（火山方舟 / 千帆 / MiMo / Groq / Together / Seedream / Seedance / OpenAI 生图 / 硅基视频），MiniMax 对话地址改 api.minimax.cn。
> 硅基四档与 Kimi 已用真实密钥调通（MiniMax-H3 视频用现有请求体即可）。
> **七家下游当天全部升到 `0.1.9`**（当天已推送主仓：story_loom / knowledge_base / sigil / reeve / onestop / prism；aibid 压在别的会话 24 个进行中的提交上，暂未推送；Cargo.lock 都只动 ai-profile 两行，sigil / reeve / story_loom / knowledge_base 的 `cargo update` 顺带改了别的包，已取回原文件手改）：
> - **接入两道防线**（发 temperature 的四家）：story_loom `d298638`（`post_openai` 流式 / 非流式共用，services::ai 120 条）、
>   knowledge_base `201ba1f`（`send_chat` 统一 12 处 OpenAI 兼容请求，lib 1167 条）、onestop `72dbeec`（并进主对话原有的自愈重试循环，agent 工具循环也挂了兜底，364 条）、
>   aibid `bfe00c4`（并进关思考 / response_format / stream_options 的同一套「去字段重发」，顺带修了 f32 温度写进 JSON 变 0.6999… 的老问题；`model_caps.rs` 补 DeepSeek-V4.1-Flash / V4-Pro 为纯文本，1061 条）
> - **只升依赖**：sigil `ea208de`（2144 条 + tsc）、reeve `8744086`（两处 Cargo.toml 同值，1885 条）、prism `2a044a2`（177 条）
> - 用户能感知的变化：Kimi K 系模型可以正常测试连接与对话（前四家）；新建供应商时预置下拉的默认模型更新（已存配置不会被改，选了已下线模型的老配置要用户自己换）。⏳ 均未实机验证
> - 待办：OpenAI 配音 `tts-1` 等 2027-01-06 停服，官方替代只走 Realtime API；硅基生图默认带「AI 生成」水印，关不关由各应用决定
>
> 2026-11-17：**`0.1.8` 已发布到 crates.io**（tag `v0.1.8` 指向 `401be17`，CI 全绿）。只改 `VerifyError::AuthFailed` 的提示文字：「密钥无效或已过期：…」→「鉴权失败（密钥无效、已过期，或账号 / 地区无权访问）：…」（403 常是地区限制 / 未开通，onestop 实测踩到），`code` / `detail` / 线格式不变。**onestop 已升**（`8eda463`，桌面端 334 条通过，本地未推送；「拉取模型」直接显示 crate 的错误文字，升级即生效）。其余六家不急：`cargo update -p ai-profile` 即可；其中 cross_pilot、knowledge_base、reeve、sigil 按 `code` 自写了「密钥无效或已过期」文案，不读 crate 文字，要统一说法需各自改界面文案。
>
> 2026-10-08：**`0.1.7` 已发布到 crates.io**（tag `v0.1.7` 指向 `8d80dce`，CI 全绿，docs.rs 已构建，文档站已同步）。新增按服务商登记的「关掉思考」参数：
> `preset::thinking_off_params(protocol, base_url)` / `ProviderPreset::thinking_off_params()`，线格式多一个 `thinkingOff`（对象或 `null`）。
> 需求来自 **sigil 的网页翻译**（deepseek-flash 一批段落光思考就用掉 4000 多 token）；sigil 接入时：翻译请求并入这些字段（已有同名键不覆盖），被拒（4xx）时去掉重试一次。
> 其余下游**不调用新接口就零变化**，`cargo update -p ai-profile` 即可。用 `with_thinking_off` 自建预置的下游注意：写成非 JSON 对象时，序列化整个目录会报错。
>
> 2026-10-08：**sigil 已升 `0.1.7` 并接入关思考**（提交 `c279405`，本地未推送；全量 1847 条通过，开发版实测一批 29 段 1.95 秒 / 输出 347 token，此前同一批光思考就 4253 token、正文 0 字）。
> 接入时的三条经验，其他下游照做：① 并进请求体顶层、**已有同名键不覆盖**；② 被拒（400 / 422）且**不是上下文超长**时去掉字段重发一次，重发成功才记住这个「地址 + 模型」，
> 重发也失败说明不是这个字段的问题，不记；③ 智谱 GLM-5.3 强制思考、百炼 `qwq-plus` 只能思考，文档没写发了会怎样，所以第 ② 条的兜底不能省。
> 另：`preset::thinking_off_params` 只认 crate 自己的预置，下游用 `PresetCatalog` 加 / 覆盖的条目要自己按 key 取（与 `model_limits` 同一设计）。
>
> 2026-10-08：**其余六家也升 `0.1.7`**（均为本地提交，只动 `Cargo.toml` + `Cargo.lock`，锁文件只变 ai-profile 的版本与校验和两处，零代码改动、没有调用新接口）：
> knowledge_base `2cb073c`（lib 904 + kb_core 5 条）、onestop `ff1d1af`（223 条）、aibid `2d2a5ad`（615 条）、prism `032d587`（154 + 11 = 165 条）、
> reeve `f9bff98`（两处 `Cargo.toml` 同值，`cargo test --workspace` 1217 条，比上次多出来的是工作区里别的会话的未提交改动一并编译进来；`mobile/src-tauri/Cargo.lock` 固定 git `0.1.0`，不动）、
> story_loom `071ac43`（所有测试目标编译通过，lib 单测受本机缺清单所限不运行，同 `0.1.4` 基线）。**至此七家下游全部引用 `0.1.7`。**
> 用户可感知的变化：这六家无（没人调用 `thinking_off_params`）；以后要给翻译 / 摘要类任务关思考时，照 sigil 的三条经验接。
>
> 2026-10-01：**`0.1.5` 已发布到 crates.io**（tag `v0.1.5` 指向 `5986832`，CI 全绿，docs.rs 与文档站已同步）。它给 `stream` 加了 opt-in 的 `StreamDecoder::with_thinking_blocks(true)`（保留 Anthropic thinking 块含 `signature`，供带工具调用的多轮回传）与 `outcome.usage` 的 cache 读写 token**，
> 是 reeve AI 助手接流式的前置条件。默认关闭，**现有下游不用改，`Cargo.toml` 的引用也不用动**：六个下游没人调用该选项，`outcome.content` 不变。
> 需要回传 thinking 块的应用（目前只有 reeve 的方案会用）升到 `0.1.5` 即可用。
>
> 2026-10-02：**下游升 `0.1.6`**（均为本地提交，只动 `Cargo.toml` + `Cargo.lock`，锁文件只变 ai-profile 的版本与校验和两处）：sigil `831afae`（全量 1644 条通过）、prism `6d49463`（165 条）、aibid `b039938`（615 条）、onestop `fa6b6c4`（212 条）、story_loom `07b6b50`。
> story_loom 的主包 lib 单测在本机起不来（缺 Common-Controls v6 清单，0xC0000139，`0.1.4` 基线同样），该家以所有测试目标编译通过为准。
> **reeve 与 knowledge_base 随后也升到 `0.1.6`**（本地提交）：reeve `073f7f6`（此前已是 `0.1.5` 并调用 `with_thinking_blocks`；两处 `Cargo.toml` 同值，`cargo test --workspace` 1153 条通过，含后端流式 `llm_stream` 27 条；`mobile/src-tauri/Cargo.lock` 固定 git `0.1.0`，不动）、knowledge_base `deb640b`（lib 904 条 + kb_core 5 条通过，迁移时新增的 16 条流式端到端测试全部通过）。**至此七家下游全部引用 `0.1.6`。**
>
> 迁移时的两个提醒（sigil 踩到的）：
> ① 构建脚本会撞 `tauri dev` 开发版占用的 `dokan2.dll`（os error 32），验证用独立的 `CARGO_TARGET_DIR` 完整重编，别去关别人的开发版；
> ② `cargo update -p ai-profile` 可能把别的包（errno / rustix / tempfile 等）的 `windows-sys` 引用顺手改旧，
> 提交前看锁文件 diff，只应动 ai-profile 一个包，否则从 HEAD 取回原文件、手改版本和校验和两行。
>
> prism 升级到 `0.1.4`（`infer_preset_key_for` 所在版本）时要做两件事，见 CHANGELOG `0.1.4`：
> ① 删掉本地的 `infer_image_preset_key`，改调 `preset::infer_preset_key_for(Kind::Image, …)`（按 `crate-boundary` 删副本）；
> ② 素材库记的图片尺寸改为从出图字节读 —— 请求的 `IMAGE_SIZE` 对火山方舟 / OpenAI 官方不生效（方舟按模型默认尺寸出图）。
> 它反馈的另两条（生图请求体补 `size`、按能力分类模型）结论与待办见 `docs/tasks/` 里的「prism接入反馈三条」。
>
> 🔴 **流式解码（`stream`，0.1.4 起可用）的迁移计划**（任务见 `docs/tasks/` 里的「流式解码」；迁移顺序 sigil → prism → aibid → onestop，一次一家，四家已全部迁完）：
> - **sigil 先改**：删本地 `OaStream`、`parse_sse_event`、`handle_anthropic_sse_event`、`openai_stop_reason`、`looks_like_html` 及其测试，
>   用 `StreamDecoder::push` 的事件映射到现有前端事件，`Done.response` 用 `StreamOutcome::content`；
>   取消接线、`stream_options` 重试与「按地址记住」留在应用。注意三处行为变化：`ToolUseStart` 延迟到工具名已知才发；
>   Anthropic 流内 `error` 变成终态；多字节字符跨包不再丢字。
> - **prism 优先**：它已有字节缓冲、`[DONE]`、流内 error、role-only 首块，缺 usage、finish_reason、断流检测（流断了当成功）、2xx 回网页、`stream_options` 重试。
> - **其余（aibid / onestop / story_loom / knowledge_base）不强制**，下次动对话功能时迁；aibid、onestop 逐块 `from_utf8_lossy` 的乱码会随迁移自然修好。
>   knowledge_base 的 Ollama 原生 NDJSON 不在 `stream` 范围内，留在应用。
> - **aibid 迁移时注意**（2026-10-01 摸底，`desktop/src-tauri/src/llm.rs` 的 `chat_stream`）：
>   ① 只有文本流，无工具调用；回调是 `on_delta(&str)`，返回 `Err` 即取消，收尾用 `ChatReply { content, finish_reason, usage }`；
>   ② 🔴 **`finish_reason` 的词表**：aibid 用 OpenAI 词表（`stop` / `length` / `tool_calls`）并有截断闸门（AI-04，认 `length`），
>   crate 的 `StopReason` 是 Anthropic 词表（`end_turn` / `max_tokens` / `tool_use`），迁移时必须换算回去，闸门语义不能变；
>   ③ `Truncated`（断流）当前会表现为 `finish_reason` 为空，要核对闸门对空值的处置，别让断流变成静默成功；
>   ④ `stream_options` 重试现在是按**错误字符串**判（`is_stream_options_unsupported`），`stream_send` 在判之前已把响应压成字符串，
>   换成 crate 的 `is_stream_options_rejected(status, body)` 需要把状态码带出来；
>   ⑤ 保留：429/5xx 退避重试、`is_stream_unsupported` 回落非流式（`commands::stream_or_chat`）、`report()` 记账；
>   ⑥ 逐块 `from_utf8_lossy` 的中文乱码会随迁移修好；`ai-profile` 依赖 features 是 `["client"]` 且没关默认特性，所以 `chat`（含 `stream`）已开。
>
> story_loom 的本机 lib 单测有 WebView2 入口崩溃（环境问题），
> 应用侧纯函数测试（`legacy_endpoint` / `provider_share`）是在临时 crate 里 `#[path]` 引入实跑的。
>
> 🔴 **只属于个别应用的服务商不进 crate**（2026-09-24 撤回中宇AI智行）：那个应用用 `PresetCatalog::new().extend(&LOCAL)` 自己加，
> 目前只有 story_loom 在用（`local_presets.rs`，四种能力各一条，视频带 `video_api=newapi`）；onestop 不接中宇，它的 `local_presets.rs` 是空表。
>
> onestop 的多模态预置已改用 crate（`850eb77`）。它自己的生图 / 视频 / 配音调用只支持三种协议，所以预置按协议过滤；
> 要支持海螺 / Vidu / 火山语音等，得先把调用换成 `media`（StoryLoom 在用），再放开过滤。
>
> 2026-09-25：五家升到 **`0.1.3`**，做法同 0.1.2，零代码改动，锁文件只动 ai-profile 一个包，2026-09-25 已推送（连同技能更新提交；sigil 同批推了 crates.io 发布能力的 7 个提交）。
> 测试：sigil 1468 / reeve 1104 / knowledge_base 890 / onestop 199 全过；story_loom 测试代码编译通过。
> 提交：sigil `d14e3a9`、reeve `e9d3b81`、knowledge_base `f81e2f7`、onestop `6279cb3`、story_loom `26bd357`。
> 用户能感知的变化：「Anthropic 官方」档不填地址也能「获取模型」；地址填到网站根目录时报「地址不对」而不是假成功。
>
> 2026-09-25：五家升到 **`0.1.2`**（`Cargo.toml` 最低版本改为 0.1.2 + `cargo update -p ai-profile`，
> Cargo.lock 只动 ai-profile 一个包），零代码改动，均只本地提交、未推送。
> 测试：sigil 1419 / reeve 1104 / knowledge_base 890 / onestop 198 全过（knowledge_base 此前 2 条既有失败已不复现）；
> story_loom 测试代码编译通过（lib 单测仍受 WebView2 环境所限）。
> 提交：sigil `c96b16a`、reeve `15b08f0`、knowledge_base `933cb96`、onestop `024831b`、story_loom `8fb20f4`。
>
> 2026-09-24：五家统一从 git 提交号切到 **crates.io `0.1.1`**（首个正式发布版），均只本地提交、未推送。
> 各家测试：sigil 1419 / reeve 1104 / onestop 198 全过；story_loom 编译检查通过（lib 单测受 WebView2 环境所限，
> 迁移对照测试在临时 crate 实跑 13/13）；knowledge_base 有 2 条**与本库无关**的既有失败
> （`dataview_recent_notes_orders_by_updated_at`、`tag_path_segments_independent_namespace`，Cargo.lock 只变了 ai-profile）。
>
> ⚠️ 0.1.1 起 Anthropic 协议自动补 `/v1`。onestop 的 v16 迁移因此把「带路径、无版本段」的 Anthropic 地址钉上 `#`，
> 保证升级前后请求同一地址；reeve / knowledge_base / sigil / story_loom 的旧规则本来就补 `/v1`，不受影响。

> 升级一个下游 = 改它 `Cargo.toml` 里的 `version`（补丁版本也改）+ `cargo update -p ai-profile`（锁文件只动这一个包）→
> 在该项目跑全量测试 → 按它自己的节奏发版 → **回来改上表的「当前引用」和「最后同步」**。
> 漏了最后一步，下次就不知道它落后多少。

## 计划接入

按顺序。每家接入时在 `docs/tasks/active/` 建一份任务文档，完成后归档，并把它移到上表。

| 顺序 | 项目 | 现状（2026-09-23 盘点） | 接入时必须处理 |
|---|---|---|---|
| 1 | sku_lane（`E:/my/桌面软件tauri/sku_lane`，品道 · 电商铺货） | **2026-09-29 接入中**（由 sku_lane 仓库里的会话实施）。未发布（无 tag）。`services/ai.rs`（169 行）**写死 DeepSeek 一家、模型 `deepseek-chat`** —— 该别名 2026-07-24 已下线，**AI 选品评分 / 改写标题现在就是坏的**；无服务商选择、无 `ai.profile` | ① 用户只能填一个 DeepSeek 密钥：接入即新增「模型服务」设置（选服务商 / 获取模型 / 测试连接），属新增界面 ② 未发布，不写迁移 ③ 优先级最高：现在是坏的 |
| 2 | reka（`E:/my/桌面软件tauri/reka`，HTTP 接口调试工具） | **2026-09-30 接入中**（由 reka 仓库里的会话实施）。未发布（无 tag）。后端 `services/ai_llm.rs`（244 行）按 provider 分派 Anthropic / OpenAI 两套对话，OpenAI 分支**自动补 `/v1`**；前端 `AiSection.tsx` 写死 5 家预置（DeepSeek 默认 `deepseek-chat`，别名已下线）；另有 **TS 版 `lib/aiProfile.ts` 解析器**（117 行）+ `commands/ai_profile.rs` | ① 前端预置表、TS 解析器删掉，改用 crate ② 地址规则换成 crate 的（原样使用），未发布，不写迁移 ③ 对话实现（两套协议）留应用 |
| 3 | shop_sage（`E:/my/桌面软件tauri/shop_sage`，购物参谋） | **2026-09-30 接入中**（由 shop_sage 仓库里的会话实施）。未发布（无 tag）。服务商是手填自由文本（无预置），协议靠 provider 字符串是否含 "anthropic" 判断；`ModelProfilesSection` / `ImportDialog` / `ShareDialog` 与 **TS 版 `lib/aiProfile.ts` 解析器**（sigil 接入时删掉的那种漂移副本）；`services/ai/client.rs` 手写端点拼接与 Anthropic 分支 | ① 删 TS 解析器，导入导出走 crate 的 `parse_profile` / `to_profile` ② 未发布，不写迁移 |
| 4 | cross_pilot（`E:/my/桌面软件tauri/cross_pilot`，跨翼 · 亚马逊多店驾驶舱） | 2026-09-26 盘点，未开工。🔴 **已发布**（tag `v0.1.0`，updater 指向 R2，文档站有下载页）。前端 `providerPresets.ts`（285 行，9 家）+ TS 版 `aiProfile.ts`；后端 `services/provider/llm.rs` | ① 🔴 已发布：存量配置的地址写法 / 预置 key 变了要写迁移 + 对照测试（照 reeve / knowledge_base 的范例） ② 工作区有 9 个未提交文件（license / store，2026-07-11 起搁置，非进行中的会话）：接入时不碰、不提交 |
| 5 | crosspilot_erp（`E:/my/backend_tauri/crosspilot_erp`，跨翼 ERP，Aegis 派生；私有化部署） | 2026-09-30 盘点，未开工。**服务端**有 AI 功能但全是 mock：AI Listing 工厂（生成 / 优化 / 翻译，`server/src/listing.rs`）、差评 AI 回复草稿（`server/src/api/review.rs`）；真实调用待办 B-016（Key 走 env `AEGIS_LLM_KEY`，未接）。桌面端 / 移动端无模型调用 | ① 🔴 首个**服务端**下游：Key 只在服务端、绝不进 WebView；配置放 env 还是 admin 后台 + 服务端加密存储，照 Aegis 的 `ai-profile-onboarding`（2026-09-30 新增）定 ② 这是把 mock 换成真实调用 = 新功能，先出方案给用户确认再动手 ③ 未配置时保留 mock 降级 |

### 🔴 存量地址修正（已发布过的下游都要做；reeve、knowledge_base 已做完，可作范例）

这三家的旧逻辑会**自动补 `/v1`**（reeve、knowledge_base 末尾加 `#` 可以禁止补），
crate 的规则是**原样使用、绝不推断**。三家都已发布过，用户存下的配置里一定有不带 `/v1` 的地址 ——
直接换成 crate，这些配置全部 404，而且用户看不出原因。

做法：接入时写一次性数据修正 —— **用该应用自己的旧补全逻辑**把存量 `base_url` 规范成完整地址
（补上 `/v1`、去掉末尾 `#`），修正完成后再删旧逻辑。

- 修正逻辑留在应用侧，**不进 crate**：它是各家历史包袱，不是通用知识
- sigil 没做这一步，是因为它当时还没发布过（未发布期不加迁移代码）
- onestop 的旧规则最简单（只有主机名时补 `/v1`），见 `src-tauri/src/provider/legacy_base_url.rs`，入口是 schema v16
- knowledge_base 的做法见 `src-tauri/src/services/legacy_api_url.rs`（它的旧规则把 `v1.5` 也算版本段，与 reeve 不同 ——
  **各家要冻结自己的旧规则**，不能共用一份）
- **reeve 的做法可直接照搬**（`reeve-core/src/legacy_base_url.rs`）：
  - 对照测试里冻结一份旧拼接规则，断言「旧规则(原值) == crate(修正值)」—— 以它为判据
  - 🔴 修正函数必须**幂等**：带 `#` 的地址原样保留（去掉 `#` 再修一次会被补成 `…/v1`）
  - 🔴 只对**旧来源**修正：升级迁移一次；备份恢复看备份清单的 schema 版本；
    跨端同步看载荷标记。新数据再修正会把用户刻意不带版本段的地址错补 `/v1`
  - 默认端点若是不带 `/v1` 的根地址，也要改用 `Protocol::default_base_url`
  - 应用若在「留空」时把默认地址写进库（reeve 移动端就是），迁移也要覆盖它

## 不接入

| 项目 | 原因 | 决定时间 |
|---|---|---|
| tauri-cc（智码 AICoder） | 模型服务与登录 / 账号体系耦合；**完全不接**，包括 ai.profile 协议层 | 2026-09-23 |
| ai-station | 项目**不再维护**，不接入（原计划排第 1） | 2026-09-24 |

## 未登记的 ai.profile 实现

盘点时发现另有 9 个项目自带 ai.profile 实现：quant_helm、reka、cup_watch、db_pilot、lumafind、
hindsight、cross_pilot、shop_sage、zhongyu_comic。其中 reka、cross_pilot、shop_sage 已于 2026-09-26 移入上方「计划接入」，
剩下 6 个仍按下面的规则处理。

🔴 **不预先登记**。哪个项目要改时，先确认它要不要接入、接到哪一层，确定了再加进上面的表。
（用户 2026-09-23 的决定：每次改前确定了再登记。）

## 发布形态

已发布到 crates.io（`0.1.0` 起，最新以 `docs/versioning.md` 与 crates.io 为准），「已接入」表里的下游都按**版本号**引用。
发版流程见技能 `crate-release`；0.x 阶段 minor 视为破坏性版本，判定规则见 `docs/versioning.md`。

发布前（2026-09-22 ~ 24）下游按 git 提交号引用 —— 那段时间改 API 不必背 semver 包袱，
五个应用都接入跑通后才发了 `0.1.0`。
