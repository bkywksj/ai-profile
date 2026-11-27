//! 生图（image）能力的 provider 预置。
//!
//! 数据来源：StoryLoom 2026-09-24 已发布的预置（生产在用），外加 onestop 的 OpenAI 生图一档。
//! 协议实现见 [`crate::media::image`]：通义万相走 DashScope 异步任务，其余走 OpenAI
//! `/images/generations` 同步接口（火山方舟 Seedream、硅基流动、聚合站都兼容）。
//!
//! 🔴 同组必须连续（按 kind 分别判）；`vendor_id` 与同 host 的 chat 预置共用 ——
//! 用户配一次密钥，对话和生图一起可用。

use super::{
    ExtraField, ModelOption, ProviderPreset, GROUP_CHINA, GROUP_INTERNATIONAL, GROUP_LOCAL,
};
use crate::kind::{Kind, Protocol};

const NO_EXTRA: &[ExtraField] = &[];

pub(super) const IMAGE_PRESETS: &[ProviderPreset] = &[
    // ── 国内 ─────────────────────────────────────────────────────
    ProviderPreset {
        key: "seedream_image",
        // 火山方舟：chat / image / video 同一个 base_url、同一个密钥
        vendor_id: "volcengine",
        kind: Kind::Image,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.seedreamImage.label",
        label: "即梦 Seedream（火山方舟）",
        hint_key: Some("providerTemplate.seedreamImage.hint"),
        // 两家下游的实测经验并存：StoryLoom 用 4.0 多图融合；onestop 遇到过 4.0 报
        // 「does not support this api」，换 t2i 模型解决 —— 与账号开通的模型有关
        hint: Some("中文 / 人像质量最好；模型 ID 须与控制台「开通」后给的完全一致（带日期后缀）。报「does not support this api」多半是账号没开通该模型"),
        base_url: Some("https://ark.cn-beijing.volces.com/api/v3"),
        // 2026-11-27 按方舟下线公告换代：4-0-250828 于 11-24 停服、3-0-t2i-250415 于 05-11 停服，均不自动迁移。
        // 默认取 5.0 Flash（¥0.12/张，比 4.0 新且便宜）；5.x 不支持组图、只出 1K/1.5K/2K，
        // 要多参考图融合 / 4K 的选续期版 4-0-260415（同一个 /images/generations 接口）
        model: "doubao-seedream-5-0-flash-260915",
        models: &[
            ModelOption::plain("doubao-seedream-5-0-flash-260915"),
            ModelOption::plain("doubao-seedream-5-5-261028"),
            ModelOption::plain("doubao-seedream-5-0-pro-260628"),
            ModelOption::plain("doubao-seedream-4-0-260415"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["ark.cn-beijing.volces.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://console.volcengine.com/ark/region:ark+cn-beijing/apiKey"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "wan_image",
        vendor_id: "aliyun",
        kind: Kind::Image,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.wanImage.label",
        label: "通义万相（阿里百炼）",
        hint_key: Some("providerTemplate.wanImage.hint"),
        hint: Some("异步任务（提交 → 轮询 → 下载）；地址是原生 api/v1，不是对话用的 compatible-mode"),
        // 🔴 与通义千问对话档同 host 不同路径：DashScope 原生接口在 /api/v1
        base_url: Some("https://dashscope.aliyuncs.com/api/v1"),
        model: "wan2.2-t2i-flash",
        models: &[
            ModelOption::plain("wan2.2-t2i-flash"),
            ModelOption::plain("wan2.2-t2i-plus"),
            ModelOption::plain("wanx2.1-t2i-turbo"),
            ModelOption::plain("wanx2.1-t2i-plus"),
            // 同一个 text2image 异步接口（百炼 API 参考，2026-11-27 核对）；wan2.6 / 2.7 是另一套接口，不收
            ModelOption::plain("wan2.5-t2i-preview"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["dashscope.aliyuncs.com"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://bailian.console.aliyun.com/?tab=model#/api-key"),
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
    ProviderPreset {
        key: "siliconflow_image",
        vendor_id: "siliconflow",
        kind: Kind::Image,
        group_key: GROUP_CHINA.0,
        group_label: GROUP_CHINA.1,
        label_key: "providerTemplate.siliconflowImage.label",
        label: "硅基流动 生图",
        hint_key: Some("providerTemplate.siliconflowImage.hint"),
        hint: Some("Kolors 国风 / 人像（免费）；结果图链接 1 小时失效，调用方应立即下载"),
        base_url: Some("https://api.siliconflow.cn/v1"),
        model: "Kwai-Kolors/Kolors",
        // FLUX.1-dev / schnell 已于 2025-03-06 下线；换成在架的 Z-Image-Turbo（¥0.10）与 Qwen-Image（¥0.30）
        // （硅基更新日志与价格页，2026-11-27 核对）
        models: &[
            ModelOption::plain("Kwai-Kolors/Kolors"),
            ModelOption::plain("Tongyi-MAI/Z-Image-Turbo"),
            ModelOption::plain("Qwen/Qwen-Image"),
        ],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &["api.siliconflow.cn"],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: Some("https://cloud.siliconflow.cn/account/ak"),
        is_local: false,
        verified_at: Some("2026-11-27"),
        thinking_off: None,
    },
    // ── 国际 ─────────────────────────────────────────────────────
    ProviderPreset {
        key: "openai_image",
        vendor_id: "openai",
        kind: Kind::Image,
        group_key: GROUP_INTERNATIONAL.0,
        group_label: GROUP_INTERNATIONAL.1,
        label_key: "providerTemplate.openaiImage.label",
        label: "OpenAI 生图",
        hint_key: Some("providerTemplate.openaiImage.hint"),
        hint: Some("国内访问需要代理"),
        base_url: Some("https://api.openai.com/v1"),
        // dall-e-3 于 2026-05-12、gpt-image-1 于 2026-10-23 停服；gpt-image-1.5 / 1-mini / 2 也已进弃用名单，
        // 不收。2.6 两款同一个 /images/generations 接口、同价，Flare 是小而快的那款（OpenAI 弃用页，2026-11-27 核对）
        model: "gpt-image-2.6-flare",
        models: &[
            ModelOption::plain("gpt-image-2.6-flare"),
            ModelOption::plain("gpt-image-2.6-sunburst"),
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
    // ── 自定义 ───────────────────────────────────────────────────
    ProviderPreset {
        key: "custom_image",
        vendor_id: "custom_image",
        kind: Kind::Image,
        group_key: GROUP_LOCAL.0,
        group_label: GROUP_LOCAL.1,
        label_key: "providerTemplate.customImage.label",
        label: "自定义生图端点",
        hint_key: Some("providerTemplate.customImage.hint"),
        hint: Some("OpenAI /images/generations 兼容的任意端点"),
        base_url: None,
        model: "",
        models: &[],
        protocol: Protocol::OpenAiCompatible,
        match_hosts: &[],
        extra_fields: NO_EXTRA,
        default_extra: &[],
        apply_url: None,
        is_local: false,
        verified_at: None,
        thinking_off: None,
    },
];
