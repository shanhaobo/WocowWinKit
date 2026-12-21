use crate::models::{NetworkSettingsConfig, APP_VERSION};
use futures_util::StreamExt;
use reqwest::Client;
use std::path::Path;
use std::time::Duration;
use tokio::fs;
use tokio::io::AsyncWriteExt;

pub fn create_http_client(network: &NetworkSettingsConfig) -> Result<Client, String> {
    let mut builder = Client::builder()
        .user_agent(format!("WocowWinDevSettings/{APP_VERSION}"))
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(600));

    if network.enable_proxy && !network.proxy_url.trim().is_empty() {
        let proxy = reqwest::Proxy::all(network.proxy_url.trim())
            .map_err(|e| format!("代理地址无效: {e}"))?;
        builder = builder.proxy(proxy);
    }

    builder.build().map_err(|e| format!("创建 HTTP 客户端失败: {e}"))
}

pub fn rewrite_github_url(url: &str, mirror_prefix: &str) -> String {
    let trimmed = mirror_prefix.trim();
    if trimmed.is_empty() {
        return url.to_string();
    }

    let prefix = if trimmed.ends_with('/') {
        trimmed.to_string()
    } else {
        format!("{trimmed}/")
    };

    if url
        .to_ascii_lowercase()
        .starts_with(&prefix.to_ascii_lowercase())
    {
        return url.to_string();
    }

    if let Ok(parsed) = reqwest::Url::parse(url) {
        if let Some(host) = parsed.host_str() {
            if host.eq_ignore_ascii_case("github.com")
                || host.eq_ignore_ascii_case("raw.githubusercontent.com")
                || host.eq_ignore_ascii_case("objects.githubusercontent.com")
            {
                return format!("{prefix}{url}");
            }
        }
    }

    url.to_string()
}

pub async fn check_github_dns() -> (bool, String) {
    match tokio::net::lookup_host("github.com:443").await {
        Ok(addrs) => {
            let mut ips: Vec<std::net::IpAddr> = addrs.map(|a| a.ip()).collect();
            ips.sort_by_key(|ip| ip.to_string());
            ips.dedup();

            if ips.is_empty() {
                return (false, "未解析到 IP 地址".to_string());
            }

            let joined = ips
                .iter()
                .map(|ip| ip.to_string())
                .collect::<Vec<_>>()
                .join(", ");

            if ips.iter().any(|ip| ip.is_loopback()) {
                (
                    true,
                    format!("检测到回环劫持 ({joined})，可能存在 Watt Toolkit/Steam++ hosts 残留"),
                )
            } else {
                (false, format!("正常 ({joined})"))
            }
        }
        Err(e) => (false, format!("DNS 解析失败: {e}")),
    }
}

pub async fn download_file<F>(
    client: &Client,
    url: &str,
    dest: &Path,
    mut on_progress: F,
) -> Result<(), String>
where
    F: FnMut(f64),
{
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("下载请求失败: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("下载失败，HTTP 状态码: {}", resp.status()));
    }

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("创建临时目录失败: {e}"))?;
    }

    let total = resp.content_length();
    let mut file = fs::File::create(dest)
        .await
        .map_err(|e| format!("创建目标文件失败: {e}"))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;

    while let Some(chunk) = stream.next().await {
        let data = chunk.map_err(|e| format!("下载流中断: {e}"))?;
        file.write_all(&data)
            .await
            .map_err(|e| format!("写入文件失败: {e}"))?;
        downloaded += data.len() as u64;
        if let Some(total_bytes) = total {
            if total_bytes > 0 {
                on_progress((downloaded as f64 / total_bytes as f64) * 100.0);
            }
        }
    }

    file.flush().await.map_err(|e| e.to_string())?;
    on_progress(100.0);
    Ok(())
}
