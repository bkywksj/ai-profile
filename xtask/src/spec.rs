//! `spec/` 的生成器：与语言无关的预置数据 + 一致性测试用例。
//!
//! # 为什么要有
//!
//! 本库的价值大半与语言无关：预置数据是一份 JSON，地址拼接 / 错误判定 / 模型清洗 / ai.profile 解析
//! 是一组规则。别的语言要接，不该重抄一份数据、凭文字去猜规则 —— 那正是本库当初要消灭的
//! 「同一套逻辑写 N 遍、各自漂移」。
//!
//! 所以这里把两样东西导出成 JSON：
//! - `spec/presets.json`：全部预置与服务商目录，与 crate 同源
//! - `spec/conformance/*.json`：一组「输入 → 期望输出」用例，期望值由 Rust 参考实现**现场算出**。
//!   别的语言的实现跑通全部用例，就等于与 Rust 版行为一致
//!
//! 守卫测试 `spec_files_in_sync` 比对已提交的文件与本生成器输出，不一致 CI 直接红 ——
//! 用例永远与代码同步，不会变成又一份会过时的文档。

use std::collections::BTreeMap;

use ai_profile::client::{
    check_required_fields, diagnose, diagnose_success, parse_model_ids, parse_model_limits,
    suggest_url,
};
use ai_profile::endpoint::{
    anthropic_base_url, ends_with_version_segment, join_api_path, join_chat_endpoint,
};
use ai_profile::history::is_context_overflow;
use ai_profile::model_filter::{clean_fetched_models, is_chat_model_id};
use ai_profile::preset::{
    infer_preset_key, infer_preset_key_for, model_limits, preset_by_key, presets,
    thinking_off_params, vendors_all,
};
use ai_profile::sampling::{fixed_sampling, is_sampling_rejected, temperature_for};
use ai_profile::stream::{
    is_stream_options_rejected, looks_like_html, StopReason, StreamDecoder, StreamEvent,
};
use ai_profile::{parse_profiles, to_profile, Kind, Protocol, TokenLimits};
use serde_json::{json, Value};

/// 用例格式版本。**只在格式本身变了**（字段改名 / 结构调整）时加 1；加用例、改期望值都不算。
pub const SPEC_VERSION: u32 = 1;

fn header(title: &str, what: &str) -> Value {
    json!({
        "specVersion": SPEC_VERSION,
        "crateVersion": env!("CARGO_PKG_VERSION"),
        "title": title,
        "description": what,
        "generatedBy": "cargo xtask gen-spec（期望值由 Rust 参考实现算出，请勿手改）",
    })
}

fn with_cases(mut head: Value, cases: Vec<Value>) -> Value {
    head["cases"] = Value::Array(cases);
    head
}

/// 附上规则用到的数据表。
///
/// 🔴 只给用例不给表，其他语言的实现只能对着用例凑特征词 —— 第一次外部试写（Python）就是这样：
/// 用例全过，但凑出来的词表把 `FLUX.1-dev` 判成了对话模型。表直接取自 crate 的公开常量，不另抄一份。
fn with_rules(mut v: Value, rules: Value) -> Value {
    v["rules"] = rules;
    v
}

// ── 预置数据 ─────────────────────────────────────────────────────

fn presets_json() -> Value {
    let mut v = header(
        "ai-profile 预置数据",
        "全部服务商预置（对话 / 生图 / 视频 / 配音）与按厂商聚合的目录。字段含义见 https://ai-profile.ruoyi.plus/api/preset",
    );
    v["presets"] = serde_json::to_value(presets()).expect("预置可序列化");
    v["vendors"] = serde_json::to_value(vendors_all()).expect("目录可序列化");
    v
}

// ── 端点拼接 ─────────────────────────────────────────────────────

fn endpoint_json() -> Value {
    let api_bases = [
        "https://api.deepseek.com/v1",
        "https://api.deepseek.com/v1/",
        "  https://api.deepseek.com/v1  ",
        "https://api.deepseek.com",
        "https://open.bigmodel.cn/api/paas/v4",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        "https://generativelanguage.googleapis.com/v1beta/openai#",
        "https://proxy.example.com/v1/chat/completions",
        "https://proxy.example.com/v1/messages",
        // 只剥 chat/completions 与 messages 两种；其它端点名原样当 base
        "https://proxy.example.com/v1/completions",
        "https://proxy.example.com/v1/responses",
        // 先去末尾 #、再去末尾 /、再剥后缀
        "https://proxy.example.com/v1/chat/completions/#",
    ];
    let chat_bases = [
        "https://api.deepseek.com/v1",
        "https://api.deepseek.com",
        "https://relay.example.com/v1/chat/completions",
        "https://api.anthropic.com",
        "https://api.anthropic.com/v1",
        "https://cc.example.top:8443",
        "https://api.deepseek.com/anthropic",
        "https://proxy.example.com/v1/messages",
        "https://odd.gateway.com/raw#",
        // 末尾 # 同时带着误填的端点：照样剥后缀，只是不补 /v1
        "https://odd.gateway.com/raw/messages#",
        // 版本段判定区分大小写：大写 V1 不算
        "https://relay.example.com/V1",
        // 后缀按路径段匹配：mymessages 不是误填的 /messages（曾经的 bug：会被剥成 …/v1/my）
        "https://relay.example.com/v1/mymessages",
        "",
    ];
    let mut cases = Vec::new();
    for base in api_bases {
        for path in ["models", "chat/completions", "embeddings"] {
            cases.push(json!({
                "fn": "join_api_path",
                "input": { "base": base, "path": path },
                "expected": join_api_path(base, path),
            }));
        }
    }
    for base in chat_bases {
        for path in ["chat/completions", "messages"] {
            cases.push(json!({
                "fn": "join_chat_endpoint",
                "input": { "base": base, "path": path },
                "expected": join_chat_endpoint(base, path),
            }));
        }
    }
    for base in chat_bases {
        cases.push(json!({
            "fn": "anthropic_base_url",
            "input": { "base": base },
            "expected": anthropic_base_url(base),
        }));
    }
    // 版本段判定：只认「v + 纯数字」，主机名以 v4 开头的不算
    for base in [
        "https://api.deepseek.com/v1",
        "https://api.deepseek.com/v1/",
        "https://open.bigmodel.cn/api/paas/v4",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        "https://x.com/v1beta",
        "https://api.deepseek.com",
        "https://v4.example.com",
        // 只看最后一个 / 之后的那段，不区分它是主机名还是路径
        "https://v4",
        "https://x.com/v1//",
        "https://x.com/V1",
        "https://x.com/v",
        "",
    ] {
        cases.push(json!({
            "fn": "ends_with_version_segment",
            "input": { "base": base },
            "expected": ends_with_version_segment(base),
        }));
    }
    with_cases(
        header(
            "端点拼接",
            "下文「剥端点后缀」指：若字符串以 /chat/completions 或 /messages 结尾（按路径段匹配，前面必须是 /；\
             区分大小写；按此顺序、只剥一次），去掉该后缀及其前面所有 /。\
             join_api_path(base, path)：去两端空白 → 去末尾所有 # → 去末尾所有 / → 剥端点后缀 → 拼上 \"/\" + path。\
             base 为空时结果是 \"/\" + path —— 空地址不在本函数职责内，调用方应先校验。\
             anthropic_base_url(base)：去两端空白，记下末尾是否有 # → 去末尾所有 # → 去末尾所有 / → 剥端点后缀，得到 b；\
             原来末尾有 #、或 b 为空、或 ends_with_version_segment(b) → 返回 b；否则返回 b + \"/v1\"。\
             join_chat_endpoint(base, path)：去两端空白、去末尾所有 #、去末尾所有 / 后，若以 \"/\" + path 结尾 → 原样返回\
             （只有粘进来的端点与请求的 path 一致时才原样用）；否则 path 为 messages → join_api_path(anthropic_base_url(base), path)；\
             其余 → join_api_path(base, path)。\
             ends_with_version_segment(base)：去两端空白、去末尾所有 / 后，取最后一个 / 之后的部分（不区分它是主机名还是路径，\
             所以 https://v4 也算），它是否为小写 v 后跟至少一位 ASCII 数字；v1beta、V1、单独的 v 都不算。",
        ),
        cases,
    )
}

// ── 模型清单清洗 ─────────────────────────────────────────────────

fn model_filter_json() -> Value {
    let ids = [
        "deepseek-flash",
        "gpt-4o",
        "gpt-6-sol",
        "claude-opus-5",
        "qwen-plus",
        "glm-4.6",
        "Qwen/Qwen3-VL-32B-Instruct",
        "Qwen3-Omni-30B-A3B-Instruct",
        "Qwen3-Omni-30B-A3B-Captioner",
        "Qwen/Qwen-Image-Edit-2509",
        "BAAI/bge-large-zh-v1.5",
        "bge-m3",
        "BAAI/bge-reranker-v2-m3",
        "text-embedding-3-large",
        "FunAudioLLM/CosyVoice2-0.5B",
        "Kwai-Kolors/Kolors",
        // 外部试写时凑出的词表恰好漏了它 —— 特征词见 rules.nonChatMarkers 的 flux
        "black-forest-labs/FLUX.1-dev",
        "whisper-1",
        "gpt-4o-transcribe",
        "tts-1",
        // 生图 / 视频 / 配音（来自本库非对话预置）
        "dall-e-3",
        "doubao-seedream-4-0-250828",
        "doubao-seedance-1-0-pro-250528",
        "wan2.2-t2i-flash",
        "Wan-AI/Wan2.2-I2V-A14B",
        "vidu/viduq3-pro_img2video",
        "cogvideox-3",
        "MiniMax-Hailuo-02",
        "fishaudio/fish-speech-1.5",
        // 名字相近但能对话，不能误伤
        "doubao-seed-1-6-250615",
        "gpt-4o-audio-preview",
        "omni-moderation-latest",
        "Llama-Guard-4-12B",
        "LoRA/Qwen/Qwen2.5-7B-Instruct",
        // 大小写不敏感
        "BGE-M3",
        "",
        "   ",
    ];
    let mut cases: Vec<Value> = ids
        .iter()
        .map(|id| {
            json!({
                "fn": "is_chat_model_id",
                "input": { "id": id },
                "expected": is_chat_model_id(id),
            })
        })
        .collect();
    let lists: [&[&str]; 3] = [
        &[
            "deepseek-flash",
            "BAAI/bge-large-zh-v1.5",
            "Qwen/Qwen3-VL-32B-Instruct",
            "FunAudioLLM/CosyVoice2-0.5B",
            "Kwai-Kolors/Kolors",
        ],
        // 去重 + 去空白
        &[" gpt-4o ", "gpt-4o", "gpt-4o"],
        // 全被滤光：宁可原样摆出，也不给空下拉
        &["bge-m3", "text-embedding-3-large"],
    ];
    for ids in lists {
        let c = clean_fetched_models(ids.iter().copied());
        cases.push(json!({
            "fn": "clean_fetched_models",
            "input": { "ids": ids },
            "expected": { "models": c.models, "dropped": c.dropped, "droppedModels": c.dropped_models },
        }));
    }
    with_rules(
        with_cases(
            header(
                "模型清单清洗",
                "is_chat_model_id：id 去两端空白、ASCII 小写后，为空 → false；以 rules.nonChatPrefixes 任一开头 → false；\
                 包含 rules.nonChatMarkers 任一子串 → false；其余一律 true（排除法，未知名称放行）。\
                 clean_fetched_models：逐个去两端空白、丢空串、按首次出现去重（保持顺序），再按上面的规则分成 models 与 droppedModels；\
                 models 为空（全被滤光）时改为返回去重后的原始清单，dropped 为 0、droppedModels 为空。",
            ),
            cases,
        ),
        json!({
            "nonChatMarkers": ai_profile::model_filter::NON_CHAT_MARKERS,
            "nonChatPrefixes": ai_profile::model_filter::NON_CHAT_PREFIXES,
        }),
    )
}

// ── /models 响应解析 ─────────────────────────────────────────────

fn models_response_json() -> Value {
    let bodies = [
        (
            "OpenAI 规范",
            r#"{"object":"list","data":[{"id":"gpt-4o","object":"model","owned_by":"openai"},{"id":"gpt-4o-mini","object":"model"}]}"#,
        ),
        ("裸数组（字符串）", r#"["gpt-4o","deepseek-flash"]"#),
        ("裸数组（对象）", r#"[{"id":"a"},{"id":"b"}]"#),
        (
            "DeepSeek 报限额",
            r#"{"data":[{"id":"deepseek-flash","context_window":1048576,"max_output_tokens":393216}]}"#,
        ),
        (
            "OpenRouter 取当前服务商",
            r#"{"data":[{"id":"anthropic/claude-opus-5","context_length":1000000,"top_provider":{"context_length":200000,"max_completion_tokens":32000}}]}"#,
        ),
        (
            "数字写成字符串",
            r#"{"data":[{"id":"m","context_length":"65536"}]}"#,
        ),
        (
            "字符串两端空白去掉；带小数点的字符串不认",
            r#"{"data":[{"id":"a","context_length":" 65536 "},{"id":"b","context_length":"65536.0"}]}"#,
        ),
        (
            "0 视为没有；负数不认；浮点取整",
            r#"{"data":[{"id":"a","context_length":0,"max_tokens":4096},{"id":"b","context_length":-1},{"id":"c","context_length":131072.9}]}"#,
        ),
        (
            "top_provider 只报了窗口：输出上限回落到顶层",
            r#"{"data":[{"id":"m","context_length":1000000,"max_completion_tokens":8192,"top_provider":{"context_length":200000}}]}"#,
        ),
        (
            "同一层多个字段：按表的顺序取第一个有效的",
            r#"{"data":[{"id":"m","max_input_tokens":100,"context_window":200,"max_tokens":10,"max_output_tokens":20}]}"#,
        ),
        ("不是 JSON", "<!doctype html><html></html>"),
    ];
    let cases = bodies
        .iter()
        .map(|(name, body)| {
            json!({
                "fn": "parse_models_response",
                "name": name,
                "input": { "body": body },
                "expected": {
                    "ids": parse_model_ids(body),
                    "limits": parse_model_limits(body)
                        .into_iter()
                        .map(|(id, l)| json!({ "id": id, "limits": l }))
                        .collect::<Vec<_>>(),
                },
            })
        })
        .collect();
    with_rules(
        with_cases(
            header(
                "/models 响应解析",
                "parse_models_response 是两个函数的合并：ids = parse_model_ids，limits = parse_model_limits。\
                 ids：{data:[…]} 或裸数组都接受，元素是对象取 id、是字符串取本身。\
                 limits：每条模型的上下文窗口按 rules.contextWindowFields、输出上限按 rules.maxOutputFields 取值 —— \
                 先按表的顺序查 top_provider 对象里的字段，都没有再按同样顺序查顶层；两个值各自独立。\
                 有效值：正整数；非负浮点取整；字符串去两端空白后按整数解析（带小数点的不认）；0、负数、超出 u32 视为没有。\
                 两个值都没有的模型不收录。用例里每项写成 {id, limits}；注意 verify 成功结果里的 modelLimits 线格式是 [id, limits] 二元数组。",
            ),
            cases,
        ),
        json!({
            "contextWindowFields": ai_profile::limits::CONTEXT_WINDOW_FIELDS,
            "maxOutputFields": ai_profile::limits::MAX_OUTPUT_FIELDS,
            "nestedFirst": "top_provider",
        }),
    )
}

// ── 验证错误判定 ─────────────────────────────────────────────────

fn diagnose_json() -> Value {
    let long_message = format!(r#"{{"error":{{"message":"{}"}}}}"#, "很长的报错".repeat(80));
    let inputs: [(u16, &str, &str, &str); 14] = [
        (
            401,
            r#"{"error":{"message":"invalid key"}}"#,
            "https://api.deepseek.com/v1/models",
            "https://api.deepseek.com/v1",
        ),
        (
            403,
            "{}",
            "https://api.deepseek.com/v1/models",
            "https://api.deepseek.com/v1",
        ),
        (
            404,
            "{}",
            "https://api.deepseek.com/models",
            "https://api.deepseek.com",
        ),
        (
            404,
            "{}",
            "https://api.deepseek.com/v1/models",
            "https://api.deepseek.com/v1",
        ),
        (
            404,
            "{}",
            "https://x.com/v1beta/openai/models",
            "https://x.com/v1beta/openai",
        ),
        (400, r#"{"message":"bad request"}"#, "u", "b"),
        (429, "Too Many Requests", "u", "b"),
        (500, "{}", "u", "b"),
        (502, "<html>Bad Gateway</html>", "u", "b"),
        // error 直接是字符串的写法
        (400, r#"{"error":"model not supported"}"#, "u", "b"),
        // error.message 优先于顶层 message；两端空白去掉
        (
            400,
            r#"{"error":{"message":"  from error  "},"message":"from top"}"#,
            "u",
            "b",
        ),
        // 只有空白的 message 等于没有 → 退回 HTTP 状态码
        (400, r#"{"message":"   "}"#, "u", "b"),
        // 响应体顶层是数组（Gemini 兼容层就这样包）：取不到 → HTTP 状态码
        (400, r#"[{"error":{"message":"bad"}}]"#, "u", "b"),
        // 超过 300 个字符（按字符数，不按字节）截断
        (400, &long_message, "u", "b"),
    ];
    let mut cases: Vec<Value> = inputs
        .iter()
        .map(|(status, body, url, base)| {
            json!({
                "fn": "diagnose",
                "input": { "status": status, "body": body, "requestedUrl": url, "baseUrl": base },
                "expected": serde_json::to_value(diagnose(*status, body, url, base)).expect("可序列化"),
            })
        })
        .collect();
    for base in [
        "https://api.deepseek.com",
        "https://api.deepseek.com/",
        "https://api.deepseek.com/v1",
        "https://open.bigmodel.cn/api/paas/v4",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        // 路径里只认字面的 /v1beta/ 与 /v1/；其它非版本路径照样建议补 /v1
        "https://x.com/api",
        "https://x.com/v2beta/openai",
        // 版本段恰好是最后一段（曾经的 bug：会建议出 …/v1beta/v1）
        "https://x.com/v1beta",
        "https://x.com/v1beta/",
        "https://x.com/v1/extra",
        "",
    ] {
        cases.push(json!({
            "fn": "suggest_url",
            "input": { "baseUrl": base },
            "expected": suggest_url(base),
        }));
    }
    // 2xx 的二次判定：状态码说成功，但响应体不是接口返回的东西（多半是地址指到了网站根目录）
    for (body, url, base) in [
        (
            "<!doctype html><html><body>Welcome</body></html>",
            "https://relay.example.com/models",
            "https://relay.example.com",
        ),
        (
            "<html>login</html>",
            "https://relay.example.com/v1/models",
            "https://relay.example.com/v1",
        ),
        (
            "",
            "https://relay.example.com/models",
            "https://relay.example.com",
        ),
        (r#"{"data":[]}"#, "u", "b"),
        (r#"["gpt-4o"]"#, "u", "b"),
        (r#"{"object":"list","data":[{"id":"m"}]}"#, "u", "b"),
    ] {
        cases.push(json!({
            "fn": "diagnose_success",
            "input": { "body": body, "requestedUrl": url, "baseUrl": base },
            "expected": diagnose_success(body, url, base),
        }));
    }
    // 发请求前的必填字段检查：结果只取决于预置数据，其他语言用 presets.json 就能复现
    type ExtraCase<'a> = (Option<&'a str>, &'a [(&'a str, &'a str)]);
    let extras: [ExtraCase; 6] = [
        (Some("volc_tts"), &[("appid", "123"), ("cluster", "")]),
        (Some("volc_tts"), &[("cluster", "volcano_tts")]),
        // 只有空白等于没填
        (Some("volc_tts"), &[("appid", "   ")]),
        (Some("deepseek"), &[]),
        // 未知预置 / 自定义服务商：没有可查的必填项，放行
        (None, &[]),
        (Some("no_such_preset"), &[]),
    ];
    for (preset_key, extra) in extras {
        let expected = match check_required_fields(preset_key, extra) {
            Ok(()) => json!({ "ok": null }),
            Err(e) => json!({ "error": e }),
        };
        cases.push(json!({
            "fn": "check_required_fields",
            "input": {
                "presetKey": preset_key,
                "extra": extra.iter().map(|(k, v)| json!({ "key": k, "value": v })).collect::<Vec<_>>(),
            },
            "expected": expected,
        }));
    }
    with_cases(
        header(
            "验证错误判定",
            "diagnose：HTTP 状态 + 响应体 → 结构化错误（code 判别字段）。401/403 → auth_failed；\
             404 → not_found（requested_url 原样，suggested_url = suggest_url(baseUrl)）；其余 → malformed。\
             detail：响应体是 JSON **对象**时依次取 error.message、error（本身是字符串时）、顶层 message（都须是字符串），\
             去两端空白后非空即用，再取前 300 个字符（按字符数，截断后不再去空白）；\
             响应体不是 JSON、顶层是数组、或都取不到 → 「HTTP <状态码>」。响应体的其余内容不进 detail。\
             suggest_url：去两端空白、去末尾所有 / 后记为 t。t 为空 → null；ends_with_version_segment(t) → null；\
             t + \"/\" 包含 /v1beta/ 或 /v1/ → null；否则返回 t + \"/v1\"。\
             diagnose_success：状态码 2xx 之后的二次判定。响应体是合法 JSON（任何类型，含空清单）→ null（真的成功）；\
             否则（网页、空串等）→ not_found（requested_url 原样，suggested_url = suggest_url(baseUrl)）——\
             多半是地址指到了网站根目录，网站把未知路径都回成首页、状态码 200。\
             check_required_fields：按 presetKey 在 presets.json 里找预置（找不到、或为 null → 放行，返回 ok）；\
             按 extraFields 的顺序，对 required 为 true 的每一项，取 extra 里**第一条**同 key 的条目，其值去空白后须非空，\
             否则返回这一项的 missing_extra_field（只报第一个缺的）。defaultExtra 不算已填。extra 在用例里写成 [{key, value}]。\
             返回值为空的 Result 在用例里写成 {\"ok\": null}。unreachable 由网络层产生，不在本文件范围。",
        ),
        cases,
    )
}

// ── ai.profile 解析 / 生成 ───────────────────────────────────────

fn ai_profile_json() -> Value {
    let inputs: [(&str, &str); 32] = [
        (
            "规范单条",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"DeepSeek","provider":"openai","baseURL":"https://api.deepseek.com/v1","apiKey":"sk-1","model":"deepseek-flash"}}"#,
        ),
        (
            "字段别名 baseUrl",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseUrl":"https://a/v1","apiKey":"k","model":"m"}}"#,
        ),
        (
            "字段别名 base_url / api_key",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","base_url":"https://a/v1","api_key":"k","model":"m"}}"#,
        ),
        (
            "没给 model：用兜底值",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a/v1","apiKey":"sk-1"}}"#,
        ),
        (
            "Anthropic 只填主机名",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"中转","provider":"anthropic","baseURL":"https://relay.example.com","apiKey":"sk-x","model":"claude-opus-5"}}"#,
        ),
        (
            "model 名推断 Anthropic",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","provider":"custom","baseURL":"https://a","apiKey":"k","model":"claude-sonnet-5"}}"#,
        ),
        (
            "规范打包",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{"profiles":[{"name":"a","provider":"deepseek","baseURL":"https://api.deepseek.com/v1","apiKey":"k1","model":"deepseek-flash"},{"name":"b","provider":"anthropic","baseUrl":"https://api.anthropic.com/v1","apiKey":"k2","model":"claude-opus-5"}]}}"#,
        ),
        (
            "打包：OAuth 条目跳过",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{"api_profiles":[{"name":"登录","auth_type":"oauth","model":"gpt-6"},{"name":"DeepSeek","provider":"deepseek","api_key":"sk-ds","base_url":"https://api.deepseek.com/v1","model":"deepseek-flash","auth_type":"api_key"}]}}"#,
        ),
        (
            "打包：全是 OAuth",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{"api_profiles":[{"name":"x","auth_type":"oauth"}]}}"#,
        ),
        (
            "更高版本",
            r#"{"kind":"ai.profile","v":99,"data":{"model":"m"}}"#,
        ),
        ("不是 ai.profile", r#"{"hello":"world"}"#),
        ("空内容", ""),
        ("只有空白", "  \n\t "),
        ("不是 JSON", "kind: ai.profile"),
        ("JSON 但不是对象", "[1, 2]"),
        // 检查顺序：空 → JSON → 版本 → kind → data
        ("版本先于 kind 检查", r#"{"kind":"something.else","v":99}"#),
        ("data 不是对象", r#"{"kind":"ai.profile","v":1,"data":"x"}"#),
        (
            "model 为空串：等同没给",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a/v1","apiKey":"k","model":""}}"#,
        ),
        (
            "字段两端空白",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"  x  ","baseURL":"  https://a/v1  ","apiKey":"  k  ","model":"  m  "}}"#,
        ),
        (
            "打包缺 profiles 字段",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{}}"#,
        ),
        // 以下是外部试写第二轮提出的「文档允许多种读法」，用 Rust 的真实结果钉死
        (
            "信封写成数组（按字段顺序）",
            r#"["ai.profile",1,{"name":"x","baseURL":"https://a/v1","apiKey":"k","model":"m"}]"#,
        ),
        ("v 写成字符串", r#"{"kind":"ai.profile","v":"1","data":{}}"#),
        (
            "v 缺失：按当前版本处理",
            r#"{"kind":"ai.profile","data":{"name":"x","baseURL":"https://a/v1","apiKey":"k","model":"m"}}"#,
        ),
        (
            "同一字段的别名同时出现",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a/v1","base_url":"https://b/v1","apiKey":"k","model":"m"}}"#,
        ),
        (
            "打包里 profiles 与 api_profiles 同时出现",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{"profiles":[{"name":"a","baseURL":"https://a/v1","apiKey":"k","model":"m"}],"api_profiles":[{"name":"b","baseURL":"https://b/v1","apiKey":"k","model":"m"}]}}"#,
        ),
        (
            "单条带 auth_type: oauth（跳过规则只对打包生效）",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a/v1","apiKey":"k","model":"m","auth_type":"oauth"}}"#,
        ),
        (
            "字段类型不对（name 是数字）",
            r#"{"kind":"ai.profile","v":1,"data":{"name":123,"baseURL":"https://a/v1"}}"#,
        ),
        (
            "hints 里的 tool_id 别名",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a","apiKey":"k","model":"m","hints":{"tool_id":"claude-code"}}}"#,
        ),
        (
            "打包的 profiles 不是数组",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{"profiles":"x"}}"#,
        ),
        (
            "打包的 data 不是对象",
            r#"{"kind":"ai.profile.bundle","v":1,"data":"x"}"#,
        ),
        (
            "打包里某一条字段类型不对：整个打包失败",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{"profiles":[{"name":"a","baseURL":"https://a/v1","apiKey":"k","model":"m"},{"name":123}]}}"#,
        ),
        (
            "打包里有不是对象的条目",
            r#"{"kind":"ai.profile.bundle","v":1,"data":{"profiles":[1,{"name":"a","baseURL":"https://a/v1","apiKey":"k","model":"m"}]}}"#,
        ),
    ];
    let mut cases: Vec<Value> = inputs
        .iter()
        .map(|(name, text)| {
            let expected = match parse_profiles(text, "deepseek-flash") {
                Ok(r) => json!({ "ok": r }),
                Err(e) => json!({ "error": e }),
            };
            let mut case = json!({
                "fn": "parse_profiles",
                "name": name,
                "input": { "text": text, "defaultModel": "deepseek-flash" },
                "expected": expected,
            });
            // invalid_json 的 detail 是 Rust JSON 库的报错原文，其他语言不可能逐字复现 —— 标明比较时跳过
            if case["expected"]["error"]["code"] == "invalid_json" {
                case["ignore"] = json!(["error.detail"]);
            }
            case
        })
        .collect();
    // 协议推断看的是来源里**原始的** model，不是兜底后的 —— 兜底值是 claude-* 也不能据此判成 Anthropic
    for (name, text, default_model) in [
        (
            "推断协议只看原始 model，不看兜底值",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a/v1","apiKey":"k"}}"#,
            "claude-opus-5",
        ),
        (
            "toolId 提示也参与推断",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a","apiKey":"k","model":"m","hints":{"toolId":"claude-code"}}}"#,
            "deepseek-flash",
        ),
        (
            "地址路径里有 anthropic 段：参与推断",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","provider":"deepseek","baseURL":"https://api.deepseek.com/anthropic","apiKey":"k","model":"deepseek-flash"}}"#,
            "deepseek-flash",
        ),
        (
            "地址末段是 messages：参与推断",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a/v1/messages","apiKey":"k","model":"m"}}"#,
            "deepseek-flash",
        ),
        (
            "anthropic 只在主机名里：不算",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://anthropic-relay.example.com/v1","apiKey":"k","model":"m"}}"#,
            "deepseek-flash",
        ),
        (
            "末段是 completions：已写明 OpenAI 协议",
            r#"{"kind":"ai.profile","v":1,"data":{"name":"x","baseURL":"https://a/anthropic/v1/chat/completions","apiKey":"k","model":"m"}}"#,
            "deepseek-flash",
        ),
    ] {
        cases.push(json!({
            "fn": "parse_profiles",
            "name": name,
            "input": { "text": text, "defaultModel": default_model },
            "expected": { "ok": parse_profiles(text, default_model).expect("合法输入") },
        }));
    }
    for (protocol, base, model) in [
        (
            Protocol::OpenAiCompatible,
            "https://api.deepseek.com/v1",
            "some-model",
        ),
        (
            Protocol::Anthropic,
            "https://api.anthropic.com/v1",
            "some-model",
        ),
        // model 为空时照样输出空串字段，不省略
        (
            Protocol::OpenAiCompatible,
            "https://api.deepseek.com/v1",
            "",
        ),
    ] {
        let text = to_profile("示例", protocol, base, "sk-示例", model);
        cases.push(json!({
            "fn": "to_profile",
            "input": { "name": "示例", "protocol": protocol, "baseUrl": base, "apiKey": "sk-示例", "model": model },
            // 比对解析后的 JSON 值，不比对字符串（键序、缩进各语言可以不同）
            "expected": serde_json::from_str::<Value>(&text).expect("生成的是合法 JSON"),
        }));
    }
    with_cases(
        header(
            "ai.profile 解析与生成",
            "parse_profiles 检查顺序：① 去两端空白后为空 → empty；② 不是合法 JSON、或顶层不是对象（数组也不行）→ invalid_json；\
             ③ 信封字段类型不对 → invalid_json：kind 须为字符串（缺失当空串）、v 须为非负整数（缺失当 1；写成字符串 \"1\" 也不行）；\
             ④ v 大于 1 → unsupported_version（先于 kind 检查）；\
             ⑤ kind 既不是 ai.profile 也不是 ai.profile.bundle → not_ai_profile（found 为读到的 kind，缺失为空串）；\
             ⑥ data 缺失 → missing_data；单条的 data 不是对象 → missing_data，打包的 data 不是对象 → invalid_json。\
             invalid_json 的 detail 是自由文本，用例里标了 ignore。\
             单条：data 的字段 name、provider、model 与下列别名都须是字符串（缺失当空串），类型不对 → invalid_json：\
             baseURL / baseUrl / base_url、apiKey / api_key、toolId / tool_id、authType / auth_type；hints 为对象，其中 toolId / tool_id。\
             🔴 同一字段的多个别名同时出现（如 baseURL 与 base_url）→ invalid_json，不做优先级选择。\
             各字段去两端空白；model 去空白后为空 → 用 defaultModel（去空白）并标 modelFallback: true。\
             协议推断（看原始 model，不看兜底值；「小写」均指 ASCII 小写）：provider 小写后含 anthropic 或 claude → anthropic；\
             否则 model 小写后以 claude- 开头 → anthropic；否则 toolId（hints.toolId 非空时用它，否则用顶层 toolId）小写后含 claude 或 anthropic → anthropic；\
             否则看 baseURL 的路径（小写；去掉 scheme:// 与主机名，截到第一个 ? 或 #，按 / 分段、忽略空段）：末段是 messages → anthropic；\
             末段不是 completions 且有一段恰好等于 anthropic → anthropic；\
             其余 → openai_compatible。rawProvider 为去空白的原始 provider。单条信封里的 authType 不起作用（跳过规则只对打包生效）。\
             打包：data 里取 profiles（或别名 api_profiles；两者同时出现 → invalid_json；缺失当空数组；不是数组 → invalid_json）。\
             逐条：不是对象的条目静默丢弃、不计数；是对象但字段类型不对 → **整个打包** invalid_json；\
             authType 为 oauth（不区分大小写）的跳过并计入 skipped；其余按单条规则解析。\
             一条都没剩 → empty_bundle（skipped 为跳过数）。\
             to_profile：输入原样写入（不去空白），只产出规范写法 {kind: ai.profile, v: 1, data: {name, provider, baseURL, apiKey, model}}；\
             provider 为 anthropic（Anthropic 协议）或 openai（其余）；model 为空也照样输出空串字段。\
             格式规范见 https://ai-profile.ruoyi.plus/api/protocol",
        ),
        cases,
    )
}

// ── 限额取值 ─────────────────────────────────────────────────────

fn limits_json() -> Value {
    let layer = |src: &str, cw: Option<u32>, mo: Option<u32>| match src {
        "user" => TokenLimits::from_user(cw, mo),
        "endpoint" => TokenLimits::from_endpoint(cw, mo),
        _ => TokenLimits::from_preset(cw, mo),
    };
    type Layer = (&'static str, Option<u32>, Option<u32>);
    let combos: [&[Layer]; 5] = [
        &[
            ("user", Some(64_000), None),
            ("endpoint", Some(128_000), Some(8_192)),
            ("preset", Some(1_000_000), Some(384_000)),
        ],
        &[
            ("endpoint", Some(128_000), None),
            ("preset", Some(1_000_000), Some(384_000)),
        ],
        &[("user", None, Some(4_096)), ("preset", Some(200_000), None)],
        &[("preset", Some(1_000_000), Some(384_000))],
        &[("user", None, None), ("endpoint", None, None)],
    ];
    let cases = combos
        .iter()
        .map(|layers| {
            let merged = layers
                .iter()
                .map(|(s, cw, mo)| layer(s, *cw, *mo))
                .reduce(|hi, lo| hi.or(lo))
                .expect("非空");
            json!({
                "fn": "merge_limits",
                "input": {
                    "layers": layers.iter().map(|(s, cw, mo)| json!({ "source": s, "contextWindow": cw, "maxOutput": mo })).collect::<Vec<_>>()
                },
                "expected": merged,
            })
        })
        .collect();
    with_cases(
        header(
            "限额逐字段取值",
            "layers 按优先级从高到低（user > endpoint > preset），从左往右两两合并 merge(merge(l0, l1), l2)。\
             merge(hi, lo)：hi 两个字段都为空时整条换成 lo（连 source 一起，空的用户设置不能冒充来源）；\
             否则逐字段取 hi 的值、为空才用 lo 的，source 保留 hi 的。\
             逐字段来源：每一层的 contextWindowSource / maxOutputSource = 该字段有值时为该层的 source、否则 null；\
             合并时值与它的来源一起取（hi 有值取 hi 的值和来源，否则取 lo 的）。界面按逐字段来源分别标注，\
             例如「窗口：用户填的」「输出上限：预估」。\
             推论：所有层都为空时，结果是最后一层（两个 null + 最后一层的 source）—— 调用方看两个值都是 null 即视为「未知」，不看 source。",
        ),
        cases,
    )
}

// ── 从已存配置反推预置 ───────────────────────────────────────────

fn preset_lookup_json() -> Value {
    let inputs: [(Protocol, Option<&str>); 13] = [
        (Protocol::Anthropic, None),
        (Protocol::Anthropic, Some("https://api.anthropic.com")),
        // 官方地址带不带 /v1 都是官方档
        (Protocol::Anthropic, Some("https://api.anthropic.com/v1")),
        (Protocol::Anthropic, Some("https://relay.example.com")),
        (Protocol::OpenAiCompatible, None),
        (
            Protocol::OpenAiCompatible,
            Some("https://api.deepseek.com/v1"),
        ),
        // 存量配置常是不带版本段的旧写法：按主机名匹配，不按全串
        (Protocol::OpenAiCompatible, Some("https://api.deepseek.com")),
        // 大小写不敏感
        (
            Protocol::OpenAiCompatible,
            Some("HTTPS://API.DEEPSEEK.COM/v1"),
        ),
        (
            Protocol::OpenAiCompatible,
            Some("https://open.bigmodel.cn/api/paas/v4"),
        ),
        (
            Protocol::OpenAiCompatible,
            Some("https://unknown.example.com/v1"),
        ),
        // matchHosts 可以带端口（本地服务），同样是子串匹配
        (
            Protocol::OpenAiCompatible,
            Some("http://localhost:11434/v1"),
        ),
        // OpenAI 兼容协议只在「OpenAI 兼容的对话预置」里找：填了 Anthropic 官方地址也认不出
        (
            Protocol::OpenAiCompatible,
            Some("https://api.anthropic.com/v1"),
        ),
        (Protocol::OpenAiCompatible, Some("   ")),
    ];
    let mut cases: Vec<Value> = inputs
        .iter()
        .map(|(protocol, base)| {
            json!({
                "fn": "infer_preset_key",
                "input": { "protocol": protocol, "baseUrl": base },
                "expected": infer_preset_key(*protocol, *base),
            })
        })
        .collect();
    // 按能力反推。这三个 host 同时是对话、生图、视频（配音）预置的 host：先按能力过滤再认，不能串档
    let oa = Protocol::OpenAiCompatible;
    let kind_inputs: [(Kind, Protocol, Option<&str>); 13] = [
        // 对话：与 infer_preset_key 完全相同
        (Kind::Chat, Protocol::Anthropic, None),
        (
            Kind::Chat,
            oa,
            Some("https://dashscope.aliyuncs.com/compatible-mode/v1"),
        ),
        (
            Kind::Image,
            oa,
            Some("https://dashscope.aliyuncs.com/api/v1"),
        ),
        (
            Kind::Video,
            oa,
            Some("https://dashscope.aliyuncs.com/api/v1"),
        ),
        (Kind::Image, oa, Some("https://api.siliconflow.cn/v1")),
        (Kind::Video, oa, Some("https://api.siliconflow.cn/v1")),
        (Kind::Tts, oa, Some("https://api.siliconflow.cn/v1")),
        // 大小写不敏感
        (
            Kind::Image,
            oa,
            Some("HTTPS://ARK.CN-BEIJING.VOLCES.COM/api/v3"),
        ),
        (
            Kind::Video,
            oa,
            Some("https://ark.cn-beijing.volces.com/api/v3"),
        ),
        // 非对话能力不看协议：传 anthropic 也照样按 host 认
        (
            Kind::Image,
            Protocol::Anthropic,
            Some("https://api.openai.com/v1"),
        ),
        // 认不出 / 空地址 → 该能力自己的自定义档，不是对话的兜底档
        (Kind::Image, oa, Some("https://unknown.example.com/v1")),
        (Kind::Video, oa, None),
        (Kind::Tts, oa, Some("   ")),
    ];
    for (kind, protocol, base) in kind_inputs {
        cases.push(json!({
            "fn": "infer_preset_key_for",
            "input": { "kind": kind, "protocol": protocol, "baseUrl": base },
            "expected": infer_preset_key_for(kind, protocol, base),
        }));
    }
    let limits_inputs: [(Protocol, Option<&str>, &str); 6] = [
        (
            Protocol::OpenAiCompatible,
            Some("https://api.deepseek.com/v1"),
            "deepseek-flash",
        ),
        // model 两端空白要去掉
        (
            Protocol::OpenAiCompatible,
            Some("https://api.deepseek.com"),
            "  deepseek-flash ",
        ),
        // 预置里有这家、但没有这个模型：不猜
        (
            Protocol::OpenAiCompatible,
            Some("https://api.deepseek.com/v1"),
            "not-a-real-model",
        ),
        // 自定义端点：没有预置可查
        (
            Protocol::OpenAiCompatible,
            Some("https://unknown.example.com/v1"),
            "deepseek-flash",
        ),
        (Protocol::OpenAiCompatible, None, "whatever"),
        // 找到了模型，但预置没登记限额（两个值都空）→ null，不返回全空的限额对象
        (Protocol::Anthropic, None, "claude-opus-5-5"),
    ];
    for (protocol, base, model) in limits_inputs {
        cases.push(json!({
            "fn": "model_limits",
            "input": { "protocol": protocol, "baseUrl": base, "model": model },
            "expected": model_limits(protocol, base, model),
        }));
    }
    // 关思考参数：按平台认（写法各家不同），认不出就是 null —— 发错了 OpenAI 官方直接 400
    let thinking_inputs: [(Protocol, Option<&str>); 11] = [
        (Protocol::OpenAiCompatible, Some("https://api.deepseek.com")),
        (
            Protocol::OpenAiCompatible,
            Some("https://open.bigmodel.cn/api/paas/v4"),
        ),
        (
            Protocol::OpenAiCompatible,
            Some("https://dashscope.aliyuncs.com/compatible-mode/v1"),
        ),
        // 不带版本段的旧写法同样按 host 认
        (
            Protocol::OpenAiCompatible,
            Some("https://api.siliconflow.cn"),
        ),
        (
            Protocol::OpenAiCompatible,
            Some("HTTPS://ARK.CN-BEIJING.VOLCES.COM/api/v3"),
        ),
        (Protocol::Anthropic, None),
        // Anthropic 协议的中转（含 DeepSeek 的 Anthropic 格式）：协议自带的写法
        (
            Protocol::Anthropic,
            Some("https://api.deepseek.com/anthropic"),
        ),
        // 协议决定写法、不看 host：百炼的 Anthropic 兼容地址不用百炼 OpenAI 兼容模式的 enable_thinking
        (
            Protocol::Anthropic,
            Some("https://dashscope.aliyuncs.com/apps/anthropic"),
        ),
        (
            Protocol::OpenAiCompatible,
            Some("https://api.openai.com/v1"),
        ),
        (
            Protocol::OpenAiCompatible,
            Some("https://unknown.example.com/v1"),
        ),
        (Protocol::OpenAiCompatible, None),
    ];
    for (protocol, base) in thinking_inputs {
        cases.push(json!({
            "fn": "thinking_off_params",
            "input": { "protocol": protocol, "baseUrl": base },
            "expected": thinking_off_params(protocol, base),
        }));
    }
    // 用户没填地址时预置实际该请求的端点：官方档（地址留空、界面隐藏地址框）回落到协议官方端点
    for key in [
        "anthropic_official",
        "deepseek",
        "zhipu",
        "claude_code",
        "codex",
        "openai_compatible_custom",
        "ollama",
    ] {
        cases.push(json!({
            "fn": "preset_endpoint",
            "input": { "presetKey": key },
            "expected": preset_by_key(key).expect("预置存在").endpoint(),
        }));
    }
    // 各非对话能力的自定义端点档：用公开 API 现场算，不在这里另写一份。
    // 键用 Kind 的线格式拼写（与用例 input.kind 一致）
    let custom_keys: serde_json::Map<String, Value> = [Kind::Image, Kind::Video, Kind::Tts]
        .into_iter()
        .map(|k| {
            let name = json!(k).as_str().expect("Kind 序列化为字符串").to_string();
            (name, Value::from(infer_preset_key_for(k, oa, None)))
        })
        .collect();
    with_rules(with_cases(
        header(
            "从已存配置反推预置",
            "infer_preset_key：baseUrl（null 当空串）去两端空白、ASCII 小写后记为 url。\
             Anthropic 协议：url 为空或包含 \"://api.anthropic.com\" → anthropic_official，否则 → claude_code。\
             其它协议：url 为空 → openai_compatible_custom；否则按 presets.json 的顺序，只看 kind 为 chat 且 protocol 为 \
             openai_compatible 的预置，url 包含它 matchHosts 里任一项（子串，可带端口）即返回它的 key；都不中 → openai_compatible_custom。\
             子串匹配让不带版本段的老地址也能认出来。\
             infer_preset_key_for：按能力类别反推。kind 为 chat → 与 infer_preset_key 完全相同；\
             其余 kind 不看 protocol：url 为空 → rules.customPresetKeys[kind]；否则按 presets.json 的顺序，\
             只看该 kind 的预置，url 包含它 matchHosts 里任一项即返回它的 key；都不中 → rules.customPresetKeys[kind]。\
             必须先按 kind 过滤：同一个 host 可能同时是对话、生图、视频、配音预置的 host。\
             model_limits：先 infer_preset_key 找到预置，再用 model（去两端空白）与它 models 的 value 精确匹配；\
             匹配到且 contextWindow、maxOutput 至少一个非空 → 返回预置限额（字段同 limits.json：source 与逐字段来源都是 preset）；\
             其余情况一律 null，不猜。\
             thinking_off_params：先 infer_preset_key 找到预置，返回它的 thinkingOff（一个 JSON 对象，调用方把它的键并进请求体顶层，\
             已有的同名键不覆盖）；预置没登记 → null，什么都别发。这是尽力而为：同一家也有关不掉思考的模型，请求被拒（4xx）时去掉这些字段重试一次。\
             preset_endpoint：用户没填地址时该预置实际请求的端点。预置有 baseUrl → 就是它；没有，但 \
             rules.protocolDefaultBaseUrls[protocol] 包含它 matchHosts 里任一项（子串）→ 这个官方端点；\
             其余（自定义端点、中转档，matchHosts 为空）→ null，必须由用户填。\
             「Anthropic 官方」的 baseUrl 刻意为 null（界面据此隐藏地址框），靠这条规则得到地址。",
        ),
        cases,
    ), json!({
        "protocolDefaultBaseUrls": {
            "anthropic": Protocol::Anthropic.default_base_url(),
            "openai_compatible": Protocol::OpenAiCompatible.default_base_url(),
        },
        "customPresetKeys": custom_keys,
    }))
}

// ── 超长报错识别 ─────────────────────────────────────────────────

fn history_json() -> Value {
    let inputs: [(&str, u16, &str); 16] = [
        (
            "OpenAI / DeepSeek / vLLM",
            400,
            r#"{"error":{"message":"This model's maximum context length is 131072 tokens. However, you requested 140000 tokens (135904 in the messages, 4096 in the completion).","type":"invalid_request_error","code":"context_length_exceeded"}}"#,
        ),
        (
            "Anthropic",
            400,
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"prompt is too long: 215000 tokens > 200000 maximum"}}"#,
        ),
        (
            "Gemini（OpenAI 兼容层）",
            400,
            r#"[{"error":{"code":400,"message":"The input token count (1200000) exceeds the maximum number of tokens allowed (1048576).","status":"INVALID_ARGUMENT"}}]"#,
        ),
        (
            "Kimi",
            400,
            r#"{"error":{"message":"Invalid request: Your request exceeded model token limit: 131072","type":"invalid_request_error"}}"#,
        ),
        (
            "通义",
            400,
            r#"{"error":{"message":"Range of input length should be [1, 129024]","type":"invalid_request_error","code":"invalid_parameter_error"}}"#,
        ),
        (
            "OpenRouter",
            400,
            r#"{"error":{"message":"This endpoint's maximum context length is 200000 tokens. However, you requested about 230000 tokens","code":400}}"#,
        ),
        (
            "智谱（中文片段原文匹配）",
            400,
            r#"{"error":{"code":"1261","message":"Prompt 超长"}}"#,
        ),
        (
            "422 同样检查",
            422,
            r#"{"detail":"Input is too long for requested model."}"#,
        ),
        (
            "大小写不敏感",
            400,
            r#"{"error":{"message":"CONTEXT WINDOW EXCEEDED"}}"#,
        ),
        (
            "提到 max_tokens 但也提到 context：仍算超长",
            400,
            r#"{"error":{"message":"max_tokens + messages exceed the context length"}}"#,
        ),
        ("请求体过大", 413, "Request Entity Too Large"),
        (
            "限流：提到 tokens 但与窗口无关",
            429,
            r#"{"error":{"message":"Rate limit reached for gpt-x on tokens per min (TPM): Limit 30000, Used 29000","type":"tokens"}}"#,
        ),
        (
            "输出上限太大：裁历史解决不了",
            400,
            r#"{"error":{"message":"max_tokens is too large: 50000. This model supports at most 8192 completion tokens.","type":"invalid_request_error"}}"#,
        ),
        (
            "Anthropic 输出上限",
            400,
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"max_tokens: 64000 > 32000, which is the maximum allowed number of output tokens"}}"#,
        ),
        (
            "鉴权失败",
            401,
            r#"{"error":{"message":"maximum context length"}}"#,
        ),
        ("服务端错误", 500, "context length exceeded"),
    ];
    let cases = inputs
        .iter()
        .map(|(name, status, body)| {
            json!({
                "fn": "is_context_overflow",
                "name": name,
                "input": { "status": status, "body": body },
                "expected": is_context_overflow(*status, body),
            })
        })
        .collect();
    with_rules(
        with_cases(
            header(
                "超长报错识别",
                "is_context_overflow：宁可漏判不可误判（误判会把用户历史无谓地裁掉一半）。按顺序：\
                 ① 状态码 413 → true；② 状态码不是 400 或 422 → false；③ 响应体 ASCII 小写后记为 b（非 ASCII 字符不变）；\
                 ④ b 包含 max_tokens 或 max_completion_tokens，且不含 context、prompt、input 中任何一个 → false（输出上限问题，裁历史没用）；\
                 ⑤ b 包含 rules.patterns 任一子串 → true，否则 false。",
            ),
            cases,
        ),
        json!({ "patterns": ai_profile::history::CONTEXT_OVERFLOW_PATTERNS }),
    )
}

// ── 采样参数约束 ─────────────────────────────────────────────────

fn sampling_json() -> Value {
    let models = [
        "kimi-k3",
        "kimi-k3.1-pro",
        "kimi-k2.5",
        "KIMI-K3",
        "  kimi-k3  ",
        "moonshotai/kimi-k3",
        "Pro/moonshotai/Kimi-K2.5",
        "kimi-k2-0711-preview",
        "kimi-k2-thinking",
        "my-kimi-k3",
        "deepseek-flash",
        "",
        "moonshotai/",
    ];
    let mut cases: Vec<Value> = models
        .iter()
        .map(|m| {
            json!({
                "fn": "fixed_sampling",
                "input": { "model": m },
                "expected": fixed_sampling(m),
            })
        })
        .collect();
    let temps: [(&str, Option<f64>, &str); 5] = [
        ("kimi-k3", Some(0.0), "锁死的模型：换成唯一接受的值"),
        ("kimi-k3", Some(0.7), "锁死的模型：换成唯一接受的值"),
        ("kimi-k3", None, "调用方本来不发：仍然不发"),
        ("deepseek-flash", Some(0.7), "不受限：原样返回"),
        ("deepseek-flash", None, "不受限且不发"),
    ];
    cases.extend(temps.iter().map(|(m, t, name)| {
        json!({
            "fn": "temperature_for",
            "name": name,
            "input": { "model": m, "requested": t },
            "expected": temperature_for(m, *t),
        })
    }));
    let rejects: [(&str, u16, &str); 8] = [
        (
            "Moonshot temperature",
            400,
            r#"{"error":{"message":"invalid temperature: only 1 is allowed for this model","type":"invalid_request_error"}}"#,
        ),
        (
            "Moonshot top_p",
            400,
            r#"{"error":{"message":"invalid top_p: only 0.95 is allowed for this model","type":"invalid_request_error"}}"#,
        ),
        (
            "OpenAI 推理模型",
            400,
            r#"{"error":{"message":"Unsupported value: 'temperature' does not support 0.2 with this model. Only the default (1) value is supported.","type":"invalid_request_error","param":"temperature","code":"unsupported_value"}}"#,
        ),
        (
            "422 同样检查，大小写不敏感",
            422,
            r#"{"detail":"Temperature must be 1 for this model"}"#,
        ),
        (
            "状态码不是 400 / 422",
            401,
            r#"{"error":{"message":"invalid temperature"}}"#,
        ),
        ("服务端错误", 500, "temperature"),
        (
            "没提采样参数",
            400,
            r#"{"error":{"message":"model not found"}}"#,
        ),
        (
            "上下文超长优先：要裁历史，去掉 temperature 没用",
            400,
            r#"{"error":{"message":"maximum context length is 8192 tokens (temperature=0.7)"}}"#,
        ),
    ];
    cases.extend(rejects.iter().map(|(name, status, body)| {
        json!({
            "fn": "is_sampling_rejected",
            "name": name,
            "input": { "status": status, "body": body },
            "expected": is_sampling_rejected(*status, body),
        })
    }));
    let table: Vec<Value> = ai_profile::sampling::FIXED_SAMPLING_MODELS
        .iter()
        .map(|(prefix, s)| json!({ "prefix": prefix, "sampling": s }))
        .collect();
    with_rules(
        with_cases(
            header(
                "采样参数约束",
                "有的模型只接受固定的采样参数（如 Moonshot K 系 temperature 只能是 1），传别的值直接 400。\
                 fixed_sampling：模型 id 去掉两端空白，取最后一个 / 之后的部分并 ASCII 小写；为空 → null；\
                 否则按 rules.fixedSampling 的顺序找第一个 prefix 是它前缀的条目，返回其 sampling（不受限的项为 null），找不到 → null。\
                 temperature_for：requested 为 null → null；否则 fixed_sampling 有 temperature 就返回它，没有就返回 requested。\
                 is_sampling_rejected：状态码不是 400 或 422 → false；是上下文超长（见 history.json 的 is_context_overflow）→ false；\
                 否则响应体 ASCII 小写后包含 rules.params 任一子串 → true，否则 false。\
                 被拒时调用方应去掉全部采样参数重发一次。数值写进请求体时要按十进制原样输出（0.95 不能变成 0.949999988…）。",
            ),
            cases,
        ),
        json!({
            "fixedSampling": table,
            "params": ai_profile::sampling::SAMPLING_PARAMS,
        }),
    )
}

// ── 流式解码 ─────────────────────────────────────────────────────

/// 跑一遍解码器，得到 `{ events, outcome }`。`abort` 为真时不读到 EOF，而是取消；
/// `thinking` 对应 `with_thinking_blocks`。
fn decode_case(protocol: Protocol, chunks: &[&str], abort: bool, thinking: bool) -> Value {
    let mut dec = StreamDecoder::new(protocol).with_stream_id("spec");
    // 选项缺省时不去碰它：用例要钉死的是「默认行为」，显式传 false 会让默认值被改掉时守卫看不见
    if thinking {
        dec = dec.with_thinking_blocks(true);
    }
    let mut events: Vec<StreamEvent> = Vec::new();
    for c in chunks {
        events.extend(dec.push(c.as_bytes()));
    }
    let outcome = if abort {
        dec.abort()
    } else {
        let (tail, outcome) = dec.finish();
        events.extend(tail);
        outcome
    };
    json!({
        "events": serde_json::to_value(&events).expect("事件可序列化"),
        "outcome": serde_json::to_value(&outcome).expect("结果可序列化"),
    })
}

fn stream_json() -> Value {
    const OA: &str = "openai_compatible";
    const AN: &str = "anthropic";
    let oa_full = concat!(
        ": keep-alive\r\n\r\n",
        "data: {\"model\":\"m1\",\"choices\":[{\"delta\":{\"role\":\"assistant\",\"content\":\"你好\"}}]}\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"，世界\"}}]}\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_a\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"p\\\":\"}}]}}]}\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"x\\\"}\"}}]}}]}\r\n\r\n",
        ": keep-alive\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\r\n\r\n",
        "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":11,\"completion_tokens\":7}}\r\n\r\n",
        "data: [DONE]\r\n\r\n",
    );
    let an_full = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-x\",\"usage\":{\"input_tokens\":25,\"output_tokens\":1}}}\n\n",
        "event: ping\ndata: {\"type\":\"ping\"}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"你好\"}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"read\",\"input\":{}}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"p\\\":\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"\\\"x\\\"}\"}}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":42}}\n\n",
        "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
    );
    let (oa_a, oa_b) = oa_full.split_at(
        oa_full
            .find("data: {\"choices\":[{\"delta\":{\"tool_calls\"")
            .unwrap()
            + 20,
    );
    let an_no_event: String = an_full
        .lines()
        .filter(|l| !l.starts_with("event:"))
        .collect::<Vec<_>>()
        .join("\n");

    // 思考块：thinking(0，签名分两片) → 文字(1) → thinking(2) → redacted_thinking(3) → tool_use(4)
    let an_think = concat!(
        "data: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-x\",\"usage\":{\"input_tokens\":25,\"output_tokens\":1,\"cache_creation_input_tokens\":100,\"cache_read_input_tokens\":2000}}}\n\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\",\"signature\":\"\"}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"先\"}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"想\"}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"AbC\"}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"dEf==\"}}\n\n",
        "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"我来查\"}}\n\n",
        "data: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"再想\"}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"s2\"}}\n\n",
        "data: {\"type\":\"content_block_start\",\"index\":3,\"content_block\":{\"type\":\"redacted_thinking\",\"data\":\"EncRyPt\"}}\n\n",
        "data: {\"type\":\"content_block_start\",\"index\":4,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"read\",\"input\":{}}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":4,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"p\\\":1}\"}}\n\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":42,\"cache_read_input_tokens\":2500}}\n\n",
        "data: {\"type\":\"message_stop\"}\n\n",
    );
    // 断流：截掉 message_delta 与 message_stop
    let an_think_cut = an_think
        .split("data: {\"type\":\"message_delta\"")
        .next()
        .unwrap();
    // 取消：停在第二个 thinking 的签名到达之前
    let an_think_midway = an_think
        .split("data: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"signature_delta\"")
        .next()
        .unwrap();
    let an_think_failed = format!(
        "{an_think_cut}event: error\ndata: {{\"type\":\"error\",\"error\":{{\"message\":\"Overloaded\"}}}}\n\n"
    );
    // 切在第一个 signature_delta 帧的中间
    let (an_think_a, an_think_b) = an_think.split_at(an_think.find("signature_delta").unwrap() + 3);

    // (名称, 协议, 分包, 是否取消)
    let decode: Vec<(&str, &str, Vec<&str>, bool)> = vec![
        (
            "OpenAI：文字 + 工具调用 + 末帧 usage，含 \\r\\n 与 keep-alive 注释行",
            OA,
            vec![oa_full],
            false,
        ),
        (
            "同一段流切成两包（切在帧中间）：结果与整包完全一致",
            OA,
            vec![oa_a, oa_b],
            false,
        ),
        (
            "只以 [DONE] 收尾、没有 finish_reason：有工具调用推 tool_use；[DONE] 之后的内容不处理",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"f\",\"arguments\":\"{}\"}}]}}]}\n\n",
                "data: [DONE]\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"忽略\"}}]}\n\n",
            )],
            false,
        ),
        (
            "只以 [DONE] 收尾、没有工具调用：推 end_turn",
            OA,
            vec!["data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}\n\ndata: [DONE]\n\n"],
            false,
        ),
        (
            "流内 error：终态 failed，只留已收文字，之后的输入忽略",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"半\"}}]}\n\n",
                "data: {\"error\":{\"message\":\"rate limited\",\"type\":\"x\"}}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"忽略\"}}]}\n\n",
            )],
            false,
        ),
        (
            "error 为 null 不算错误",
            OA,
            vec!["data: {\"error\":null,\"choices\":[{\"delta\":{\"content\":\"a\"},\"finish_reason\":\"stop\"}]}\n\n"],
            false,
        ),
        (
            "id / 名字晚到：名字已知才发 tool_use_start，且只发一次",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\"}}]}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_late\"}]}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"late_tool\",\"arguments\":\"{}\"}}]}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
            )],
            false,
        ),
        (
            "断流（无结束原因也无 [DONE]）：truncated，丢全部工具调用，只留文字",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"先说点\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c\",\"function\":{\"name\":\"f\",\"arguments\":\"{\\\"a\"}}]}}]}\n\n",
            )],
            false,
        ),
        (
            "工具调用缺 index 也缺 id：按本帧位置分块，补 call_<流id>_<块号>",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[",
                "{\"function\":{\"name\":\"a\",\"arguments\":\"{}\"}},",
                "{\"function\":{\"name\":\"b\",\"arguments\":\"{}\"}}]}}]}\n\n",
                "data: [DONE]\n\n",
            )],
            false,
        ),
        (
            "index 全是 0 但 id 不同：另起一块",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"a\",\"function\":{\"name\":\"f\",\"arguments\":\"{}\"}}]}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"b\",\"function\":{\"name\":\"g\",\"arguments\":\"{}\"}}]}}]}\n\n",
                "data: [DONE]\n\n",
            )],
            false,
        ),
        (
            "缺 index 但有 id：按 id 认回已有的调用",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"a\",\"function\":{\"name\":\"f\",\"arguments\":\"{\\\"k\\\":\"}}]}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"a\",\"function\":{\"arguments\":\"1}\"}}]}}]}\n\n",
                "data: [DONE]\n\n",
            )],
            false,
        ),
        (
            "arguments 是对象而不是字符串：整段当参数",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"a\",\"function\":{\"name\":\"f\",\"arguments\":{\"x\":1}}}]}}]}\n\n",
                "data: [DONE]\n\n",
            )],
            false,
        ),
        (
            "参数不是合法 JSON：input 回落为 {}",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"a\",\"function\":{\"name\":\"f\",\"arguments\":\"{\\\"x\"}}]}}]}\n\n",
                "data: [DONE]\n\n",
            )],
            false,
        ),
        (
            "reasoning_content / reasoning：只发 reasoning_delta，不进 content",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"想一想\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"reasoning\":\"再想\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"答案\"},\"finish_reason\":\"stop\"}]}\n\n",
            )],
            false,
        ),
        (
            "finish_reason 为空串 / null 不覆盖已有值；末尾只带 usage 的帧不冲掉它",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"a\"},\"finish_reason\":\"length\"}]}\n\n",
                "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"\"}]}\n\n",
                "data: {\"choices\":[{\"delta\":{},\"finish_reason\":null}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":4}}\n\n",
            )],
            false,
        ),
        (
            "usage 覆盖不累加；值为 0 不覆盖已有的非零值",
            OA,
            vec![concat!(
                "data: {\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":1},\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n\n",
                "data: {\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":5},\"choices\":[{\"delta\":{\"content\":\"b\"}}]}\n\n",
                "data: {\"usage\":{\"prompt_tokens\":0,\"completion_tokens\":9},\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
            )],
            false,
        ),
        (
            "流里回完整 message 而不是 delta",
            OA,
            vec!["data: {\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"整段\"},\"finish_reason\":\"stop\"}]}\n\n"],
            false,
        ),
        (
            "多 choices 只读第一个",
            OA,
            vec!["data: {\"choices\":[{\"delta\":{\"content\":\"A\"}},{\"delta\":{\"content\":\"B\"}}]}\n\ndata: [DONE]\n\n"],
            false,
        ),
        (
            "data: 后无空格、单独的 \\r 当行尾、开头的 BOM",
            OA,
            vec!["\u{feff}data:{\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\r\rdata:[DONE]\r\r"],
            false,
        ),
        (
            "多行 data 用 \\n 拼成一帧",
            OA,
            vec!["data: {\"choices\":[{\"delta\":\ndata: {\"content\":\"x\"}}]}\n\ndata: [DONE]\n\n"],
            false,
        ),
        (
            "事件之间漏了空行：拼起来不是 JSON、每行单独是，逐行各当一帧",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"b\"}}]}\n\n",
                "data: [DONE]\n\n",
            )],
            false,
        ),
        (
            "解析失败的帧跳过并计数，不作废整次生成",
            OA,
            vec![concat!(
                "data: {not json\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"},\"finish_reason\":\"stop\"}]}\n\n",
            )],
            false,
        ),
        (
            "最后一个事件没有结尾空行：EOF 时照样处理",
            OA,
            vec!["data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n\ndata: [DONE]"],
            false,
        ),
        (
            "2xx 回网页：not_event_stream，带原始响应体",
            OA,
            vec!["<!DOCTYPE html>\n<html><head><title>x</title></head><body>hi</body></html>"],
            false,
        ),
        (
            "网关忽略 stream:true 回整段 JSON：not_event_stream",
            OA,
            vec!["{\"choices\":[{\"message\":{\"content\":\"整段\"}}]}"],
            false,
        ),
        ("空响应：truncated", OA, vec![""], false),
        (
            "取消：已收文字保留，工具调用丢弃，半行丢弃",
            OA,
            vec![
                "data: {\"choices\":[{\"delta\":{\"content\":\"已收到\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c\",\"function\":{\"name\":\"f\",\"arguments\":\"{\"}}]}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"半",
            ],
            true,
        ),
        (
            "Anthropic：文字 + tool_use（input_json_delta）+ usage，块号用协议自带 index",
            AN,
            vec![an_full],
            false,
        ),
        (
            "Anthropic：\\r\\n 分隔",
            AN,
            vec![Box::leak(an_full.replace('\n', "\r\n").into_boxed_str())],
            false,
        ),
        (
            "Anthropic：网关没有 event: 行，按 data.type 分派",
            AN,
            vec![an_no_event.as_str()],
            false,
        ),
        (
            "Anthropic：thinking_delta → reasoning_delta，signature_delta 丢弃，思考块不进 content",
            AN,
            vec![concat!(
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"嗯\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig\"}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"答\"}}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n",
                "data: {\"type\":\"message_stop\"}\n\n",
            )],
            false,
        ),
        (
            "Anthropic：error 事件是终态 failed，之后的输入忽略",
            AN,
            vec![concat!(
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"半\"}}\n\n",
                "event: error\n",
                "data: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n",
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"忽略\"}}\n\n",
            )],
            false,
        ),
        (
            "Anthropic：tool_use 没有 id，补 call_<流id>_<块号>",
            AN,
            vec![concat!(
                "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"name\":\"f\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{}\"}}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"}}\n\n",
            )],
            false,
        ),
        (
            "Anthropic：没有 message_stop 也没有 stop_reason：truncated",
            AN,
            vec!["data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"断\"}}\n\n"],
            false,
        ),
        (
            "Anthropic：stop_reason 原样透传，未知取值保留",
            AN,
            vec!["data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"refusal\"}}\n\n"],
            false,
        ),
        (
            "Anthropic：默认（没有 thinkingBlocks）时同一段含 thinking / redacted_thinking 的流，content 只有 text 与 tool_use；\
             cache_creation / cache_read 读进 usage，message_delta 的累计值覆盖 message_start 的",
            AN,
            vec![an_think],
            false,
        ),
        (
            "Anthropic：cache 用量 0 不覆盖已有非零值；只有 cache 变化的帧不发 usage 事件；usage 序列化里为 0 的 cache 字段省略",
            AN,
            vec![concat!(
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":5,\"output_tokens\":1,\"cache_read_input_tokens\":300}}}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{},\"usage\":{\"cache_creation_input_tokens\":40}}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":9,\"cache_read_input_tokens\":0}}\n\n",
            )],
            false,
        ),
        (
            "OpenAI 兼容：不读 cache 字段（cache_read_input_tokens / prompt_tokens_details.cached_tokens 都忽略），usage 里没有 cache 键",
            OA,
            vec!["data: {\"choices\":[{\"delta\":{\"content\":\"a\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":4,\"cache_read_input_tokens\":9,\"prompt_tokens_details\":{\"cached_tokens\":8}}}\n\n"],
            false,
        ),
    ];

    // 同 `decode`，但 input.thinkingBlocks = true（`with_thinking_blocks(true)`）
    let decode_think: Vec<(&str, &str, Vec<&str>, bool)> = vec![
        (
            "thinkingBlocks：thinking（签名分两片拼接）→ 文字 → thinking → redacted_thinking → tool_use，content 按流里的顺序（即 index 升序）保留；\
             事件序列与不开选项时完全相同，块号沿用协议的 index",
            AN,
            vec![an_think],
            false,
        ),
        (
            "thinkingBlocks：分包（切在 signature_delta 帧中间）结果与整包一致",
            AN,
            vec![an_think_a, an_think_b],
            false,
        ),
        (
            "thinkingBlocks：没有 content_block_start、直接来 thinking_delta / signature_delta 的网关，按 index 现建块",
            AN,
            vec![concat!(
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"嗯\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sg\"}}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n",
            )],
            false,
        ),
        (
            "thinkingBlocks：没有签名的 thinking 块不进 content（发不回官方端点），思考文字仍在 reasoning；redacted_thinking 不要求签名",
            AN,
            vec![concat!(
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"无签名\"}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"redacted_thinking\",\"data\":\"R\"}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"text\",\"text\":\"答\"}}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n",
            )],
            false,
        ),
        (
            "thinkingBlocks：断流（truncated）时 thinking / redacted_thinking 一并丢弃，只留文字",
            AN,
            vec![an_think_cut],
            false,
        ),
        (
            "thinkingBlocks：取消（abort）时同样只留文字",
            AN,
            vec![an_think_midway],
            true,
        ),
        (
            "thinkingBlocks：流内 error（failed）时同样只留文字",
            AN,
            vec![an_think_failed.as_str()],
            false,
        ),
        (
            "thinkingBlocks 对 OpenAI 兼容协议是 no-op：reasoning_content 照旧只走 reasoning_delta",
            OA,
            vec![concat!(
                "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"想\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"答\"},\"finish_reason\":\"stop\"}]}\n\n",
            )],
            false,
        ),
    ];

    let decode_case_json =
        |name: &str, protocol: &str, chunks: &[&str], abort: bool, thinking: bool| {
            let p = Protocol::parse(protocol).expect("协议拼写");
            let r = decode_case(p, chunks, abort, thinking);
            let mut input = json!({
                "protocol": protocol,
                "streamId": "spec",
                "chunks": chunks,
                "end": if abort { "abort" } else { "eof" },
            });
            // 缺省 = 关闭；只在开启时才写，已有用例的 JSON 因此保持不变
            if thinking {
                input["thinkingBlocks"] = json!(true);
            }
            json!({
                "fn": "decode",
                "name": name,
                "input": input,
                "expected": r,
            })
        };
    let mut cases: Vec<Value> = decode
        .iter()
        .map(|(name, protocol, chunks, abort)| {
            decode_case_json(name, protocol, chunks, *abort, false)
        })
        .collect();
    cases.extend(decode_think.iter().map(|(name, protocol, chunks, abort)| {
        decode_case_json(name, protocol, chunks, *abort, true)
    }));

    let rejected: [(&str, u16, &str); 6] = [
        (
            "400 且提到 stream_options",
            400,
            r#"{"error":{"message":"Unknown parameter: 'stream_options'."}}"#,
        ),
        (
            "422、大小写不敏感",
            422,
            r#"{"detail":"extra fields not permitted: STREAM_OPTIONS"}"#,
        ),
        (
            "只提到 include_usage 也算",
            400,
            "invalid field include_usage",
        ),
        (
            "其它 400 不算",
            400,
            r#"{"error":{"message":"max_tokens is too large"}}"#,
        ),
        ("401 不算", 401, r#"{"error":"stream_options"}"#),
        ("500 不算", 500, "stream_options"),
    ];
    cases.extend(rejected.iter().map(|(name, status, body)| {
        json!({
            "fn": "is_stream_options_rejected",
            "name": name,
            "input": { "status": status, "body": body },
            "expected": is_stream_options_rejected(*status, body),
        })
    }));

    let html: [(&str, &str); 6] = [
        ("doctype", "<!DOCTYPE html><html></html>"),
        ("前导空白 + 大写标签", "  \n<HTML lang=en>"),
        (
            "BOM + xml 声明后出现 <html",
            "\u{feff}<?xml version=\"1.0\"?><html>",
        ),
        ("JSON 不是网页", "{\"error\":\"x\"}"),
        ("<html 不在开头且不以 < 开头", "data: <html>"),
        ("空串", ""),
    ];
    cases.extend(html.iter().map(|(name, body)| {
        json!({
            "fn": "looks_like_html",
            "name": name,
            "input": { "body": body },
            "expected": looks_like_html(body),
        })
    }));

    let reasons = [
        "stop",
        "tool_calls",
        "function_call",
        "length",
        "content_filter",
        "end_turn",
    ];
    cases.extend(reasons.iter().map(|r| {
        json!({
            "fn": "stop_reason_from_openai",
            "name": format!("finish_reason = {r}"),
            "input": { "finishReason": r },
            "expected": StopReason::from_openai(r).as_str(),
        })
    }));

    with_rules(
        with_cases(
            header(
            "流式解码",
            "OpenAI 兼容 / Anthropic 的 SSE 字节流 → 统一事件与收尾结果。decode 用例：把 input.chunks 依次喂给解码器\
             （end=eof 读到 EOF 后收尾；end=abort 取消），期望值 = 全部事件（喂入时产生的 + 收尾时补的）与 outcome。\
             事件形状 tag=kind、字段 camelCase；结果形状见 expected.outcome。分包不影响结果：把同一段流切到任意位置\
             （包括把多字节 UTF-8 字符或 \\r\\n 切开），事件序列与结果必须完全一致 —— 字符串用例只体现「帧中间切开」，\
             UTF-8 字节切分请自行补测。input.thinkingBlocks 可选，缺省 = false：为 true 时保留 Anthropic 的 thinking / \
             redacted_thinking 块（含 signature）进 outcome.content，规则见 rules.thinkingBlocks；不开时行为与 0.1.4 逐字节一致。\
             outcome.usage 里 cacheCreationInputTokens / cacheReadInputTokens 为 0 时不出现（缺省按 0 读），规则见 rules.cacheUsage。\
             其余函数：is_stream_options_rejected、looks_like_html、stop_reason_from_openai。",
        ),
            cases,
        ),
        json!({
                "blockIndex": "OpenAI 兼容：文字固定块 0，第 k 个工具调用是块 k+1；Anthropic：用协议自带的 index。思考事件（reasoning_delta）不带块号；开启 thinkingBlocks 后 thinking 块在 content 里沿用它的 index 排序，事件的块号不变",
                "lines": "行尾 \\n / \\r\\n / 单独的 \\r；空行分帧；以 : 开头是注释；data: 后的一个空格可省；多行 data 用 \\n 拼接；\
                          拼接后不是合法 JSON、但每行单独是 → 逐行各当一帧；开头的 BOM 丢弃；解析失败的帧跳过并计入 skippedFrames",
                "terminal": "[DONE]、message_stop、流内 error 之后的输入一律忽略；error 非 null（或 event: error）→ failed",
                "toolUseStart": "名字已知，且（id 已到 或 参数已开始）才发 tool_use_start；没有 id 的补 call_<streamId>_<块号>，发出后不变；\
                                 收尾（complete）时把还没发的补发；参数先于 start 到达的，start 之后紧跟一个 tool_use_delta 带上已攒的全部",
                "toolCallRouting": "OpenAI：有 index → 块 index+1（但该块已有不同 id 时另起一块）；无 index 有 id → 按 id 认回已有块，认不出另起一块；\
                                    无 index 无 id → 本帧内位置+1。arguments 是对象时序列化后整段当参数",
                "usage": "取最后一次出现的值（覆盖不累加）；prompt_tokens / input_tokens、completion_tokens / output_tokens 两套名字都认；值为 0 不覆盖已有非零值；input / output 有变化才发 usage 事件（事件只带这两个字段）",
                "cacheUsage": "仅 Anthropic：message_start.message.usage 与 message_delta.usage 里的 cache_creation_input_tokens → outcome.usage.cacheCreationInputTokens、\
                               cache_read_input_tokens → cacheReadInputTokens；口径同 usage（累计值覆盖不累加、0 不覆盖非零）；只进 outcome.usage，不进 usage 事件，\
                               只有 cache 变化的帧不发 usage 事件；为 0 时序列化省略（缺省 0）；默认就读，不受 thinkingBlocks 影响。OpenAI 兼容的对应字段（prompt_tokens_details.cached_tokens 等）尚未覆盖",
                "finish": "OpenAI：choices[0] 只读第一个；finish_reason 空串 / null 不覆盖已有值；choices 为空的帧只读 usage；delta 缺失时读 message",
                "end": "complete（有结束原因 / [DONE] / message_stop）、truncated（都没有）、cancelled（abort）、failed、not_event_stream（整段没有一行 SSE，body 为原始响应体）。\
                        只有 complete 才有 stopReason 与 finish 事件，content 才带 tool_use 块；其余只留文字",
                "stopReason": "complete 时：有 finish_reason / stop_reason 取之（OpenAI 经 stop_reason_from_openai 归一化，Anthropic 原样）；否则有 tool_use 块 → tool_use，无 → end_turn",
                "stopReasonFromOpenai": { "stop": "end_turn", "tool_calls": "tool_use", "function_call": "tool_use", "length": "max_tokens", "other": "原样透传" },
                "reasoning": "reasoning_content / reasoning / thinking_delta → reasoning_delta 事件；累积进 outcome.reasoning（与 thinkingBlocks 无关）；默认不进 content，signature_delta 默认丢弃",
                "content": "Anthropic 风格 block 数组：{type:text,text} / {type:tool_use,id,name,input}；空文字块省略；参数解析失败或为空 → {}；数组是稠密的（不留空位），按块号（Anthropic 的 index）升序",
                "thinkingBlocks": "input.thinkingBlocks = true（缺省 false）且协议为 Anthropic 时：content 里按 index 升序额外带 {type:thinking,thinking,signature} 与 {type:redacted_thinking,data}。\
                                   thinking 文字 = content_block_start.thinking + 全部 thinking_delta；signature = content_block_start.signature + 全部 signature_delta，按到达顺序拼接（可能多片）；\
                                   没有 content_block_start 直接来 delta 的，按 index 现建块；redacted_thinking 取 content_block_start.content_block.data，没有 data 字符串就忽略。\
                                   块号沿用协议的 index、不重新编号，所以事件序列（含 reasoning_delta 与各事件的 blockIndex）与不开选项时完全相同，只有 outcome.content 不同。\
                                   🔴 只有 end = complete 才带这两类块；truncated / cancelled / failed / not_event_stream 时与 tool_use 同一条判据，content 只留文字（签名不全，发回去服务端必拒）。\
                                   complete 时没有签名（signature 为空）的 thinking 块也不进 content，思考文字仍在 outcome.reasoning。OpenAI 兼容协议：选项无效（no-op）",
            }),
    )
}

/// 全部生成物：`spec/` 下的相对路径 → 文件内容（带末尾换行的格式化 JSON）。
pub fn render_all() -> BTreeMap<&'static str, String> {
    let files = [
        ("presets.json", presets_json()),
        ("conformance/endpoint.json", endpoint_json()),
        ("conformance/model_filter.json", model_filter_json()),
        ("conformance/models_response.json", models_response_json()),
        ("conformance/diagnose.json", diagnose_json()),
        ("conformance/ai_profile.json", ai_profile_json()),
        ("conformance/limits.json", limits_json()),
        ("conformance/preset_lookup.json", preset_lookup_json()),
        ("conformance/history.json", history_json()),
        ("conformance/stream.json", stream_json()),
        ("conformance/sampling.json", sampling_json()),
    ];
    files
        .into_iter()
        .map(|(p, v)| {
            (
                p,
                serde_json::to_string_pretty(&v).expect("可序列化") + "\n",
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🔴 已提交的 spec/ 必须与代码一致。不一致的修法：`cargo xtask gen-spec`。
    ///
    /// 这是「用例永远跟着代码走」的唯一保证 —— 改了拼接规则却忘了重新生成，
    /// 别的语言照着旧用例写出来的实现就会与 Rust 版悄悄分叉。
    #[test]
    fn spec_files_in_sync() {
        let root = crate::repo_root().join("spec");
        for (rel, expected) in render_all() {
            let path = root.join(rel);
            let on_disk = std::fs::read_to_string(&path).unwrap_or_else(|e| {
                panic!(
                    "读不到 {}：{e}\n跑 `cargo xtask gen-spec` 生成",
                    path.display()
                )
            });
            assert_eq!(
                on_disk.replace("\r\n", "\n"),
                expected,
                "spec/{rel} 与代码不一致 —— 跑 `cargo xtask gen-spec` 重新生成"
            );
        }
    }

    /// 每个用例文件都要有用例，且带格式版本 —— 防止生成器改坏后产出空文件还照样「同步」
    #[test]
    fn every_conformance_file_has_cases() {
        for (rel, text) in render_all() {
            let v: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(v["specVersion"], SPEC_VERSION, "{rel}");
            if rel.starts_with("conformance/") {
                assert!(
                    v["cases"].as_array().is_some_and(|c| !c.is_empty()),
                    "{rel} 没有用例"
                );
            }
        }
    }
}
