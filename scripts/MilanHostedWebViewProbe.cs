using System;
using System.Globalization;
using System.IO;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;

internal static class MilanHostedWebViewProbe
{
    private static readonly string Profile = Environment.GetEnvironmentVariable("MILAN_PROFILE_ROOT");

    private static void Record(string value)
    {
        File.AppendAllText(Path.Combine(Profile, "webview-control.log"), value + Environment.NewLine);
    }

    [STAThread]
    private static int Main()
    {
        if (string.IsNullOrEmpty(Profile)) return 1;
        Record("entered");
        var devTools = !string.IsNullOrEmpty(Environment.GetEnvironmentVariable("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"));
        Record("devTools=" + devTools);
        Record("apartment=" + Thread.CurrentThread.GetApartmentState());
        var exit = 2;
        using (var form = new Form { Text = "Milan hosted WebView control", Width = 560, Height = 360 })
        using (var web = new WebView2 { Dock = DockStyle.Fill })
        {
            form.Controls.Add(web);
            form.Shown += async (sender, args) => {
                try
                {
                    var environment = await CoreWebView2Environment.CreateAsync(null, Path.Combine(Profile, "webview"));
                    Record("environment=" + environment.BrowserVersionString);
                    await web.EnsureCoreWebView2Async(environment);
                    Record("controllerReady");
                    var navigated = new TaskCompletionSource<bool>();
                    web.NavigationCompleted += (view, result) => navigated.TrySetResult(result.IsSuccess);
                    web.NavigateToString("<!doctype html><html><title>Milan WebView control</title><h1 id='probe'>Milan control verified</h1></html>");
                    if (!await navigated.Task) throw new InvalidOperationException("Local fixture navigation failed.");
                    var readback = await web.ExecuteScriptAsync("document.querySelector('#probe').textContent");
                    if (readback != "\"Milan control verified\"") throw new InvalidOperationException("Local DOM readback differs.");
                    Record("domVerified");
                    if (!devTools || await CheckDebugServer()) exit = 0;
                    else exit = 3;
                }
                catch (Exception failure)
                {
                    Record("errorType=" + failure.GetType().Name);
                    Record("hresult=0x" + failure.HResult.ToString("X8", CultureInfo.InvariantCulture));
                }
                finally { form.Close(); }
            };
            Application.Run(form);
        }
        return exit;
    }

    private static async Task<bool> CheckDebugServer()
    {
        using (var handler = new HttpClientHandler { UseProxy = false, AllowAutoRedirect = false })
        using (var client = new HttpClient(handler) { Timeout = TimeSpan.FromSeconds(2) })
        {
            for (var attempt = 1; attempt <= 3; attempt++)
            {
                try
                {
                    var list = await client.GetStringAsync("http://127.0.0.1:9685/json/list");
                    if (list.Contains("Milan WebView control"))
                    {
                        Record("debugTargetsVerified");
                        return true;
                    }
                    Record("debugResponseWithoutControlTarget");
                }
                catch (Exception failure) { Record("debugError=" + failure.GetType().Name); }
                await Task.Delay(150);
            }
        }
        return false;
    }
}
