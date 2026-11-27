//! 采样参数约束 —— 有的模型只接受固定的 temperature / top_p，传别的值直接 400。
//!
//! # 为什么在 crate 里
//!
//! 来自 story_loom 的用户反馈（2026-11-27）：选 Kimi 的 `kimi-k3`，「测试连接」一律 400。
//! 应用发的是 `temperature: 0`，Moonshot 回 `invalid temperature: only 1 is allowed for this model`。
//! 这类约束**随模型变**（同一家的老模型不限、新模型锁死），正是「会随服务商变化」的那类知识 ——
//! 每个下游各写一份必然漏改。
//!
//! # 两道防线
//!
//! | 场景 | 做法 |
//! |---|---|
//! | 模型在表里 | 发送前按 [`fixed_sampling`] 改成它唯一接受的值（[`temperature_for`] 是只管 temperature 的捷径） |
//! | 表里没有 | 照常发；被拒（[`is_sampling_rejected`]）后**去掉全部采样参数重发一次** |
//!
//! 第二道不能省：表只收真实请求核对过的模型，新模型上线总会先于本表更新。
//! 去掉采样参数 = 用服务端默认值，对所有模型都合法。
//!
//! # 🔴 用 `f64`，别在请求体里放 `f32`
//!
//! `0.95_f32` 转成 JSON 数字时先变成 `f64`，写出来是 `0.949999988079071` ——
//! 服务端按「只接受 0.95」精确比较，照样 400。本模块的值一律 `f64`；
//! 下游的温度字段若是 `f32`，`1.0` / `0.0` 这类能精确表示的值没事，`0.95` 这类必须先转 `f64` 再写进请求体。
//!
//! # 只管 OpenAI 兼容协议
//!
//! Moonshot 的 Anthropic 兼容地址（`/anthropic`）带 `temperature: 0` 照样 200（2026-11-27 实测），
//! 约束只在 OpenAI 兼容的 `/chat/completions` 上生效。Anthropic 协议的下游可以不调本模块；
//! 调了也无害（发的就是模型唯一接受的值）。

use serde::Serialize;

/// 一个模型唯一接受的采样参数。`None` = 这一项不受限，按调用方的意思发。
///
/// 线格式（camelCase）：`{"temperature":1.0,"topP":0.95,"presencePenalty":0.0,"frequencyPenalty":0.0}`，
/// 不受限的项为 `null`。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FixedSampling {
    /// 唯一接受的 `temperature`
    pub temperature: Option<f64>,
    /// 唯一接受的 `top_p`
    pub top_p: Option<f64>,
    /// 唯一接受的 `presence_penalty`
    pub presence_penalty: Option<f64>,
    /// 唯一接受的 `frequency_penalty`
    pub frequency_penalty: Option<f64>,
}

/// Moonshot K 系（K2.5 起）：四个采样参数全部锁死。
///
/// 2026-11-27 用真实密钥（国内站 `api.moonshot.cn`）实测：
/// - `kimi-k3` / `kimi-k3.1-pro`：四个参数逐个核对，传唯一值 200、传别的值 400
/// - `kimi-k2.5`：temperature / presence_penalty / frequency_penalty 拒收非固定值
/// - `kimi-k2.6`：temperature 拒收非固定值
///
/// 报错原文 `invalid temperature: only 1 is allowed for this model`、`invalid top_p: only 0.95 …`、
/// `invalid presence_penalty: only 0 …`、`invalid frequency_penalty: only 0 …`。
/// 账号没开通的模型也先校验参数、后报 404，所以没开通 k2.5 / k2.6 也能核对到参数约束；
/// 两者没逐项核对的参数按同系列推定（发的是官方推荐值，即便推定错了也不会被拒）。
const MOONSHOT_K_SERIES: FixedSampling = FixedSampling {
    temperature: Some(1.0),
    top_p: Some(0.95),
    presence_penalty: Some(0.0),
    frequency_penalty: Some(0.0),
};

/// 已核对的「模型 id 前缀 → 固定采样参数」表。
///
/// 匹配规则（[`fixed_sampling`]）：取模型 id 最后一个 `/` 之后的部分、ASCII 小写，按前缀匹配，先中先得。
/// 取最后一段是为了聚合站的写法也能命中（OpenRouter `moonshotai/kimi-k3`、硅基 `Pro/moonshotai/Kimi-K2.5`）——
/// 聚合站未必转发这项校验，但发模型唯一接受的值本来就是官方推荐值，不会出错。
///
/// 🔴 **只收真实请求核对过的**。`kimi-k2-thinking` 官方推荐 temperature 1.0，但没核对过会不会拒收，不收；
/// 表外的模型靠 [`is_sampling_rejected`] 兜底。
///
/// 公开是为了让多语言规范直接导出这张表（`spec/conformance/sampling.json` 的 `rules`）。
pub const FIXED_SAMPLING_MODELS: &[(&str, FixedSampling)] = &[
    ("kimi-k3", MOONSHOT_K_SERIES),
    ("kimi-k2.5", MOONSHOT_K_SERIES),
    ("kimi-k2.6", MOONSHOT_K_SERIES),
];

/// 被拒报错里认作「采样参数问题」的参数名（ASCII 小写子串匹配）。
///
/// 公开是为了让多语言规范直接导出（`spec/conformance/sampling.json` 的 `rules`）。
pub const SAMPLING_PARAMS: &[&str] = &[
    "temperature",
    "top_p",
    "presence_penalty",
    "frequency_penalty",
];

/// 这个模型的采样参数是不是被锁死了；锁死了就返回它唯一接受的值。
///
/// 匹配规则见 [`FIXED_SAMPLING_MODELS`]。空串、纯空白返回 `None`。
pub fn fixed_sampling(model: &str) -> Option<FixedSampling> {
    let id = model.trim();
    let last = id.rsplit('/').next().unwrap_or(id).to_ascii_lowercase();
    if last.is_empty() {
        return None;
    }
    FIXED_SAMPLING_MODELS
        .iter()
        .find(|(prefix, _)| last.starts_with(prefix))
        .map(|(_, s)| *s)
}

/// 发给这个模型的 `temperature` 应该是多少。
///
/// - 调用方本来就不发（`requested == None`）→ 仍然不发：服务端默认值总是合法的
/// - 模型锁死了 temperature → 换成它唯一接受的值
/// - 否则原样返回
///
/// 只发 temperature 的下游（多数应用只调这一个参数）用它就够了；还发 `top_p` 等的，用 [`fixed_sampling`] 逐项处理。
pub fn temperature_for(model: &str, requested: Option<f64>) -> Option<f64> {
    let requested = requested?;
    Some(
        fixed_sampling(model)
            .and_then(|s| s.temperature)
            .unwrap_or(requested),
    )
}

/// 这个错误是不是「采样参数不被接受」—— 是的话去掉全部采样参数重发一次能解决。
///
/// 规则：状态码是 400 或 422，响应体（ASCII 小写）提到 [`SAMPLING_PARAMS`] 任一参数名，
/// 且**不是**上下文超长（[`crate::history::is_context_overflow`]）。
///
/// 覆盖的真实报错：Moonshot `invalid temperature: only 1 is allowed for this model`；
/// OpenAI 推理模型 `Unsupported value: 'temperature' does not support 0.2 with this model. Only the default (1) value is supported.`。
/// 宁可多判：误判的代价只是多发一次不带采样参数的请求，漏判则是用户换什么设置都 400。
pub fn is_sampling_rejected(status: u16, body: &str) -> bool {
    if !matches!(status, 400 | 422) {
        return false;
    }
    if crate::history::is_context_overflow(status, body) {
        return false;
    }
    let b = body.to_ascii_lowercase();
    SAMPLING_PARAMS.iter().any(|p| b.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moonshot_k_series_are_fixed() {
        for m in [
            "kimi-k3",
            "kimi-k3.1-pro",
            "kimi-k2.5",
            "kimi-k2.6",
            "KIMI-K3",
            "  kimi-k3  ",
            // 聚合站写法：取最后一段
            "moonshotai/kimi-k3",
            "Pro/moonshotai/Kimi-K2.5",
        ] {
            assert_eq!(fixed_sampling(m), Some(MOONSHOT_K_SERIES), "{m}");
        }
    }

    #[test]
    fn unlisted_models_are_free() {
        for m in [
            "kimi-k2-0711-preview",
            "kimi-k2-turbo-preview",
            "kimi-k2-thinking",
            "moonshot-v1-8k",
            "deepseek-flash",
            "gpt-5.6-terra",
            // 前缀只匹配最后一段的开头，不在中间找
            "my-kimi-k3",
            "",
            "   ",
            "moonshotai/",
        ] {
            assert_eq!(fixed_sampling(m), None, "{m:?}");
        }
    }

    #[test]
    fn temperature_for_overrides_only_when_sent() {
        assert_eq!(temperature_for("kimi-k3", Some(0.0)), Some(1.0));
        assert_eq!(temperature_for("kimi-k3", Some(0.7)), Some(1.0));
        assert_eq!(temperature_for("kimi-k3", None), None);
        assert_eq!(temperature_for("deepseek-flash", Some(0.7)), Some(0.7));
        assert_eq!(temperature_for("deepseek-flash", None), None);
    }

    /// 🔴 0.95 必须原样写进 JSON。用 f32 会变成 0.949999988079071，服务端照样拒收。
    #[test]
    fn values_serialize_exactly() {
        let v = serde_json::to_string(&MOONSHOT_K_SERIES).unwrap();
        assert_eq!(
            v,
            r#"{"temperature":1.0,"topP":0.95,"presencePenalty":0.0,"frequencyPenalty":0.0}"#
        );
    }

    #[test]
    fn rejection_shapes() {
        let yes: [(u16, &str); 5] = [
            (
                400,
                r#"{"error":{"message":"invalid temperature: only 1 is allowed for this model","type":"invalid_request_error"}}"#,
            ),
            (
                400,
                r#"{"error":{"message":"invalid top_p: only 0.95 is allowed for this model","type":"invalid_request_error"}}"#,
            ),
            (
                400,
                r#"{"error":{"message":"invalid presence_penalty: only 0 is allowed for this model"}}"#,
            ),
            (
                400,
                r#"{"error":{"message":"Unsupported value: 'temperature' does not support 0.2 with this model. Only the default (1) value is supported.","type":"invalid_request_error","param":"temperature","code":"unsupported_value"}}"#,
            ),
            // 构造的形状：422 同样检查，大小写不敏感
            (422, r#"{"detail":"Temperature must be 1 for this model"}"#),
        ];
        for (s, b) in yes {
            assert!(is_sampling_rejected(s, b), "{s} {b}");
        }
        let no: [(u16, &str); 4] = [
            // 状态码不对
            (401, r#"{"error":{"message":"invalid temperature"}}"#),
            (500, "temperature"),
            // 没提采样参数
            (400, r#"{"error":{"message":"model not found"}}"#),
            // 上下文超长优先：那要裁历史，去掉 temperature 没用
            (
                400,
                r#"{"error":{"message":"maximum context length is 8192 tokens (temperature=0.7)"}}"#,
            ),
        ];
        for (s, b) in no {
            assert!(!is_sampling_rejected(s, b), "{s} {b}");
        }
    }
}
