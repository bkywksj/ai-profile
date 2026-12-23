//! 对话（chat）能力的 provider 预置 —— 25 家。
//!
//! 🔴 **数组顺序即下拉呈现顺序，同组必须连续。**
//!
//! 数据来源：
//!
//! - 前 16 家来自 sigil 2026-09-22 重写并验证过的那一份（1363 个测试全绿）
//! - 火山方舟 / 腾讯 TokenHub / xAI 三家于 2026-09-22 按各家官方文档补入，**未实际调通**
//! - MiniMax / 百度千帆 / 阶跃星辰 / 百川 / 小米 MiMo / Together 六家于 2026-09-23
//!   随 knowledge_base 接入搬入：地址与模型取自它已发布的预置表，**未实际调通**，`apply_url` 未核实故留空。
//!   腾讯混元没有搬：老地址已停止上新模型，引导走 TokenHub（见那一档的 hint）。
//!   零一万物没有搬：2026-09-23 探测其端点返回「Model service has been discontinued」
//!
//! `verified_at` 只填**实际调通过**的，照文档抄来的一律留 `None` ——
//! 开源后别人提 PR 加 provider，没有这个字段就没法判断该不该信。
//! `cargo xtask probe` 能验地址可达性，但验不了 model id 对不对（那要真实密钥）。

use super::{
    ExtraField, ModelOption, ProviderPreset, ENABLE_THINKING_FALSE, GROUP_ANTHROPIC, GROUP_CHINA,
    GROUP_INTERNATIONAL, GROUP_LOCAL, THINKING_TYPE_DISABLED,
};
use crate::kind::{Kind, Protocol};

const NO_EXTRA: &[ExtraField] = &[];

/// Anthropic 模型候选（新→旧）。
///
/// 提成常量而不是在 `anthropic_official` / `claude_code` 两处各抄一份：sigil 此前就是
/// 因为抄了两份，Claude 5 系列上线后只补了一处，另一处漏了。共享一份至少让漏更新时是
/// **全漏**，而不是「有的下拉有、有的没有」。
///
/// 保留 4.x：中转站常常只带旧型号，用户也可能刻意锁版本。
///
/// Opus 5.5（2026-09-22 发布）不带静态限额：官方端点是 1M，但经中转时 Claude Code
/// 按 200k 算、要显式 `[1m]` 且网关支持才有 1M —— 同一个 id 两种窗口，
/// 这份清单又被官方档和中转档共用，填哪个都会对其中一档说错。交给端点上报或用户手填。
///
/// Sonnet 5.5（2026-09-28 发布）接替 Sonnet 5，单价不变，同样不带静态限额（理由同上）。
/// id 取自 Claude Code CLI 2.1.284 的机型目录（经 tauri-cc 核对）；`[1m]` 后缀只在中转站有区别，不进清单。
///
/// 2026-11-27 按官方模型总览页核对：加 Fable 5.2（2026-11-09 发布，$8/$40，不支持强制工具调用）与
/// Haiku 5.5（1M 窗口，$0.10/$0.50 起）；Haiku 4.5 官方已标「legacy」（200K 窗口、旧版思考），换成 5.5。
/// 静态限额照旧不填（理由同上）。
///
/// 2026-12-23 按官方模型总览页核对：加 Opus 5.6（$4/$20）与 Sonnet 5.6（$2/$10），均为 2026-12-21 起提供，
/// 与各自的 5.5 同价。两款都始终思考，不收 `thinking.type = disabled`（Opus 5.5 起就是这样）。
const CLAUDE_MODELS: &[ModelOption] = &[
    ModelOption::plain("claude-opus-5-6"),
    ModelOption::plain("claude-opus-5-5"),
    ModelOption::plain("claude-opus-5"),
    ModelOption::plain("claude-sonnet-5-6"),
    ModelOption::plain("claude-sonnet-5-5"),
    ModelOption::plain("claude-sonnet-5"),
    ModelOption::plain("claude-fable-5-2"),
    ModelOption::plain("claude-fable-5-1"),
    ModelOption::plain("claude-fable-5"),
    ModelOption::plain("claude-haiku-5-5"),
    ModelOption::plain("claude-opus-4-8"),
];

/// 🔴 默认 model 一律选「够用档」而非「最强档」。
///
/// 用户点开预置是奔着"能用"来的，不是奔着"最贵"—— 把旗舰塞进默认值，
/// 等于替他做了一个没同意的花钱决定。最强档留在 `models` 里随时可选。
pub(super) const CHAT_PRESETS: &[ProviderPreset] = &[
    // ── 组 1 · Anthropic / 协议档 ────────────────────────────────
    ProviderPreset {
        key: "anthropic_official",
        vendor_id: "anthropic",
        kind: Kind::Chat,
        group_key: GROUP_ANTHROPIC.0,
        group_label: GROUP_ANTHROPIC.1,
        label_key: "providerTemplate.anthropicOfficial.label",
        label: "Anthropic 官方",
        hint_key: Some("providerTemplate.anthropicOfficial.hint"),
        hint: Some("密钥以 sk-ant- 开头；固定走 https://api.anthropic.com"),
        // 官方档不填 base_url —— 调用方据此隐藏输入框
        base_url: None,
        // Opus 5.5 比 Opus 5 更强且更便宜（$4/$20 vs $5/$25 每百万 token），
        // 「够用档」原则下没有理由再默认旧的那个
        // 2026-12-23：换成 Opus 5.6，与 5.5 同价，官方总览页建议多数场景从它开始。
        //   ⚠️ 5.6 要求组织开 30 天数据保留，签了零保留（ZDR）又不在豁免内的组织会收到 400，这类用户手选 5.5
        model: "claude-opus-5-6",
        models: CLAUDE_MODELS,
        protocol: Protocol::Anthropic,
        match_hosts: &["api.anthropic.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://console.anthropic.com/settings/keys"),
        is_local: false,
        verified_at: None,
        // Messages API 的 ThinkingConfigDisabled（官方文档，2026-10-08 核对）
        // Opus 5.5 / 5.6、Sonnet 5.5 / 5.6、Fable 系列关不掉，传了会 400，调用方被拒时去掉重试（2026-12-23 核对）
        thinking_off: Some(THINKING_TYPE_DISABLED),
    },
    ProviderPreset {
        key: "claude_code",
        vendor_id: "claude_code",
        kind: Kind::Chat,
        group_key: GROUP_ANTHROPIC.0,
        group_label: GROUP_ANTHROPIC.1,
        label_key: "providerTemplate.claudeCode.label",
        label: "Claude Code 客户端（自定义接口地址）",
        hint_key: Some("providerTemplate.claudeCode.hint"),
        hint: Some("走 /v1/messages 端点；适合密钥限定此端点的中转 / 代理服务"),
        base_url: None,
        // 🔴 中转档默认仍是 Opus 5：中转站上新型号往往滞后，默认填一个它还不认的 id，
        //    用户建档后第一次对话就报 model not found。5.5 在下拉里随时可选。
        model: "claude-opus-5",
        models: CLAUDE_MODELS,
        protocol: Protocol::Anthropic,
        // 自定义端点档：靠 protocol 而非 host 反推
        match_hosts: &[],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: Some("2026-09-22"),
        // 协议自带的写法；DeepSeek 的 Anthropic 格式同样认它（官方文档，2026-10-08 核对）
        thinking_off: Some(THINKING_TYPE_DISABLED),
    },
    ProviderPreset {
        key: "codex",
        vendor_id: "codex",
        kind: Kind::Chat,
        group_key: GROUP_ANTHROPIC.0,
        group_label: GROUP_ANTHROPIC.1,
        label_key: "providerTemplate.codex.label",
        label: "Codex 客户端（自定义接口地址）",
        hint_key: Some("providerTemplate.codex.hint"),
        hint: Some("走 /v1/chat/completions；适合密钥限定 Codex 端点的中转服务"),
        base_url: None,
        // 默认仍是 5.6-terra：GPT-6 系列 2026-09-22 起对 Codex 账号分批放量，
        // 没轮到的账号（及其背后的中转）选了会被拒
        // 2026-11-27：Codex 文档推荐清单已是 6.x（6.2 系列 11-17 发布、仍在放量），默认照旧不追新
        // 2026-12-12：加 gpt-6.3-astra（12-11 发布，Codex CLI 0.177.3 内置目录 priority 1、
        //   minimal_client_version 0.177.0；tauri-cc 87c6ae0c 同步核对），默认不动
        // 2026-12-15：默认换成 gpt-6.3-astra（用户决定，与 Codex CLI 0.177.3 内置默认一致）。
        //   Codex 12-02 起已从模型选择器撤下 gpt-5.6-sol / gpt-5.6-terra，12-23 起旧会话自动切到
        //   gpt-6.2-sol / gpt-6.1-terra（Codex changelog），故两者移出候选；gpt-5.6-luna 未在撤下之列，保留。
        //   ⚠️ 中转站若还没上 6.3，建档后会报 model not found —— 下拉里 6.2 / 6.1 随时可选
        model: "gpt-6.3-astra",
        models: &[
            ModelOption::plain("gpt-6.3-astra"),
            ModelOption::plain("gpt-6.2-sol"),
            ModelOption::plain("gpt-6.2-astra"),
            ModelOption::plain("gpt-6.1-sol"),
            ModelOption::plain("gpt-6.1-terra"),
            ModelOption::plain("gpt-6-sol"),
            ModelOption::plain("gpt-6-astra"),
            ModelOption::plain("gpt-6-luna"),
            ModelOption::plain("gpt-5.6-luna"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &[],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    // ── 组 2 · 国内 ──────────────────────────────────────────────
    ProviderPreset {
        key: "deepseek",
        vendor_id: "deepseek",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.deepseek.label",
        label: "DeepSeek",
        hint_key: Some("providerTemplate.deepseek.hint"),
        hint: Some("deepseek-flash / v4-pro；国内直连，不需要代理"),
        base_url: Some("https://api.deepseek.com/v1"),
        // 🔴 老别名 deepseek-chat / deepseek-reasoner 官方已于 2026-07-24 下线
        //    （V4 发布时公告的三个月过渡期到期）—— 它们曾留在预置里，表现为「点开即报错」。
        // 2026-12-15 按官方模型与价格页核对：deepseek-flash 12-14 起指向 DeepSeek-V4.1-Flash-1214，
        //    id 与 1M / 384K 限额不变；旧名 deepseek-v4-flash 已下线（请求仍转到 1214），不进清单。
        model: "deepseek-flash",
        models: &[
            // 静态兜底限额：DeepSeek 的 /models 其实会报 context_window /
            // max_output_tokens（2026-09-23 实测 1048576 / 393216），这里的静态值
            // 只在对话路径（不打 /models）与端点临时不可达时兜底，故取略保守的整数。
            // V4 系官方标称 1M 上下文 / 384K 输出（2026-09-22 核对）。
            ModelOption::with_limits("deepseek-flash", 1_000_000, 384_000),
            ModelOption::with_limits("deepseek-v4-pro", 1_000_000, 384_000),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.deepseek.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://platform.deepseek.com/api_keys"),
        is_local: false,
        verified_at: Some("2026-09-17"),
        // 默认开思考；OpenAI 与 Anthropic 两种格式都是这个写法（官方文档，2026-10-08 核对）
        thinking_off: Some(THINKING_TYPE_DISABLED),
    },
    ProviderPreset {
        key: "zhipu",
        vendor_id: "zhipu",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.zhipu.label",
        label: "智谱 GLM",
        hint_key: Some("providerTemplate.zhipu.hint"),
        hint: Some("端点是 /v4 不是 /v1 —— 照抄预填地址即可"),
        // 🔴 智谱的版本段是 v4 不是 v1 —— 端点拼接一旦"好心"补 /v1 就是 404
        base_url: Some("https://open.bigmodel.cn/api/paas/v4"),
        model: "glm-5.3",
        models: &[
            // 智谱同样不在 /models 里报限额。只给查得到官方标称值的那几条；
            // 查不到的留空 —— 宁可让调用方提示用户手填，也不编一个数字。
            // 5.4 / 5.3 / 5.3-Flash 官方模型概览写明 1M 上下文 / 128K 输出（2026-12-23 核对）；
            // 5.4 是新旗舰，默认不换（够用档）
            ModelOption::with_limits("glm-5.4", 1_000_000, 128_000),
            ModelOption::with_limits("glm-5.3", 1_000_000, 128_000),
            ModelOption::with_limits("glm-5.3-flash", 1_000_000, 128_000),
            // GLM-5 官方标称约 200K 上下文（2026-09-22 核对）；输出上限未查到
            ModelOption::with_context("glm-5", 200_000),
            ModelOption::plain("glm-4.7"),
            ModelOption::plain("glm-4.6"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["open.bigmodel.cn"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://open.bigmodel.cn/usercenter/apikeys"),
        is_local: false,
        verified_at: None,
        // GLM-5.4 / 5.3 / 5.3-FLASH 强制思考关不掉，调用方被拒时去掉重试（官方文档，2026-10-08 核对）
        thinking_off: Some(THINKING_TYPE_DISABLED),
    },
    ProviderPreset {
        key: "qwen",
        vendor_id: "aliyun",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.qwen.label",
        label: "通义千问（阿里云百炼）",
        hint_key: Some("providerTemplate.qwen.hint"),
        hint: Some("默认北京地域；新加坡站把 dashscope 换成 dashscope-intl"),
        base_url: Some("https://dashscope.aliyuncs.com/compatible-mode/v1"),
        // 2026-12-23：qwen-plus / qwen-max（连同 qwen-flash、qwen-plus-latest）已进百炼下线计划，2027-03-01 停服，
        //   停服前就会停止新用户接入，故移出默认与候选。默认换成官方标「性能、速度与成本均衡」的 qwen3.7-plus。
        model: "qwen3.7-plus",
        // ⚠️ 滚动别名也会下线：qwen-turbo 与 qwen3-max 已于 2026-10-10 下线（百炼下线公告，2026-11-27 核对），
        // 替代是 qwen3.8-flash / qwen3.7-plus / qwen4-max（百炼文本模型页）。
        models: &[
            ModelOption::plain("qwen3.7-plus"),
            ModelOption::plain("qwen3.8-flash"),
            ModelOption::plain("qwen4-max"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["dashscope.aliyuncs.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://bailian.console.aliyun.com/"),
        is_local: false,
        verified_at: None,
        // 百炼 OpenAI 兼容模式；qwq-plus 等只能思考的模型关不掉（官方文档，2026-10-08 核对）
        thinking_off: Some(ENABLE_THINKING_FALSE),
    },
    ProviderPreset {
        key: "moonshot",
        vendor_id: "moonshot",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.moonshot.label",
        label: "月之暗面 Kimi",
        hint_key: Some("providerTemplate.moonshot.hint"),
        hint: Some("国内站 api.moonshot.cn；国际站把 .cn 换成 .ai"),
        // 国内站；国际站是 api.moonshot.ai
        base_url: Some("https://api.moonshot.cn/v1"),
        // legacy 的 moonshot-v1-8k/32k/128k 按上下文长度分档，已被 K 系的统一上下文
        // 取代，从建议清单里去掉 —— 真要用老模型，让用户点「获取」拉端点全量清单即可。
        // kimi-k2-0711-preview / kimi-k2-turbo-preview / moonshot-v1-* 官方模型页已标下线，
        // 请求返回 404（2026-11-27 真实密钥实测）。kimi-k3.1-pro 已用真实密钥调通。
        // K 系的采样参数被锁死（temperature 只能是 1），见 crate::sampling。
        model: "kimi-k3",
        models: &[
            ModelOption::plain("kimi-k3"),
            ModelOption::plain("kimi-k3.1-pro"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.moonshot.cn", "api.moonshot.ai"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://platform.moonshot.cn/console/api-keys"),
        is_local: false,
        verified_at: Some("2026-11-27"),
        thinking_off: None,
    },
    ProviderPreset {
        key: "siliconflow",
        vendor_id: "siliconflow",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.siliconflow.label",
        label: "硅基流动 SiliconFlow",
        hint_key: Some("providerTemplate.siliconflow.hint"),
        hint: Some("聚合平台，在架清单变动快 —— 建议点「获取」拉当天真实清单"),
        base_url: Some("https://api.siliconflow.cn/v1"),
        // ⚠️ 聚合平台的在架清单变动最快（上下架都不发公告），这里刻意只留两条保守兜底，
        //    不追新：写死一个已下架的 id 比写一个旧的更糟。这一档正是「获取」按钮的主场。
        //    2026-11-27 换代：原来的 DeepSeek-V3 / Qwen2.5-72B 过于陈旧，换成 API 参考页与更新日志里在架的两条
        //    （DeepSeek-V4.1-Flash 10-21 升到 1017 版、id 不变）。
        model: "deepseek-ai/DeepSeek-V4.1-Flash",
        models: &[
            ModelOption::plain("deepseek-ai/DeepSeek-V4.1-Flash"),
            ModelOption::plain("deepseek-ai/DeepSeek-V4-Pro"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.siliconflow.cn"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://cloud.siliconflow.cn/account/ak"),
        is_local: false,
        verified_at: Some("2026-11-27"),
        // 适用于大多数推理模型（官方文档，2026-10-08 核对）
        thinking_off: Some(ENABLE_THINKING_FALSE),
    },
    ProviderPreset {
        key: "volcengine_ark",
        // 🔴 这个 vendor_id 是本 crate「同厂商共用一个密钥」设计的最佳例证：
        //    火山方舟的 chat / image / video 走的是**同一个 base_url**
        //    （https://ark.cn-beijing.volces.com/api/v3）。后续补 image / video 预置时
        //    复用这个 vendor_id，用户配一次密钥就能三种能力全开。
        vendor_id: "volcengine",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.volcengineArk.label",
        label: "火山方舟（豆包）",
        hint_key: Some("providerTemplate.volcengineArk.hint"),
        hint: Some("模型 id 带发布日期后缀，换代就变 —— 建议点「获取」拉当天真实清单"),
        base_url: Some("https://ark.cn-beijing.volces.com/api/v3"),
        // ⚠️ 豆包的 id 形如 doubao-seed-2-1-pro-260628，日期后缀是模型版本的一部分，
        //    不是可省略的装饰。写死的这两条迟早过期，「获取」按钮才是主路径。
        //    doubao-seed-1-6-251015 已于 2026-09-21 下线，官方迁移目标是 2-0-lite-260428（长期支持版）；
        //    默认取它而不是 2-1-pro（够用档）。以上据方舟下线公告与模型列表，2026-11-27 核对。
        model: "doubao-seed-2-0-lite-260428",
        models: &[
            ModelOption::plain("doubao-seed-2-0-lite-260428"),
            // 2.2 turbo 在方舟模型列表与发布公告里（2026-12-23 核对），默认仍用长期支持版
            ModelOption::plain("doubao-seed-2-2-turbo-261215"),
            ModelOption::plain("doubao-seed-2-1-lite-260915"),
            ModelOption::plain("doubao-seed-2-1-pro-260915"),
            ModelOption::plain("doubao-seed-2-1-pro-260628"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["ark.cn-beijing.volces.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://console.volcengine.com/ark/region:ark+cn-beijing/apiKey"),
        is_local: false,
        verified_at: None,
        // thinking.type 可选 enabled / disabled / auto（官方文档，2026-10-08 核对）
        thinking_off: Some(THINKING_TYPE_DISABLED),
    },
    ProviderPreset {
        key: "tencent_tokenhub",
        vendor_id: "tencent",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.tencentTokenhub.label",
        label: "腾讯 TokenHub",
        hint_key: Some("providerTemplate.tencentTokenhub.hint"),
        // 🔴 这条 hint 是有具体用处的：老用户手里多半是 api.hunyuan.cloud.tencent.com/v1 的
        //    地址和密钥，直接填进来不会报错、但拿不到新模型。必须明说要换。
        hint: Some(
            "混元老地址 api.hunyuan.cloud.tencent.com 已停止新增模型，密钥需在 TokenHub 重新申请",
        ),
        base_url: Some("https://tokenhub.tencentmaas.com/v1"),
        // TokenHub 是**聚合平台**而不是纯混元入口：同一个密钥下既有腾讯自家的 hy3，
        // 也代理 deepseek / glm / kimi / minimax。注意同一个模型在不同平台 id 不同 ——
        // DeepSeek 自家叫 deepseek-flash，这里叫 deepseek-v4-flash，所以不能跨预置共用常量。
        //
        // 2026-11-27 按 TokenHub 价格页换代：hy3-preview 已不在价格页（Token Plan 调用自 07-24 起转到 hy3）；
        // kimi-k2.6 Kimi 官方宣布年底下线；glm-5.1、minimax-m2.7 已被同家新款取代、不在价格页。
        model: "hy3",
        models: &[
            ModelOption::plain("hy3"),
            ModelOption::plain("hy4-flash"),
            ModelOption::plain("deepseek-v4.1-flash"),
            ModelOption::plain("deepseek-v4-pro"),
            ModelOption::plain("glm-5.3-flash"),
            ModelOption::plain("kimi-k3.1-pro"),
            ModelOption::plain("minimax-m3.1-flash"),
            ModelOption::plain("mimo-v2.6-flash"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["tokenhub.tencentmaas.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://console.cloud.tencent.com/tokenhub/apikey"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "minimax",
        vendor_id: "minimax",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.minimax.label",
        label: "MiniMax（稀宇科技）",
        hint_key: Some("providerTemplate.minimax.hint"),
        hint: Some("国内站地址；海外账号的密钥在这里用不了"),
        // 官方文档（platform.minimax.cn，2026-11-27 核对）的 OpenAI 兼容地址已是 api.minimax.cn；
        // 旧的 api.minimax.chat 留在 match_hosts 里，存量配置仍能认出是这一家
        base_url: Some("https://api.minimax.cn/v1"),
        // 官方价格页只剩 M3.1-Flash（¥1/¥4）与 M3（¥2.1/¥8.4），M1 / abab 系列已不在列
        // 2026-12-12 加 MiniMax-M4（12-04 发布，id 区分大小写，见 platform.minimax.io 文本生成文档）；
        //   默认不动。1M 窗口见同一页（2026-12-23 核对，国内站价格页 ¥5/¥20）
        model: "MiniMax-M3.1-Flash",
        models: &[
            ModelOption::with_context("MiniMax-M4", 1_000_000),
            ModelOption::with_context("MiniMax-M3.1-Flash", 1_000_000),
            ModelOption::with_context("MiniMax-M3", 1_000_000),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.minimax.cn", "api.minimax.chat"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "qianfan",
        vendor_id: "baidu",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.qianfan.label",
        label: "百度千帆",
        hint_key: Some("providerTemplate.qianfan.hint"),
        hint: Some("文心系列；用千帆 v2 接口的 API Key，不是旧版 AK / SK"),
        base_url: Some("https://qianfan.baidubce.com/v2"),
        // ernie-4.5-turbo-128k 已于 2026-10-29 下线，官方指定替代 DeepSeek-V4.1-Flash
        // （千帆下线记录与模型列表，2026-11-27 核对）
        model: "deepseek-v4.1-flash",
        models: &[
            ModelOption::plain("deepseek-v4.1-flash"),
            ModelOption::plain("ernie-5.1"),
            ModelOption::plain("deepseek-v4-pro"),
            // 千帆模型列表写明 1M / 128K（2026-12-23 核对）
            ModelOption::with_limits("glm-5.4", 1_000_000, 128_000),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["qianfan.baidubce.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "stepfun",
        vendor_id: "stepfun",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.stepfun.label",
        label: "阶跃星辰",
        hint_key: Some("providerTemplate.stepfun.hint"),
        hint: Some("Step 系列；flash 档便宜快"),
        base_url: Some("https://api.stepfun.com/v1"),
        // step-1-flash / step-2-16k 已不在官方价格页，换成在列的 3.5 / 3.7 Flash（2026-11-27 核对）
        model: "step-3.5-flash",
        models: &[
            ModelOption::plain("step-3.5-flash"),
            ModelOption::with_context("step-3.7-flash", 256_000),
            // 旗舰（¥7/¥20），1M / 64K 见官方规格页（2026-12-23 核对）；step-5-preview 已被它取代，不收
            ModelOption::with_limits("step-5", 1_000_000, 64_000),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.stepfun.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "baichuan",
        vendor_id: "baichuan",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.baichuan.label",
        label: "百川智能",
        hint_key: Some("providerTemplate.baichuan.hint"),
        hint: Some("Baichuan 系列，国内直连"),
        base_url: Some("https://api.baichuan-ai.com/v1"),
        model: "Baichuan4-Turbo",
        models: &[
            ModelOption::plain("Baichuan4-Turbo"),
            ModelOption::plain("Baichuan3-Turbo-128k"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.baichuan-ai.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "mimo",
        vendor_id: "xiaomi",
        kind: Kind::Chat,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.mimo.label",
        label: "小米 MiMo",
        hint_key: Some("providerTemplate.mimo.hint"),
        hint: Some("小米自研；flash 档便宜快"),
        base_url: Some("https://api.xiaomimimo.com/v1"),
        // mimo-v2-flash / v2-pro 已于 2026-06-30 下线，v2.5 系列 10-21 下线，下线后旧名直接报错；
        // 现行 v2.6 系列 1M 窗口 / 128K 输出，id 必须小写（官方下线页与模型列表，2026-11-27 核对）
        model: "mimo-v2.6-flash",
        models: &[
            ModelOption::with_limits("mimo-v2.6-flash", 1_000_000, 128_000),
            ModelOption::with_limits("mimo-v2.6-pro", 1_000_000, 128_000),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.xiaomimimo.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    // ── 组 3 · 国际 ──────────────────────────────────────────────
    ProviderPreset {
        key: "openai_official",
        vendor_id: "openai",
        kind: Kind::Chat,
        group_key: GROUP_INTERNATIONAL.0,
        group_label: GROUP_INTERNATIONAL.1,
        label_key: "providerTemplate.openaiOfficial.label",
        label: "OpenAI 官方",
        hint_key: Some("providerTemplate.openaiOfficial.hint"),
        hint: Some("国内访问需要代理"),
        base_url: Some("https://api.openai.com/v1"),
        // 默认取 5.6-terra（日常主力）而非 gpt-6-astra（四倍价）
        model: "gpt-5.6-terra",
        // GPT-6 Sol / Luna 2026-09-22 发布：Sol $2/$10 编码主力，Luna $0.10/$0.50 轻量档
        // 2026-11-27 加 6.1 Sol / Terra（$2/$10、$1/$5）与 6.2 Sol / Astra（11-17 发布）。
        // 🔴 默认不换 6.1-terra：官方写明 6.1-terra、6.2 系列、6-astra 调工具必须走 Responses API，
        //    下游多用 Chat Completions 带 tools，默认换过去会让工具调用直接失败；纯对话手选不受影响
        // 2026-12-12 加 gpt-6.3-astra（12-11 发布，$8/$40 与 6.2 Astra 同价，官方定价页核对）
        models: &[
            ModelOption::plain("gpt-6.3-astra"),
            ModelOption::plain("gpt-6.2-sol"),
            ModelOption::plain("gpt-6.2-astra"),
            ModelOption::plain("gpt-6.1-sol"),
            ModelOption::plain("gpt-6.1-terra"),
            ModelOption::plain("gpt-6-astra"),
            ModelOption::plain("gpt-6-sol"),
            ModelOption::plain("gpt-6-luna"),
            ModelOption::plain("gpt-5.6-sol"),
            ModelOption::plain("gpt-5.6-terra"),
            ModelOption::plain("gpt-5.6-luna"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.openai.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://platform.openai.com/api-keys"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "openrouter",
        vendor_id: "openrouter",
        kind: Kind::Chat,
        group_key: GROUP_INTERNATIONAL.0,
        group_label: GROUP_INTERNATIONAL.1,
        label_key: "providerTemplate.openrouter.label",
        label: "OpenRouter",
        hint_key: Some("providerTemplate.openrouter.hint"),
        hint: Some("模型 id 形如「厂商/模型」，与各家原生 id 不同名"),
        base_url: Some("https://openrouter.ai/api/v1"),
        // OpenRouter 的 id 形如 `厂商/模型`，与各家原生 id 不同名，不能直接抄上面几档
        model: "anthropic/claude-sonnet-5",
        models: &[
            ModelOption::plain("anthropic/claude-sonnet-5"),
            // OpenRouter 的 Anthropic id 用点号：是 claude-opus-5.5 不是 claude-opus-5-5
            // sonnet-5.5 已在 OpenRouter 公开模型表里核对（2026-10-01）
            ModelOption::plain("anthropic/claude-sonnet-5.5"),
            ModelOption::plain("anthropic/claude-opus-5.5"),
            // 2026-12-23 按 /api/v1/models 补：Opus 5.6、Sonnet 5.6、GLM-5.4、Gemini Helium
            ModelOption::plain("anthropic/claude-opus-5.6"),
            ModelOption::plain("anthropic/claude-sonnet-5.6"),
            // 以下 2026-11-27 按 OpenRouter 实时模型接口 /api/v1/models 核对
            ModelOption::plain("anthropic/claude-fable-5.2"),
            ModelOption::plain("anthropic/claude-haiku-5.5"),
            // 2026-12-15 按 /api/v1/models 补：6.3 Astra、6.2 Astra、MiniMax M4、DeepSeek V4.1 Flash 1214、
            // Gemini 4 Neon / Carbon。同列的 gpt-6.2-*-pro 不在 OpenAI 官方 changelog 里，暂不收
            ModelOption::plain("openai/gpt-6.3-astra"),
            ModelOption::plain("openai/gpt-6.2-astra"),
            ModelOption::plain("openai/gpt-6.2-sol"),
            ModelOption::plain("openai/gpt-6.1-sol"),
            ModelOption::plain("openai/gpt-6.1-terra"),
            ModelOption::plain("openai/gpt-6-astra"),
            ModelOption::plain("openai/gpt-6-sol"),
            ModelOption::plain("openai/gpt-6-luna"),
            ModelOption::plain("moonshotai/kimi-k3"),
            ModelOption::plain("moonshotai/kimi-k3.1-pro"),
            ModelOption::plain("minimax/minimax-m4"),
            ModelOption::plain("deepseek/deepseek-v4.1-flash-1214"),
            ModelOption::plain("google/gemini-4-neon"),
            ModelOption::plain("google/gemini-4-carbon"),
            ModelOption::plain("google/gemini-helium"),
            ModelOption::plain("z-ai/glm-5.4"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["openrouter.ai"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://openrouter.ai/keys"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "gemini",
        vendor_id: "google",
        kind: Kind::Chat,
        group_key: GROUP_INTERNATIONAL.0,
        group_label: GROUP_INTERNATIONAL.1,
        label_key: "providerTemplate.gemini.label",
        label: "Google Gemini（OpenAI 兼容层）",
        hint_key: Some("providerTemplate.gemini.hint"),
        hint: Some("版本段 v1beta 不在末尾，照抄整串即可"),
        // 🔴 版本段 v1beta **不在末尾**（末段是 openai）。旧实现的"末段是 v<数字>才算
        //    有版本段"规则认不出它，只能靠末尾加 # 开后门 —— 而"需要转义符才能表达的
        //    规则"本身就说明规则不对，这是端点拼接改成「原样使用」的直接动因。
        base_url: Some("https://generativelanguage.googleapis.com/v1beta/openai"),
        // Pro 线目前只有 preview 档（会不打招呼地换代），故默认取 Flash
        model: "gemini-3.8-flash",
        models: &[
            ModelOption::plain("gemini-3.8-flash"),
            ModelOption::plain("gemini-3.1-pro-preview"),
            ModelOption::plain("gemini-3.5-flash-lite"),
            // Gemini 4 系列 2026-10~11 发布，hydrogen 是兼容层示例代码里用的那款（$1.50/$7.50，有免费档）。
            // 刚发布、状态页没写 stable，先只进候选
            ModelOption::plain("gemini-4-hydrogen"),
            // helium 2026-12-18 正式可用；三款都是 1M 输入，未公布停用日期（官方模型页与弃用页，2026-12-23 核对）
            ModelOption::with_context("gemini-helium", 1_000_000),
            ModelOption::with_context("gemini-4-neon", 1_000_000),
            ModelOption::with_context("gemini-4-carbon", 1_000_000),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["generativelanguage.googleapis.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://aistudio.google.com/apikey"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "groq",
        vendor_id: "groq",
        kind: Kind::Chat,
        group_key: GROUP_INTERNATIONAL.0,
        group_label: GROUP_INTERNATIONAL.1,
        label_key: "providerTemplate.groq.label",
        label: "Groq",
        hint_key: Some("providerTemplate.groq.hint"),
        hint: Some("推理速度快；国内访问通常需要代理"),
        base_url: Some("https://api.groq.com/openai/v1"),
        // llama-3.3-70b-versatile / llama-3.1-8b-instant 2026-08-16 对免费与开发者档下线，
        // 官方指定替代分别是 gpt-oss-120b / gpt-oss-20b（console.groq.com/docs/deprecations，2026-11-27 核对）
        model: "openai/gpt-oss-120b",
        models: &[
            ModelOption::with_limits("openai/gpt-oss-120b", 131_072, 65_536),
            ModelOption::plain("openai/gpt-oss-20b"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.groq.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://console.groq.com/keys"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "xai",
        vendor_id: "xai",
        kind: Kind::Chat,
        group_key: GROUP_INTERNATIONAL.0,
        group_label: GROUP_INTERNATIONAL.1,
        label_key: "providerTemplate.xai.label",
        label: "xAI Grok",
        hint_key: Some("providerTemplate.xai.hint"),
        // 🔴 值得写进 hint：xAI 曾提供 Anthropic 协议兼容层，已于 2026-08-01 完全废弃。
        //    照着老教程按 Anthropic 协议配会失败，且失败信息不会提这件事。
        hint: Some("只支持 OpenAI 协议 —— Anthropic 兼容层已于 2026-08-01 下线"),
        base_url: Some("https://api.x.ai/v1"),
        // ⚠️ id 里的是**点号**不是连字符：grok-4.7，不是 grok-4-7。
        //    这一家的命名与其它家相反，抄错了表现为「模型不存在」。
        model: "grok-4.5",
        models: &[
            ModelOption::plain("grok-4.7"),
            ModelOption::plain("grok-4.6"),
            ModelOption::plain("grok-4.5"),
            // 便宜的够用档：1M 窗口，$1.25/$2.50（docs.x.ai，2026-11-27 核对）
            ModelOption::plain("grok-4.3"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.x.ai"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://console.x.ai/"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "together",
        vendor_id: "together",
        kind: Kind::Chat,
        group_key: GROUP_INTERNATIONAL.0,
        group_label: GROUP_INTERNATIONAL.1,
        label_key: "providerTemplate.together.label",
        label: "Together AI",
        hint_key: Some("providerTemplate.together.hint"),
        hint: Some("开源模型托管；国内访问通常需要代理"),
        base_url: Some("https://api.together.xyz/v1"),
        // Llama-3.3-70B-Instruct-Turbo 2026-10-22 已从 serverless 移除，官方弃用页多次把
        // GLM-5.3-Flash 列为替代（docs.together.ai/docs/deprecations，2026-11-27 核对）
        model: "zai-org/GLM-5.3-Flash",
        models: &[ModelOption::plain("zai-org/GLM-5.3-Flash")],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.together.xyz"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    // ── 组 4 · 本地 / 自建 ───────────────────────────────────────
    ProviderPreset {
        key: "ollama",
        vendor_id: "ollama",
        kind: Kind::Chat,
        group_key: GROUP_LOCAL.0,
        group_label: GROUP_LOCAL.1,
        label_key: "providerTemplate.ollama.label",
        label: "Ollama（本地）",
        hint_key: Some("providerTemplate.ollama.hint"),
        hint: Some("需先本机跑起 ollama serve；默认端口 11434，通常不需要密钥"),
        // Ollama 自 v0.1.24 起原生支持 OpenAI 兼容端点，不需要为它单开原生协议分支
        base_url: Some("http://localhost:11434/v1"),
        model: "qwen3:8b",
        models: &[
            ModelOption::plain("qwen3:8b"),
            ModelOption::plain("llama3.1:8b"),
            ModelOption::plain("deepseek-r1:7b"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["localhost:11434", "127.0.0.1:11434"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: true,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "lmstudio",
        vendor_id: "lmstudio",
        kind: Kind::Chat,
        group_key: GROUP_LOCAL.0,
        group_label: GROUP_LOCAL.1,
        label_key: "providerTemplate.lmstudio.label",
        label: "LM Studio（本地）",
        hint_key: Some("providerTemplate.lmstudio.hint"),
        hint: Some("在 LM Studio 里开启本地服务器；模型名取决于你加载了哪个"),
        base_url: Some("http://localhost:1234/v1"),
        // 本地服务的 model id 取决于用户加载了哪个模型，给不出有意义的默认值
        model: "",
        models: &[],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["localhost:1234", "127.0.0.1:1234"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: true,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "vllm",
        vendor_id: "vllm",
        kind: Kind::Chat,
        group_key: GROUP_LOCAL.0,
        group_label: GROUP_LOCAL.1,
        label_key: "providerTemplate.vllm.label",
        label: "vLLM / 自建推理服务",
        hint_key: Some("providerTemplate.vllm.hint"),
        hint: Some("任何暴露 OpenAI 兼容端点的自建服务都可用这档"),
        base_url: Some("http://localhost:8000/v1"),
        model: "",
        models: &[],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["localhost:8000", "127.0.0.1:8000"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: true,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: super::CUSTOM_PRESET_KEY,
        vendor_id: "custom",
        kind: Kind::Chat,
        group_key: GROUP_LOCAL.0,
        group_label: GROUP_LOCAL.1,
        label_key: "providerTemplate.openaiCompatibleCustom.label",
        label: "其它 OpenAI 兼容（自定义接口地址）",
        hint_key: Some("providerTemplate.openaiCompatibleCustom.hint"),
        hint: Some("上面都不匹配时用这档，自己填接口地址与模型名"),
        base_url: None,
        model: "",
        models: &[],
        protocol: Protocol::OpenAiCompatible,
        // 兜底档：反推不到任何 host 时落到这里
        match_hosts: &[],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
];
