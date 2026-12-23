# Changelog

本项目遵循 [语义化版本](https://semver.org/lang/zh-CN/)，版本位的判定规则见
[`docs/versioning.md`](docs/versioning.md)。

## [未发布]

## [0.2.3] - 2026-12-23

**升级只需把 `Cargo.toml` 里的 `ai-profile` 改成 `"0.2.3"` 再 `cargo update -p ai-profile`，不用改代码。** 一处导入修复 + 预置数据更新。

### 修复
- **导入 `ai.profile` 时按地址认出 Anthropic 入口**：`provider: "deepseek"` + `https://api.deepseek.com/anthropic`、又没带
  `hints.toolId` 的配置，原先判成 OpenAI 兼容，请求必是 404。现在 provider / model / toolId 都看不出来时再看地址路径：
  有一段恰好是 `anthropic`，或末段是 `messages` → Anthropic。只看路径不看主机名；末段是 `completions` 的仍按 OpenAI 兼容。
  - 谁受影响：所有用 `parse_profile` / `parse_profiles` 做粘贴导入的下游，不用改代码。已存的配置不变。
  - 这类配置若又没写 `model`，下游按协议兜底的默认模型会从 OpenAI 兼容那档变成 Anthropic 那档（`model_fallback` 照旧为真，提示用户确认）。
    只支持 OpenAI 兼容的场景（如生图）会把它当作不支持的协议处理，而不是导入一条用不了的配置。

### 变更（预置数据，均于 2026-12-23 按各家官方文档核对）
- **Anthropic：加入 `claude-opus-5-6`、`claude-sonnet-5-6`，官方档默认换成 Opus 5.6**：与 Opus 5.5 同价（$4/$20），官方建议多数场景从它开始。
  Claude Code 中转档的默认不动（中转上新滞后）。注意 5.6 要求组织开启 30 天数据保留，签了零保留且不在豁免内的组织请选 5.5。
- **通义千问默认换成 `qwen3.7-plus`，移除 `qwen-plus` / `qwen-max`**：两者已进百炼下线计划，2027-03-01 停服。
  已存的配置不会被改，仍在用这两个模型的请在停服前自行切换。
- **通义万相移除 `wan2.2-t2i-plus`、`wanx2.1-t2i-turbo` / `-plus`、`wan2.5-t2i-preview`**：同一份下线计划；默认的 `wan2.2-t2i-flash` 不受影响。
- 新增候选（默认都不动）：智谱 `glm-5.4`、火山方舟 `doubao-seed-2-2-turbo-261215`、阶跃 `step-5`、千帆 `glm-5.4`、
  Gemini `gemini-helium` / `gemini-4-neon` / `gemini-4-carbon`，OpenRouter 补 Opus 5.6、Sonnet 5.6、GLM-5.4、Gemini Helium。
- 补上官方写明的限额：GLM-5.4 / 5.3 / 5.3-Flash 为 1M / 128K，MiniMax-M4 窗口 1M。

## [0.2.2] - 2026-12-15

**升级只需把 `Cargo.toml` 里的 `ai-profile` 改成 `"0.2.2"` 再 `cargo update -p ai-profile`，不用改代码。** 纯预置数据更新。

### 变更（预置数据）
- **Codex 档默认模型换成 `gpt-6.3-astra`，并移除 `gpt-5.6-sol` / `gpt-5.6-terra`**：Codex 2026-12-02 起已把 GPT-5.6 Sol / Terra
  从模型选择器撤下，12-23 起旧会话会被自动切到 6.2 Sol / 6.1 Terra（Codex changelog），旧默认 `gpt-5.6-terra` 很快不可用。
  新默认与 Codex CLI 0.177.3 内置默认一致（维护者决定，不按「够用档」原则选 6.1 Terra）；中转站若还没上 6.3，
  建档后会报 model not found，下拉里 6.2 / 6.1 可选。`gpt-5.6-luna` 不在撤下之列，保留。OpenAI 官方档不动（官方 API 弃用页未列 5.6 系列）。
- **OpenRouter 档补 6 条**：`openai/gpt-6.3-astra`、`openai/gpt-6.2-astra`、`minimax/minimax-m4`、
  `deepseek/deepseek-v4.1-flash-1214`、`google/gemini-4-neon`、`google/gemini-4-carbon`（2026-12-15 按 OpenRouter `/api/v1/models` 核对）。
  同列的 `gpt-6.2-*-pro` 不在 OpenAI 官方 changelog 里，暂不收。
- DeepSeek 档只更新注释：`deepseek-flash` 12-14 起指向 V4.1-Flash-1214，id 与限额不变。

## [0.2.1] - 2026-12-12

**升级只需把 `Cargo.toml` 里的 `ai-profile` 改成 `"0.2.1"` 再 `cargo update -p ai-profile`，不用改代码。** 一处生图修复 + 预置数据更新。

### 修复
- **Kolors 给多张参考图不再 400**：硅基流动的 Kolors 只收单个字符串，`ImageGenParams::images` 有两张以上时
  原先按数组发，被拒「image should be a string」（2026-12-10 story_loom 实测）。现在只收单图的模型只带第一张
  （调用方约定按重要性排序），其余模型照旧按数组发。新增 `media::image::supports_multi_ref(model)` 供下游判断
  （按模型名，不按域名认品牌）。

### 变更（预置数据）
- **OpenAI 官方档、Codex 档加入 `gpt-6.3-astra`**：OpenAI 2026-12-11 发布的新旗舰，$8/$40 与 6.2 Astra 同价（官方定价页核对）；
  Codex CLI 0.177.3 内置模型目录里排第一（`minimal_client_version` 0.177.0）。两档的**默认模型不动**：
  它是最贵的一档，且 Codex 账号仍在放量，默认换过去会替用户做花钱决定、没轮到的账号一选就被拒。
- **MiniMax 档加入 `MiniMax-M4`**（2026-12-04 发布，id 区分大小写，见 platform.minimax.io 文本生成文档）。
  国内站价格页尚未核对到限额，先不给静态窗口；默认仍是 `MiniMax-M3.1-Flash`。

## [0.2.0] - 2026-12-08

**升级要把 `Cargo.toml` 里的 `ai-profile` 改成 `"0.2.0"`**（0.x 阶段 Cargo 不会从 0.1 自动升到 0.2），**代码不用改**：
本版只有新增，没有破坏性变更。补丁号到 10 进一位是维护者的版本号习惯，不代表有不兼容改动。

### 新增
- **视频「是否带声」开关 `VideoGenParams::audio: Option<bool>`** 与 **`video::supports_audio(endpoint, extra, model)`**。
  来自 story_loom 的声音方案：用 TTS 配音时，Seedance 1.5 pro / 2.x 默认连声音一起出（多花钱、成片里还会被静音丢掉）；
  要用视频原声时，百炼 viduq3 与智谱默认却是无声。2026-12-08 对照官方文档：
  - 火山方舟 Seedance 1.5 pro / 2.x → 顶层 `generate_audio`（默认 true）；1.0 系列没有声音，不下发
  - 百炼 Vidu q3 → `parameters.audio`（默认 false）
  - 智谱 CogVideoX / Vidu 图生 → 顶层 `with_audio`（默认 false）
  - 海螺 / 硅基流动 / New API 中转站不下发
  - `None`（默认）= 不下发，请求体与旧版逐字一致；下游用 `..Default::default()` 构造的不受影响

## [0.1.9] - 2026-11-27

**升级只需 `cargo update -p ai-profile`，不用改代码。** 两件事：新增 `sampling` 模块（Kimi K 系锁死 temperature，用户选 kimi-k3 对话一律 400）；逐家核对模型清单，换掉 9 条已被服务商下线的默认模型。

### 新增
- **`sampling` 模块：锁死采样参数的模型**。来自 story_loom 的用户反馈：选 Kimi 的 `kimi-k3`，「测试连接」一律 400 ——
  应用发 `temperature: 0`，Moonshot 回 `invalid temperature: only 1 is allowed for this model`。2026-11-27 用真实密钥实测，
  Moonshot K 系（`kimi-k2.5` / `kimi-k2.6` / `kimi-k3` / `kimi-k3.1-pro`）在 OpenAI 兼容接口上四个参数都只接受一个值：
  `temperature=1`、`top_p=0.95`、`presence_penalty=0`、`frequency_penalty=0`（Anthropic 兼容地址不校验）
  - **`sampling::fixed_sampling(model)`** → `Option<FixedSampling>`：按模型 id 最后一段的前缀查表（大小写不敏感，聚合站的 `moonshotai/kimi-k3` 也命中）
  - **`sampling::temperature_for(model, requested)`**：只发 temperature 的下游用的捷径；调用方本来不发就仍然不发
  - **`sampling::is_sampling_rejected(status, body)`**：表外的模型被拒时的判定（400 / 422、提到采样参数名、不是上下文超长），
    命中就**去掉全部采样参数重发一次**。也覆盖 OpenAI 推理模型的 `Unsupported value: 'temperature' …`
  - 公开常量 `FIXED_SAMPLING_MODELS` / `SAMPLING_PARAMS`，多语言规范新增 `conformance/sampling.json`
  - 🔴 值一律 `f64`：`0.95_f32` 写进 JSON 会变成 `0.949999988079071`，服务端照样拒收

### 变更（预置数据，2026-11-27 逐家对照官方模型页 / 下线公告核对）
**以下默认模型已被服务商下线，新建档一选就报错，本版换掉**（存量配置里存的 model 不受影响，需要用户自己改）：

| 预置 | 旧默认（下线日期） | 新默认 |
|---|---|---|
| `volcengine_ark` | `doubao-seed-1-6-251015`（09-21） | `doubao-seed-2-0-lite-260428`（长期支持版） |
| `qianfan` | `ernie-4.5-turbo-128k`（10-29） | `deepseek-v4.1-flash`（官方指定替代） |
| `mimo` | `mimo-v2-flash`（06-30） | `mimo-v2.6-flash` |
| `groq` | `llama-3.3-70b-versatile`（08-16，免费 / 开发者档） | `openai/gpt-oss-120b`（官方指定替代） |
| `together` | `meta-llama/Llama-3.3-70B-Instruct-Turbo`（10-22） | `zai-org/GLM-5.3-Flash` |
| `seedream_image` | `doubao-seedream-4-0-250828`（11-24） | `doubao-seedream-5-0-flash-260915` |
| `seedance` | `doubao-seedance-1-0-pro-250528`（11-24） | `doubao-seedance-2-0-mini-260615`（官方替代） |
| `openai_image` | `gpt-image-1`（10-23） | `gpt-image-2.6-flare` |
| `siliconflow_video` | `Wan-AI/Wan2.2-I2V-A14B`（11-10） | `MiniMaxAI/MiniMax-H3`（⚠️ 参数已变，见下） |

**过时换代**（旧模型已不在官方价格 / 模型页）：`siliconflow` → `deepseek-ai/DeepSeek-V4.1-Flash`；`tencent_tokenhub` → `hy3`；
`minimax` → `MiniMax-M3.1-Flash`，且 **`base_url` 改为官方文档现行的 `https://api.minimax.cn/v1`**（旧 `api.minimax.chat` 仍留在 `match_hosts`，存量配置照样认得出）；
`stepfun` → `step-3.5-flash`。

**新增候选**：Claude `claude-fable-5-2` / `claude-haiku-5-5`（替掉 legacy 的 `claude-haiku-4-5`）；OpenAI / Codex `gpt-6.2-sol` / `gpt-6.2-astra` / `gpt-6.1-sol` / `gpt-6.1-terra`；
Kimi `kimi-k3.1-pro`；通义 `qwen3.8-flash` / `qwen3.7-plus` / `qwen4-max`；Gemini `gemini-4-hydrogen`；xAI `grok-4.3`；OpenRouter 同步补齐；
硅基生图 `Tongyi-MAI/Z-Image-Turbo` / `Qwen/Qwen-Image`；海螺 `MiniMax-Hailuo-2.3` / `2.3-Fast`；Vidu fast 两款；万相 `wan2.5-t2i-preview`；OpenAI 配音 `gpt-4o-mini-tts`。

**删除已下线的候选**：`kimi-k2-0711-preview`、`qwen3-max` / `qwen-turbo`（10-10）、硅基 FLUX.1 两款与 `fish-speech-1.5`、`dall-e-3` 等。

**刻意没换的默认**：OpenAI 官方仍是 `gpt-5.6-terra` —— `gpt-6.1-terra` 更便宜，但官方写明它调工具必须走 Responses API，
走 Chat Completions 带 tools 的下游换过去会坏；Kimi 仍是 `kimi-k3`（k3.1-pro 更便宜只见于第三方报价）；海螺仍是 `Hailuo-02`（2.3 系列支持首尾帧与否没核实）。

### 实测与待办
- ✅ `siliconflow_video`：MiniMax-H3 文档里的参数改成了 `duration` / `resolution` / `ratio` / `images[]`，但用真实密钥实测，
  `SiliconFlowVideoProvider` 现有请求体（`image_size` + `image`）照样收、首帧生效（768x1376、5.17 秒、带音轨），请求体不用改。
  硅基流动的对话 / 生图 / 视频 / 配音四档与 Kimi 档都已实测调通，`verified_at` 填 2026-11-27
- 硅基生图自 2026-09-30 起默认在图上加可见的「AI 生成」水印（关掉要带请求头 `X-Enable-Watermark: 0`）。本库没有替调用方关，
  要不要关属于产品与合规取舍，留给应用决定
- ⚠️ `openai_tts`：`tts-1` / `tts-1-hd` / `gpt-4o-mini-tts` 全部于 2027-01-06 停服，官方替代只走 Realtime API，停服前要决定这一档的去留
- 模型清洗补特征词 `minimax-h3`（视频），「获取模型」里它不再混进对话下拉；对话的 `MiniMax-M3` 不受影响

### 说明
- 不调用新接口的下游行为完全不变，`cargo update -p ai-profile` 即可。发 temperature 的下游应接入两道防线，
  否则用户选 Kimi K 系模型时对话一律 400

## [0.1.8] - 2026-11-17

**升级只需 `cargo update -p ai-profile`，不用改代码；只有一处提示文字变化，线格式不变。**

### 修复
- **`VerifyError::AuthFailed` 的提示文字不再一律说「密钥无效或已过期」**，改为「鉴权失败（密钥无效、已过期，或账号 / 地区无权访问）：…」。
  403 也会落到这个变体，而 403 常是地区限制（Anthropic 对不支持的地区直接 403）或账号没开通，原文案让用户反复换 key 也解决不了（onestop 实测踩到）。
  只改 `Display` 文字：变体、`code`（`auth_failed`）与 `detail` 都不变，按 `code` 分支的下游不受影响；
  直接展示错误文字的下游会看到新文案

## [0.1.7] - 2026-10-08

**升级只需 `cargo update -p ai-profile`，不用改代码；不调用新接口的下游行为完全不变。** 新增「关掉思考」的服务商参数表，来自 sigil 的网页翻译：
用户的 deepseek-flash 默认带思考，一批网页段落光思考就用掉 4000 多 token，译文一个字都没回来。

### 新增
- **`ProviderPreset::thinking_off`**：关思考要并入请求体顶层的字段（JSON 对象的文本），`None` = 不知道怎么关、什么都别发。
  **只登记官方文档写明了的**（2026-10-08 逐家核对）：
  | 预置 | 字段 |
  |---|---|
  | `deepseek`、`zhipu`、`volcengine_ark`、`anthropic_official`、`claude_code` | `{"thinking":{"type":"disabled"}}` |
  | `qwen`（百炼 OpenAI 兼容模式）、`siliconflow` | `{"enable_thinking":false}` |

  其余预置留 `None`：OpenAI 官方遇到不认识的参数直接 400，查不到的不猜。Anthropic 协议的两档用协议自带的 `ThinkingConfigDisabled`，
  DeepSeek 的 Anthropic 格式也认它（经 Claude Code 档的中转同样适用）
- **`ProviderPreset::thinking_off_params()`** 取解析后的 `serde_json::Map`；**`preset::thinking_off_params(protocol, base_url)`** 按已存配置取
  （先 `infer_preset_key`，按平台认而不按模型认：百炼上的 DeepSeek 模型照样用百炼的 `enable_thinking`）
- 两个常用写法的常量 **`preset::THINKING_TYPE_DISABLED`** / **`preset::ENABLE_THINKING_FALSE`**，下游自建预置用 **`ProviderPreset::with_thinking_off`**（const）登记
- 多语言规范：`presets.json` 每条预置多一个 `thinkingOff`（对象或 `null`）；`preset_lookup.json` 增加 11 条 `thinking_off_params` 用例。**已有用例一条未改**

### 说明
- 🔴 **这是尽力而为**：同一家里也有关不掉思考的模型（智谱 GLM-5.3 / 5.3-FLASH「强制思考」、百炼 `qwq-plus` 等只能思考的模型），
  文档没写发了会被拒还是被忽略。调用方应在请求被拒（4xx）时**去掉这些字段重试一次**，而不是直接报错
- 只适合不需要推理的任务（翻译、摘要、抽取）；正常对话别关
- 线格式：`ProviderPreset` 序列化后多一个 `thinkingOff` 字段（解析好的对象，不是字符串）。`#[non_exhaustive]` 结构加字段，对下游兼容
- 下游 `with_thinking_off` 写成非 JSON 对象（数组、字符串、数字、布尔、`null` 或非法文本）时，取参数返回 `None`，
  **序列化这条预置直接报错**（`thinking_off 必须是 JSON 对象，实际是…`），而不是输出字符串 / 数组 —— 两边同一口径，
  不会出现「Rust 侧不发、前端拿到一个能展开的值」。空对象 `{}` 两边都算合法（什么都不并入）。crate 自己的预置有守卫保证都是非空对象

## [0.1.6] - 2026-10-01

**升级只需 `cargo update -p ai-profile`，不用改代码；没有任何预置的默认 model 变化。**

### 新增
- **Sonnet 5.5 进候选清单**（2026-09-28 发布，接替 Sonnet 5，单价不变）：Anthropic 官方档与 Claude Code 档共用清单加 `claude-sonnet-5-5`，
  OpenRouter 档加 `anthropic/claude-sonnet-5.5`（点号写法）。**只加候选，不改任何预置的默认 model**；不填静态限额
  （同一个 id 官方 1M、经中转按 200k，共用清单填哪个都会对其中一档说错，交给端点上报或用户手填）。
  id 来源：Claude Code CLI 2.1.284 机型目录（经 tauri-cc 核对）；OpenRouter 的 id 已在其公开模型表里核对（上下文 1M、输出上限 128K）。
  `[1m]` 后缀只在中转站有区别，不进清单。预置数据更新，下游 `cargo update -p ai-profile` 即可，零代码改动

## [0.1.5] - 2026-10-01

**升级只需 `cargo update -p ai-profile`，不用改代码；默认行为与 0.1.4 完全一致。** `stream` 新增两项能力，来自 reeve 接入流式的前置要求：保留 Anthropic 的 thinking 块（含 `signature`）供回传，以及上报 cache 用量。

### 新增
- **`StreamDecoder::with_thinking_blocks(bool)`**（默认 `false`，**opt-in**）：开启后 `StreamOutcome::content` 按流里的顺序带上
  `{"type":"thinking","thinking","signature"}` 与 `{"type":"redacted_thinking","data"}`。Anthropic 要求带 `tool_use` 的多轮对话把上一轮的
  thinking 块**连同 `signature` 原样回传**，否则下一轮请求被拒；0.1.4 有意不保留它们。
  - 块号沿用 Anthropic 自带的 `index`，`content` 按 `index` 升序（稠密数组，不留空位）；**事件序列完全不变**（`ReasoningDelta` 照发、仍不带块号，
    其余事件的 `block_index` 也不变），开启与否只有 `content` 不同
  - `signature` 来自 `signature_delta`，可能分多片，按到达顺序拼接；没有 `content_block_start` 直接来 delta 的网关，按 `index` 现建块
  - 🔴 **只有 `Complete` 才带思考块**：断流 / 取消 / 流内错误时与工具调用同一条判据，`content` 只留文字（签名不全，发回去服务端必拒）
  - **没有签名的 thinking 块不进 `content`**（个别 Anthropic 兼容网关不转 `signature_delta`，这种块发不回官方端点）；思考文字仍在 `StreamOutcome::reasoning`。
    `redacted_thinking` 本身就是不透明负载，不要求签名
  - OpenAI 兼容协议：no-op（`reasoning_content` 没有签名，也没有回传要求）
- **cache 用量**：`StreamUsage` 增加 `cache_creation_input_tokens` / `cache_read_input_tokens`（序列化为 `cacheCreationInputTokens` / `cacheReadInputTokens`）。
  读 Anthropic 的 `message_start` 与 `message_delta` 里的 `usage`，累计值覆盖不累加、0 不覆盖非零，与 input / output 口径一致。
  **默认就读**（不改 `content`）。两处有意的取舍：
  - **只进 `StreamOutcome::usage`，不进 `StreamEvent::Usage` 事件**：事件是带命名字段的变体，加字段会让下游不带 `..` 的模式匹配编译失败；
    也不会因为只有 cache 变化而多发 `Usage` 事件
  - **为 0 时序列化省略**（缺省 = 0）：没有缓存的流，`usage` 的 JSON 与 0.1.4 逐字节一致
- 多语言规范：`conformance/stream.json` 的 `decode` 用例 `input` 增加可选 `thinkingBlocks`（缺省 = 关闭），新增 11 条用例
  （默认关闭时含 thinking 的流、cache 用量与 0 不覆盖、OpenAI 不读 cache、开启后的 thinking + signature + tool_use 交错与分包、无 start 事件、无签名丢弃、
  断流 / 取消 / 流内错误丢思考块、OpenAI no-op）；`rules` 增加 `thinkingBlocks` / `cacheUsage`。**已有用例一条未改**

### 说明
- OpenAI 兼容协议的 cache 字段（`prompt_tokens_details.cached_tokens`、DeepSeek 的 `prompt_cache_hit_tokens` 等）**本次未覆盖**，`StreamUsage` 里恒为 0
- 影响面：六个已接入下游都没有调用 `with_thinking_blocks`，`outcome.content` 不变；`outcome.usage` 只在 Anthropic 流带 cache 字段时多出两个值，
  下游若按字段读（`input_tokens` / `output_tokens`）不受影响。`StreamUsage` 是 `#[non_exhaustive]`，加字段对下游兼容

## [0.1.4] - 2026-10-01

**升级只需 `cargo update -p ai-profile`，不用改代码。** 新增流式解码 `stream`（各下游可逐步把自写的 SSE 解析换掉）与按能力反推预置的 `infer_preset_key_for`（来自 prism 接入反馈）。

### 新增
- `preset::infer_preset_key_for(kind, protocol, base_url)`：按能力类别从已存配置反推预置。
  对话档结果与 `infer_preset_key` 完全相同；生图 / 视频 / 配音只在该能力的预置里按 host 认，
  认不出落到该能力的自定义端点档（`custom_image` / `custom_video` / `custom_tts`）。
  此前下游要自己遍历 `match_hosts`，还得靠「没写地址、也没有 host」去猜哪条是自定义档 ——
  那是预置的内部约定，预置一变就会静默认错。`dashscope` / 硅基流动 / 火山方舟同一个 host 横跨多种能力，必须先按能力过滤
- 多语言规范：`preset_lookup.json` 增加 `infer_preset_key_for` 用例，`rules.customPresetKeys` 给出各能力的自定义档

- **流式解码 `stream`**（默认 `chat` feature，无新依赖，能编到移动端）：把 OpenAI 兼容 / Anthropic 的 SSE 字节流解成统一事件。
  各下游都在各写一套，网关怪癖（`\r\n`、keep-alive、`tool_calls` 缺 `index`、只以 `[DONE]` 收尾、断流、流内 error……）覆盖参差不齐，
  且随服务商变化。**sans-IO：只吃字节、吐事件，不发 HTTP、不绑异步运行时**；请求体、HTTP 客户端、取消接线、工具循环仍留在应用。
  - `StreamDecoder::new(Protocol)` → `push(&[u8]) -> Vec<StreamEvent>`，读到 EOF 用 `finish()`，应用取消用 `abort()` 拿部分结果
  - `StreamEvent`：`TextDelta` / `ReasoningDelta` / `ToolUseStart` / `ToolUseDelta` / `Usage` / `Finish` / `Error`；
    块号约定：OpenAI 兼容文字 0、第 k 个工具调用 k+1，Anthropic 用协议自带 `index`
  - `StreamOutcome`：`end`（`Complete` / `Truncated` / `Cancelled` / `Failed` / `NotEventStream`）、归一化 `stop_reason`、用量、
    `content`（Anthropic 风格 block 数组，与 `history::HistoryMessage` 同形状）、思考文字。断流 / 取消 / 出错时只留文字、丢全部工具调用
  - 纯函数：`is_stream_options_rejected(status, body)`（400/422 且提到 `stream_options` / `include_usage`）、`looks_like_html`、`StopReason::from_openai`
  - 吸收的怪癖：`\r\n` / 单独 `\r` / BOM、`data:` 后无空格、多行 `data`、事件间漏空行、tool_calls 缺 index（按 id 或位置分块）、
    index 全是 0 但 id 不同、id / 名字晚到、缺 id 补 `call_<流id>_<块号>`、arguments 是对象、`finish_reason` 为空串、末尾只带 usage 的帧、
    usage 覆盖不累加、多 choices 只读第一个、`reasoning_content` / `thinking_delta`、Anthropic 缺 `event:` 行按 `data.type` 分派、流内 error 统一为终态
  - 🔴 **多字节字符跨包不会丢字**：按完整一行再解码，任意分包结果一致（有守卫测试）
  - **`ToolUseStart` 延迟到工具名已知**（且 id 已到或参数已开始）才发；始终没等到的在 `finish()` 时补发。与 sigil 现有「块一创建就发」不同，前端一收到就能显示工具名
  - 不做：Ollama 原生 NDJSON、`<think>` 标签剥离、「正文空则提升思考」、cache 用量字段、thinking 块 `signature` 的保留
- 多语言规范：新增 `conformance/stream.json`（`decode` 用例含分包、断流、取消、流内错误，加 `is_stream_options_rejected` / `looks_like_html` / `stop_reason_from_openai`）
- 下游迁移：sigil 先改（删本地副本），prism 优先，其余下次动对话功能时迁；见 `docs/downstream.md`

### 说明
- `ImageGenParams::size` 写明是**请求值、不保证是出图的实际尺寸**：OpenAI images 兼容实现只以硅基流动的
  `image_size` 发出，火山方舟 Seedream / OpenAI 官方认的是 `size`，对它们不起作用（方舟按模型默认尺寸出图）。
  要记录图片尺寸请从返回的字节读。**有意不补 `size`**：Seedream 4.5 / 5.0 要求总像素 ≥ 2560x1440，
  补上会让 720x1280 / 1024x1024 这类请求被拒（现在按默认尺寸出图是成功的）；硅基流动收到多余的 `size` 会不会报错也没有证据。
  新增测试钉住现状，按端点分请求体的方案等真实密钥验证后再做

## [0.1.3] - 2026-09-25

**升级只需 `cargo update -p ai-profile`，不用改代码。** 外部实现者（AgileShot，C++）照规范实现时指出的三处问题。

### 修复
- **「Anthropic 官方」不填地址时，「获取模型」验证直接报缺 `base_url`**。这一档的 `base_url` 刻意留空
  （调用方据此隐藏地址框），验证却只看 `base_url`。新增 `ProviderPreset::endpoint()`：预置没写地址、
  但协议官方端点落在它的 `match_hosts` 里时，回落到官方端点；自定义端点类预置不受影响，照旧要求用户填
- **端点 2xx 却返回网页时，验证判为「成功、模型清单为空」**。地址指到网站根目录时，网站会把未知路径回成首页、
  状态码 200。新增纯函数 `client::diagnose_success`：2xx 但响应体不是 JSON → `NotFound`（带一键改用建议）

### 新增
- `TokenLimits` 增加逐字段来源 `context_window_source` / `max_output_source`（线格式 `contextWindowSource` /
  `maxOutputSource`）。用户只填了窗口、输出上限由预置补时，界面可以分别标注；
  原有的整条 `source` 语义不变，已有调用方无需改动
- 多语言规范：`preset_endpoint`、`diagnose_success` 两组用例，`preset_lookup.json` 的 `rules` 带上各协议官方端点

## [0.1.2] - 2026-09-25

**升级只需 `cargo update -p ai-profile`，不用改代码。** 行为变化只涉及下面列出的输入，正常配置结果不变。

### 修复
- **模型清洗漏掉了本库自己的生图 / 视频 / 配音模型**：`dall-e-3`、`doubao-seedream-*`、`doubao-seedance-*`、
  `wan*-t2i-*`、`*-I2V-*`、`vidu/*_img2video`、`cogvideox-*`、`MiniMax-Hailuo-*`、`fish-speech-*`，
  以及 OpenAI 的语音转写模型 `gpt-4o-transcribe` / `gpt-4o-mini-transcribe`，都会出现在「获取模型」的对话下拉里。
  新增守卫测试用预置数据双向校验：以后新增非对话预置而特征词没覆盖到，测试直接失败。
  下游影响：对话下拉变干净；`dropped_models` 变多 —— 按它排生图 / 视频 / 配音下拉的应用，这些模型会排到正确位置
- `suggest_url` 对以 `/v1beta` 结尾的地址（带不带结尾 `/`）会建议出 `…/v1beta/v1` 这种错地址，现返回 `None`
- 误填的端点后缀改按**路径段**识别：此前按字符串，`…/v1/mymessages` 会被剥成 `…/v1/my`
  （`join_api_path` / `join_chat_endpoint` / `anthropic_base_url` 共用这条规则）
- `ai.profile` 信封必须是 JSON 对象：此前 serde 默认允许按字段顺序从数组反序列化，
  `["ai.profile",1,{…}]` 也能导入，协议里没有这种写法；现返回 `invalid_json`

后四处是请外部实现者只凭公开规范写 Python 版时发现的。

### 新增
- 公开常量 `model_filter::{NON_CHAT_MARKERS, NON_CHAT_PREFIXES}`、`history::CONTEXT_OVERFLOW_PATTERNS`、
  `limits::{CONTEXT_WINDOW_FIELDS, MAX_OUTPUT_FIELDS}`：模型清洗、超长识别、限额解析用到的数据表，
  原本是私有的，公开后行为不变

### 仓库层面（不影响 crate 代码）
- **其他语言可以对照实现了**：`spec/` 发布与语言无关的预置数据 `presets.json` 和 8 组共 246 条一致性用例，
  规则用到的数据表随用例一起发布。由 `cargo xtask gen-spec` 从本库生成，守卫测试保证与代码同步。
  文档站按版本存档：<https://ai-profile.ruoyi.plus/spec/v0.1.2/>，说明见「其他语言实现」页

## [0.1.1] - 2026-09-24

### 修复
- docs.rs 按全部 feature 构建文档（`[package.metadata.docs.rs] all-features = true`）。
  0.1.0 在 docs.rs 上只有默认的 `chat`，`client` 与 `media` 整块缺失

## [0.1.0] - 2026-09-24

首个 crates.io 版本。以下为 0.1.0 之前的开发记录。

### 骨架
- 建仓：workspace + `crates/ai-profile` + `xtask`
- `endpoint` —— base_url 原样拼接，**不推断版本段**（含 4 个守卫测试）
- `model_filter` —— 拉回清单的清洗，排除法（含 4 个测试）
- `kind` —— `Kind` / `Protocol` 枚举，按 feature 切分
- `error` —— 结构化 `VerifyError`，每个变体对应一个 UI 动作
- 规划与交互原型迁入 `docs/`

### 数据与协议
- `preset` —— 19 家 chat 预置，按 `vendor_id` 聚合成服务商目录
  - 含火山方舟（豆包）/ 腾讯 TokenHub / xAI Grok，三家地址均经 `probe` 实测可达；
    model id 未经真实密钥验证，故 `verified_at` 留空
  - 火山方舟的 `vendor_id` 刻意与后续 image / video 预置共用 ——
    三种能力同一个 base_url，用户配一次密钥即可全开
- `protocol` —— `ai.profile` 解析 / 生成，统一四份既有实现
  （修掉其中一份漏 `baseUrl` 别名导致的静默不兼容）
- `client::Verifier` —— 持有可复用的 HTTP 客户端，零成本验证，
  六个错误变体各对应一个 UI 动作
  - `Verifier::from_builder` 接收调用方自备的 builder（代理 / 证书从这里进），
    超时与禁重定向由本 crate 在其后强制施加，调用方覆盖不掉
  - 自由函数 `client::verify` 仍在，走进程级共享的默认实例；**需要代理就不能用它**

### 历史裁剪（2026-09-23）
- 新增 `history` 模块（不依赖 client，移动端可用）：`HistoryMessage` trait、`trim_history`、
  `history_budget`、`estimate_tokens`、`retry_budget`、`is_context_overflow`
  - 从 sigil 的 `llm_trim.rs` 收入 —— reeve 接入时出现第二个消息结构一致的使用方
  - **修正**：首条 user 消息此前无条件补回，它本身超预算时结果永远降不下来、被动重试也救不了；
    现在先为它预留位置，且只在不超过预算一半时预留
  - 新增「窗口未知」时的被动防线：识别各家「上下文超长」报错，按估算的一半重试

### 新机型（2026-09-23）
- Claude Opus 5.5（`claude-opus-5-5`）：加入 Anthropic 官方 / Claude Code 中转两档；
  官方档默认改为它（更强且更便宜），中转档默认仍是 Opus 5（中转上新滞后）
- GPT-6 Sol / Luna（`gpt-6-sol` / `gpt-6-luna`）：加入 OpenAI 官方与 Codex 档；
  Codex 档补齐 GPT-6 三款，默认仍是 `gpt-5.6-terra`（GPT-6 仍在分批放量）
- OpenRouter 补 `anthropic/claude-opus-5.5`、`openai/gpt-6-sol`、`openai/gpt-6-luna`

### 限额分层与协议拼写（2026-09-23）
- ⚠️ `Protocol` 线格式由 `"open_ai_compatible"` 改为 `"openai_compatible"`，
  并新增 `as_str` / `parse` / `default_base_url` —— 线格式、持久化、默认端点收成一处
- `LimitSource::User` + `TokenLimits::from_user` / `with_source` / `or`（逐字段回退）
- `preset::model_limits(protocol, base_url, model)` —— 查预置静态限额
- 修：`infer_preset_key` 把带 `/v1` 的 Anthropic 官方地址误判成中转档

### 多条打包（2026-09-23）
- `parse_profiles` —— 单条与 `ai.profile.bundle` 统一返回列表（`ParsedProfiles`）；
  `parse_profile` 签名不变，遇到打包仍报 `not_ai_profile`（minor）
- 兼容智码已发出去的打包写法：`data.api_profiles` + snake_case 档案 + 顶层 `tool_id`；
  `auth_type = "oauth"` 的条目跳过并计入 `skipped`（OAuth 凭据与设备绑定）
- `ParseError::EmptyBundle` —— 打包里没有一条可导入的配置
- 修：`parse_profiles` 先认 `kind` 再要 `data`，粘了别的 JSON 时报 `not_ai_profile` 而不是 `missing_data`（reeve 测试抓到）

### 新增 6 家服务商（2026-09-23）
- MiniMax / 百度千帆 / 阶跃星辰 / 百川 / 小米 MiMo / Together，随 knowledge_base 接入搬入
  （地址与模型取自它已发布的预置表），共 25 家；`probe` 实测地址均可达，model id 未经真实密钥验证
- 没有搬的两家：腾讯混元（老地址已停止上新模型，引导走 TokenHub）、
  零一万物（`probe` 返回「Model service has been discontinued」）
- 下游升级时要补 6 家的 `providerTemplate.*` 翻译（sigil `check-preset-i18n.py`、
  reeve 守卫 `ai_profile_preset_i18n_keys_exist` 会报缺）

### 撤回聚合站预置（2026-09-24）
- 中宇AI智行（`ipsunion`）的对话 / 生图 / 视频 / 配音 4 条预置**不进 crate**（用户决定）：它是个别应用自己的合作渠道，
  不该出现在所有下游的服务商下拉里。需要它的应用（onestop、StoryLoom）在本地补这几条
- 对话预置回到 25 家；此前升级到 `844a755`～`ee1731e` 的下游若补过 `providerTemplate.ipsunion.*` 翻译，可以删掉

### 下游定制目录（2026-09-24）
- `preset::PresetCatalog`：在 crate 预置上 `remove` / `retain` / `map` / `extend`（同 key 覆盖、新条目插到同 kind 同分组末尾）后 `build`
- `ProviderPreset::new` + `with_*` 一组 `const fn`：下游不能写字面量（`non_exhaustive`），靠它写自己的静态预置表
- `ProviderPreset::default_extra`：预置定死的 extra 键值，新建配置时写进调用方 `extra`（线格式 `[[key, value], …]`）
- ⚠️ 行为变化：视频 New API 协议**只认** `extra.video_api=newapi`，不再按域名（原先 `ipsunion`）兜底；
  依赖它的存量配置由下游迁移补标记（StoryLoom v31）

### 多模态调用支持代理；服务商卡片跟随定制目录（2026-09-24）
- `media::MediaHttp::from_fn(|| builder)`：生图 / 视频 / 配音调用接入调用方的 HTTP 底座（代理 / 证书），
  超时策略仍由本 crate 在其后施加。各 provider 新增 `with_http`，统一入口新增 `from_config_with` / `synthesize_with`；
  原有 `new` / `from_config` / `synthesize` 不变
- `preset::vendors_in(list, kinds)` 与 `PresetCatalog::vendors`：按调用方的定制目录聚合服务商卡片

### 被滤掉的模型 id 也带回（2026-09-24）
- `VerifyOk::dropped_models` / `CleanedModels::dropped_models`：清洗时滤掉的非对话模型 id（端点顺序），
  `len() == dropped`（minor，两个结构都是 `non_exhaustive`）
- 起因是 onestop：一条配置同时挂对话与生图 / 配音 / 向量模型，要的是「能聊天的排前面、其余也别丢」，
  而此前只拿得到条数、拿不到 id。只做对话的调用方忽略它即可

### 多模态：生图 / 视频 / 配音（2026-09-24，随 StoryLoom 接入反向搬入）
- 预置：生图 5、视频 8、配音 4 条（含各自「自定义」档），挂 `image` / `video` / `tts` feature；
  `vendor_id` 与同 host 的对话预置共用。只开 `chat` 的下游不受影响（`presets()` 仍是静态数组）
- ⚠️ 行为变化：`infer_preset_key` 只在对话预置里反推（开了多模态后不会把对话配置认成生图档）；
  分组连续性守卫改为按 kind 判
- 调用：新增 `media` 模块（要同时开 `client` 与对应 kind），整体搬自 StoryLoom v0.9.0 的生产实现，只做机械替换：
  - `media::image`：OpenAI `/images/generations` 兼容 + 通义万相 DashScope 异步；`AnyImageProvider::from_config`
  - `media::video`：火山方舟 / 海螺 / Vidu / 智谱 / 硅基流动 / New API 六套 submit + poll；
    `VideoProtocol::detect`、`AnyVideoProvider`、`supports_last_frame`、`explain_error`
  - `media::image::ImageProtocol::detect`：只判协议、不构造 provider（onestop 据此过滤它调不通的生图预置）
  - `media::tts`：火山语音专有协议 + OpenAI `/audio/speech`；`TtsProtocol::detect`、`synthesize`、音色目录 `voice_catalog`
  - 错误类型 `MediaError`，`Display` 与 StoryLoom 原 `AppError` 逐字一致
  - **任务编排不进 crate**：轮询循环、取消、落盘、进度事件归调用方
- 依赖：`client` 新增 `base64`、`log`；`video` 带图像解码库（依赖名 `img`，New API 中转站要先压缩大首帧）

### Anthropic 协议自动补 `/v1`（2026-09-24）
- `endpoint::anthropic_base_url`：Anthropic 协议的 base 末段不是版本段就补 `/v1`；已带版本段原样用，
  末尾 `#` 表示「别替我补」。`join_chat_endpoint(base, "messages")` 与 `Verifier`（Anthropic）都走它
- 理由：Anthropic 只有 v1，整个生态（官方 SDK、Claude Code 的 `ANTHROPIC_BASE_URL`、各家 `/anthropic` 入口）
  都约定 base 填到版本段之前 —— 这是确定的协议翻译，与 OpenAI 兼容一侧「不推断」的契约不冲突
- 起因：粘贴导入 `baseURL: https://x.com:8443` 的 Anthropic 配置，对话打到 `/messages`，中转网关回
  200 + 前端网页，报「解析失败」；而它的 `/models` 不带 `/v1` 也能用，「获取模型」反而是绿的
- 404 诊断改用补过的 base，不再对已补 `/v1` 的地址建议「补 /v1」
- `tests/verify_mock.rs`：守住验证请求真实打到 `/v1/models`，以及 OpenAI 兼容一侧仍原样拼

### 发布前收尾（2026-09-24）
- 🔴 多模态 HTTP 客户端建失败时**不再静默退回 `reqwest::Client::new()`** ——
  那会连同调用方配的代理与超时一起丢掉、改走直连且不报错。现在失败原因留到发请求时以
  `MediaError::Failed` 报出；公开构造函数签名不变
- rustdoc 零警告（修掉 5 处失效的文档内链接），CI 以 `-D warnings` 守住
- 声明 `rust-version = "1.88"`，CI 新增 msrv 任务用 1.88 真编一遍
- 包内补 `LICENSE`；README 按现状重写（原文还停在「规划阶段」，且含 crates.io 上会失效的相对链接）
- `providers_md_in_sync` 在 crates.io 下载的包里（没有仓库 `docs/`）跳过，仓库内仍严格校验
- `tests/media_mock.rs`：18 条模拟服务端测试（wiremock），覆盖全部 12 个多模态 provider 的
  「提交 → 轮询 → 取结果」与错误翻译。此前 media 只有分发与解析单测，没有一条真正发过请求
  - 守住的协议契约举例：New API 轮询用 `id` 而非 `task_id`、海螺成功后多一步取下载地址、
    火山方舟时长必须拼进 text 尾缀、火山语音鉴权头是 `Bearer;token`、出图下载失败自动重试一次
  - 🔴 测试注入 `no_proxy()` 的底座：reqwest 默认读 `HTTP_PROXY` 且不为 127.0.0.1 绕开，
    开着本机代理时请求会绕一圈再回来、随机报 os error 10053

### 文档与工具
- `docs/providers.md` —— 由 `cargo xtask gen-docs` 生成，
  守卫测试 `providers_md_in_sync` 保证与代码一致
- `docs/versioning.md` —— 版本位判定表 + 两个高危改动的说明
- `cargo xtask probe` —— 探活各家端点（人工触发，不进 CI）

### 待办
- `packages/react` —— headless hook + 预制组件（等出现第二个想复用界面的前端再做）
- 各家模型 id 用真实密钥核实后填 `verified_at`

### 不做（2026-09-24 决定）
- `client::dry_run`：生图 / 配音直接调 `media` 的 `generate` / `synthesize` 就是试运行；
  对话的「真实测试」按职责边界归应用（要用应用自己的对话实现）
- 视频任务远程取消：各家取消接口大多没有或未经真实密钥验证；调用方停止轮询即可止损
