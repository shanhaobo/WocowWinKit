using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Sockets;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed class NetworkClientFactory
{
    public HttpClient CreateClient(NetworkSettingsConfig network, TimeSpan? timeout = null)
    {
        var handler = new SocketsHttpHandler
        {
            AutomaticDecompression = DecompressionMethods.All,
            PooledConnectionLifetime = TimeSpan.FromMinutes(2),
            ConnectTimeout = TimeSpan.FromSeconds(20)
        };

        if (network.EnableProxy && !string.IsNullOrWhiteSpace(network.ProxyUrl))
        {
            handler.UseProxy = true;
            handler.Proxy = new WebProxy(network.ProxyUrl.Trim());
        }

        var client = new HttpClient(handler)
        {
            Timeout = timeout ?? TimeSpan.FromMinutes(10)
        };
        var ver = typeof(NetworkClientFactory).Assembly.GetName().Version;
        string verText = ver != null ? $"{ver.Major}.{ver.Minor}.{Math.Max(ver.Build, 0)}" : "1.2.1";
        client.DefaultRequestHeaders.UserAgent.ParseAdd($"WocowWinDevSettings/{verText}");
        return client;
    }

    public static string RewriteGitHubUrl(string url, string? mirrorPrefix)
    {
        if (string.IsNullOrWhiteSpace(mirrorPrefix))
        {
            return url;
        }

        string trimmedPrefix = mirrorPrefix.Trim();
        if (!trimmedPrefix.EndsWith('/'))
        {
            trimmedPrefix += "/";
        }

        if (url.StartsWith(trimmedPrefix, StringComparison.OrdinalIgnoreCase))
        {
            return url;
        }

        if (Uri.TryCreate(url, UriKind.Absolute, out var uri))
        {
            bool isGitHubDownload =
                uri.Host.Equals("github.com", StringComparison.OrdinalIgnoreCase) ||
                uri.Host.Equals("raw.githubusercontent.com", StringComparison.OrdinalIgnoreCase) ||
                uri.Host.Equals("objects.githubusercontent.com", StringComparison.OrdinalIgnoreCase);

            if (isGitHubDownload)
            {
                return trimmedPrefix + url;
            }
        }

        return url;
    }

    public async Task<(bool IsHijacked, string Detail)> CheckGitHubDnsAsync(CancellationToken ct = default)
    {
        try
        {
            var addresses = await Dns.GetHostAddressesAsync("github.com", ct);
            if (addresses.Length == 0)
            {
                return (false, "未解析到 IP 地址");
            }

            string joined = string.Join(", ", addresses.Select(a => a.ToString()));
            bool loopback = addresses.Any(IPAddress.IsLoopback);
            if (loopback)
            {
                return (true, $"检测到回环劫持 ({joined})，可能存在 Watt Toolkit/Steam++ hosts 残留");
            }

            return (false, $"正常 ({joined})");
        }
        catch (SocketException ex)
        {
            return (false, $"DNS 解析失败: {ex.Message}");
        }
        catch (Exception ex)
        {
            return (false, $"检测异常: {ex.Message}");
        }
    }

    public async Task DownloadFileAsync(
        HttpClient client,
        string url,
        string destinationPath,
        IProgress<double>? progress = null,
        CancellationToken ct = default)
    {
        using var response = await client.GetAsync(url, HttpCompletionOption.ResponseHeadersRead, ct);
        response.EnsureSuccessStatusCode();

        long? totalBytes = response.Content.Headers.ContentLength;
        string? dir = Path.GetDirectoryName(destinationPath);
        if (!string.IsNullOrWhiteSpace(dir))
        {
            Directory.CreateDirectory(dir);
        }

        await using var contentStream = await response.Content.ReadAsStreamAsync(ct);
        await using var fileStream = new FileStream(destinationPath, FileMode.Create, FileAccess.Write, FileShare.None, 81920, true);

        byte[] buffer = new byte[81920];
        long totalRead = 0;
        int read;
        while ((read = await contentStream.ReadAsync(buffer, ct)) > 0)
        {
            await fileStream.WriteAsync(buffer.AsMemory(0, read), ct);
            totalRead += read;
            if (totalBytes is > 0)
            {
                progress?.Report((double)totalRead / totalBytes.Value * 100.0);
            }
        }
        progress?.Report(100.0);
    }
}
